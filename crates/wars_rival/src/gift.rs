//! The parcel for whoever is far behind: running to the own one, picking what is in it, and rocks at
//! the one of the other side. Everything here is in plain sight for both sides.

use wars_tools::{Gift, GiftState, Help, Item, JobKind, Readiness, Vec3, Way, World};

use crate::math::Ground;
use crate::mind::Wish;
use crate::rival::{ARM, EYES, Practice, sees, weapon};
use crate::{Rival, Scene};

/// They want to be beside their parcel this long before it lands, in seconds.
const EARLY: f32 = 0.5;
/// From this far away the hands reach it, seen from above, in metres.
const REACH: f32 = 1.9;
/// Seconds that they look into it before they pick.
const LOOKS: f32 = 1.0;
/// Seconds until they try again after it did not open.
const LATER: f32 = 4.0;
/// They remember for so many seconds how much of their house has come down lately.
const LATELY: f32 = 5.0;
/// Their house is about to be lost from this damage on.
const LATE: f32 = 0.45;
/// How much a help can seem better or worse than it is.
const WHIM: f32 = 0.2;
/// What a dear call costs, in coins.
const DEAR: f32 = 300.0;

/// What they keep in mind about both parcels.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Parcels {
    /// When they have understood that their own one is coming.
    seen: Option<f32>,
    /// They leave their own one alone until then.
    later: f32,
    /// When they first saw what is in it.
    open: Option<f32>,
    /// What they want to call for nothing.
    pub wanted: Option<Item>,
    /// Damage to their own house, and when it was noted.
    mark: (f32, f32),
    /// When they go for the other one, once they have seen it. Some people let it be.
    goes: Option<Option<f32>>,
    /// They have dropped what they did for it.
    called: bool,
    pub practice: Practice,
}

impl Rival {
    /// Looks out for both parcels.
    pub(crate) fn look_for_gifts(&mut self, scene: &Scene, world: &impl World) {
        let now = self.time();
        if now - self.parcels.mark.1 > LATELY {
            self.parcels.mark = (scene.damage, now);
        }
        if self.helps() {
            return;
        }
        if self.parcels.seen.is_none() && scene.tools.gift(self.owner).is_some() {
            self.parcels.seen = Some(now + self.who.reaction);
        }
        if self.parcels.goes.is_none()
            && let Some(gift) = scene.tools.gift(self.owner.other())
            && sees(world, self.at + EYES, gift.middle())
        {
            let (chance, after) = self.who.smashes;
            let lands = match gift.state {
                GiftState::Comes { left } => left,
                _ => self.who.reaction,
            };
            let goes = self.who.likes_rocks > 0.0 && self.rng.unit() < chance;
            self.parcels.goes = Some(goes.then_some(now + lands + after));
        }
    }

    /// Where to stand to open their own parcel, once it is time to go there.
    pub(crate) fn own_gift(&self, scene: &Scene) -> Option<Vec3> {
        let now = self.time();
        let seen = self.parcels.seen.is_some_and(|at| now >= at);
        if self.helps() || !seen || now < self.parcels.later {
            return None;
        }
        let gift = scene.tools.gift(self.owner)?;
        let place = Gift::place(self.owner);
        // Behind it, seen from the fence.
        let stand = self.nav_point(place + Vec3::Z * (ARM * self.owner.sign()))?;
        let walk = stand.ground_distance(self.at) / self.who.run;
        let is_time = match gift.state {
            GiftState::Comes { left } => left < walk + EARLY,
            GiftState::Lands => true,
            GiftState::Open => false,
        };
        (is_time && stand.ground_distance(place) < REACH).then_some(stand)
    }

    /// The parcel of the other side, if they want to throw rocks at it now.
    pub(crate) fn foe_gift(&self, scene: &Scene) -> Option<Vec3> {
        let goes = self.parcels.goes.flatten()?;
        let patient = self.parcels.practice.shots < self.who.stubborn;
        let gift = scene.tools.gift(self.owner.other())?;
        let ready = patient && self.time() >= goes && gift.state != GiftState::Open;
        ready.then(|| Gift::place(gift.owner).with_y(gift.middle().y - gift.at.y))
    }

    /// Whether a parcel can't wait until they are done with this.
    pub(crate) fn gift_calls(&mut self, scene: &Scene, busy: Option<Wish>) -> bool {
        if matches!(
            busy,
            Some(Wish::OpenGift | Wish::SmashGift | Wish::SaveRoom | Wish::Rest)
        ) {
            return false;
        }
        if self.own_gift(scene).is_some() {
            return true;
        }
        // Whoever hides stays there, and goes for the other one later.
        let hides = busy == Some(Wish::Hide);
        let calls = !hides && !self.parcels.called && self.foe_gift(scene).is_some();
        self.parcels.called |= calls;
        calls
    }

    /// They could not open it, so they do something else first.
    pub(crate) fn leave_gift(&mut self) {
        self.parcels.later = self.time() + LATER;
    }

    /// What they take out of their open parcel, after a look into it.
    pub(crate) fn pick(&mut self, scene: &Scene) -> Option<Help> {
        let gift = scene.tools.gift(self.owner);
        if self.helps() || gift.is_none_or(|gift| gift.state != GiftState::Open) {
            return None;
        }
        let now = self.time();
        if now < *self.parcels.open.get_or_insert(now) + LOOKS {
            return None;
        }
        let call = self.dear_call(scene);
        let worth = |help| match help {
            Help::Machines => self.idle_machines(scene),
            Help::Call => call.map_or(0.0, |(_, worth)| worth),
            Help::Shelter => self.peril(scene),
        };
        let mut best = None;
        for (help, worth) in Help::ALL.map(|help| (help, worth(help))) {
            let worth = worth + WHIM * self.rng.unit();
            let better = best.is_none_or(|(_, other)| worth > other);
            if scene.tools.helps(self.owner, help) && better {
                best = Some((help, worth));
            }
        }
        let (help, _) = best?;
        if help == Help::Call {
            self.parcels.wanted = call.map(|(item, _)| item);
            self.next_call = now;
        }
        Some(help)
    }

    /// How much their machines miss, from 0 to about 1.
    fn idle_machines(&self, scene: &Scene) -> f32 {
        let machines = scene.tools.kit(self.owner).items();
        let machines = machines.filter(|item| item.way() == Way::Machine);
        let miss = machines.map(|item| {
            let share = match scene.tools.readiness(self.owner, item) {
                Readiness::Broken => 1.0,
                Readiness::Empty => 0.8,
                Readiness::Off => 0.4,
                Readiness::Waiting(_) => 0.3,
                Readiness::Ready | Readiness::OnItsWay(_) => 0.0,
            };
            share * self.who.likes(item)
        });
        0.55 * miss.sum::<f32>()
    }

    /// The best call that they could make, and how much it helps that it is free.
    fn dear_call(&self, scene: &Scene) -> Option<(Item, f32)> {
        let calls = scene.tools.kit(self.owner).items();
        let calls = calls.filter(|item| self.who.likes(*item) > 0.0 && weapon(*item).is_some());
        let calls = calls.filter_map(|item| {
            let price = scene.tools.price(self.owner, item);
            let short = price > scene.coins;
            let worth = self.who.likes(item) * (0.3 + 0.35 * price as f32 / DEAR);
            (price > 0).then_some((item, worth * if short { 1.0 } else { 0.6 }))
        });
        calls.max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// How badly their house needs a rest, from 0 to about 1.
    fn peril(&self, scene: &Scene) -> f32 {
        let tools = scene.tools;
        let cracking = tools.jobs(self.owner);
        let cracking = cracking.filter(|job| job.kind == JobKind::Cracking).count();
        let mut threats = tools.threats(self.owner);
        let big = threats.any(|t| t.item.way() == Way::Phone && t.item != Item::Pizza);
        let lately = (scene.damage - self.parcels.mark.0).max(0.0);
        0.35 * cracking.min(2) as f32
            + if big { 0.35 } else { 0.0 }
            + (6.0 * lately).min(0.4)
            + 2.0 * (scene.damage - LATE).max(0.0)
    }
}
