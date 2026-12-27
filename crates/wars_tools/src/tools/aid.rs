//! What the parcel does to the tools, and what a win does to them.

use wars_core::{Owner, Who};

use super::Tools;
use crate::{
    Catapult, CatapultState, Event, Flyer, Gift, GiftMoment, GiftState, Help, Item, Order, Person,
    STEP, Use, Vec3, Way, gift::SLOW, over,
};

/// Seconds between two times that the tools of the winner lose their waits. Without a pause, more
/// would fly than the simulation can carry.
const AGAIN: f32 = 1.0;

/// The time after a win.
#[derive(Clone, Copy, Debug)]
pub(super) struct Triumph {
    pub winner: Owner,
    /// Seconds until the tools are ready again.
    again: f32,
}

impl Tools {
    /// Call it before each step, with the damage of both houses from 0 to 1, by [`Owner::index`].
    pub fn tell_damage(&mut self, damage: [f32; 2]) {
        self.learn(damage);
        self.damage = damage;
    }

    /// The parcel of this side. None before it comes, after it was smashed, and after its owner has
    /// picked.
    #[must_use]
    pub fn gift(&self, owner: Owner) -> Option<&Gift> {
        self.aids[owner.index()].gift.as_ref()
    }

    /// Whether a help would do something for this side.
    #[must_use]
    pub fn helps(&self, owner: Owner, help: Help) -> bool {
        let mut items = self.kit(owner).items();
        match help {
            Help::Machines => items.any(|item| item.way() == Way::Machine),
            Help::Call => items.any(|item| self.kit(owner).tuning(item).price(item) > 0),
            Help::Shelter => true,
        }
    }

    /// Seconds for which nothing can break the house of this side.
    #[must_use]
    pub fn sheltered(&self, owner: Owner) -> f32 {
        self.aids[owner.index()].sheltered
    }

    /// Whether the next call of this side is free. [`Tools::price`] is 0 then.
    #[must_use]
    pub fn calls_free(&self, owner: Owner) -> bool {
        self.aids[owner.index()].free_call || self.triumphs(owner)
    }

    /// `owner` has won. From now on their tools have no waits, their calls are free, and nobody gets
    /// coins any more. The other side does nothing more, and only what is on its way goes on. Call
    /// [`Tools::step`] as before.
    pub fn triumph(&mut self, owner: Owner) {
        if self.triumph.is_some() {
            return;
        }
        self.triumph = Some(Triumph {
            winner: owner,
            again: 0.0,
        });
        self.attacks.close();
        self.close_specials();
        self.close_rooms();
        self.aids.iter_mut().for_each(super::Aid::close);
        for who in Who::ALL.into_iter().filter(|who| who.side() != owner) {
            self.let_go(who);
            self.drop_haul(who);
            self.hands[who.index()].filled = None;
        }
    }

    fn triumphs(&self, owner: Owner) -> bool {
        self.triumph.is_some_and(|one| one.winner == owner)
    }

    /// Whether this side has lost and does nothing more.
    pub(super) fn gave_up(&self, owner: Owner) -> bool {
        self.triumph.is_some_and(|one| one.winner != owner)
    }

    /// What this side wants: nothing at all once it has lost.
    pub(super) fn or_idle(&self, who: Who, person: &Person) -> Person {
        let intent = if self.gave_up(who.side()) {
            crate::Intent::default()
        } else {
            person.intent
        };
        Person { intent, ..*person }
    }

    /// Lets the parcels come and go, and does what their owners pick.
    pub(super) fn step_aids(&mut self, crew: &[(Who, &Person)]) {
        if let Some(triumph) = &mut self.triumph {
            triumph.again -= STEP;
            if over(triumph.again) {
                triumph.again = AGAIN;
                let winner = triumph.winner;
                self.freshen(winner, true);
            }
        }
        for owner in Owner::BOTH {
            let behind = self.damage[owner.index()] - self.damage[owner.other().index()];
            if let Some(moment) = self.aids[owner.index()].step(owner, behind) {
                self.tell_gift(owner, moment, None);
            }
        }
        if self.triumph.is_some() {
            return;
        }
        for &(who, person) in crew.iter().filter(|one| one.0.is_main()) {
            let owner = who.side();
            if let Some(help) = person.intent.picks
                && self.helps(owner, help)
                && let Some(at) = self.aids[owner.index()].pick(help)
            {
                if help == Help::Machines {
                    self.freshen(owner, false);
                }
                self.tell_gift(owner, GiftMoment::Picked(help), Some(at));
            }
        }
        let hard = |one: &&Flyer| one.load.harm() > 0 && one.velocity.length() > SLOW;
        let flying: Vec<_> = self.attacks.flyers().filter(hard).copied().collect();
        for one in flying {
            self.smash(one.owner, one.at, true);
        }
    }

    /// `at` is the place of the parcel if it is gone already.
    fn tell_gift(&mut self, owner: Owner, moment: GiftMoment, at: Option<Vec3>) {
        let there = self.gift(owner).map(|gift| gift.at);
        let at = at.or(there).unwrap_or_else(|| Gift::place(owner));
        self.events.push(Event::Gift { owner, moment, at });
    }

    /// Something hard of `owner` landed or `flies` there. It breaks only the parcel of the other side.
    pub(super) fn smash(&mut self, owner: Owner, at: Vec3, flies: bool) {
        let foe = owner.other();
        if self.triumph.is_none()
            && let Some(at) = self.aids[foe.index()].smash(at, flies)
        {
            self.tell_gift(foe, GiftMoment::Smashed, Some(at));
        }
    }

    /// The middle of the own parcel, if this person can open it now. Those who help leave it alone.
    pub(super) fn can_open(&self, who: Who) -> Option<(Vec3, Use)> {
        let gift = self.gift(who.side())?;
        let stands = gift.state == GiftState::Lands && self.triumph.is_none();
        (stands && who.is_main()).then(|| (gift.middle(), Use::Open))
    }

    /// The use key is down at the own parcel.
    pub(super) fn go_on_opening(&mut self, who: Who) {
        let owner = who.side();
        let seconds = self.hands[who.index()].opens + STEP;
        let done = self.aids[owner.index()].open(seconds);
        self.hands[who.index()].opens = if done { 0.0 } else { seconds };
        if done {
            self.tell_gift(owner, GiftMoment::Opens, None);
        }
    }

    /// Makes the machines of this side whole and full, switches them on and ends their waits.
    /// `all` ends the waits of all other tools too.
    fn freshen(&mut self, owner: Owner, all: bool) {
        let own = |slot: &&mut super::Slot| slot.owner == owner && slot.act.is_none();
        for slot in self.slots.iter_mut().filter(own) {
            let machine = slot.item.way() == Way::Machine;
            if machine || all {
                slot.gadget.hurry();
            }
            if let Some(body) = slot.body.as_mut().filter(|_| machine) {
                body.health = slot.item.health() + slot.tuning.health;
                let room = slot.item.most_loads().saturating_sub(body.things.count());
                body.loads = body.loads.max(room);
                body.on = true;
            }
        }
        if !self.kit(owner).has(Item::Catapult) {
            return;
        }
        let health = Catapult::HEALTH + self.kit(owner).tuning(Item::Catapult).health;
        let machine = &mut self.catapults[owner.index()];
        machine.health = health;
        let room = Item::Catapult.most_loads();
        let room = room.saturating_sub(machine.things.count());
        machine.loads = machine.loads.max(room);
        if !matches!(machine.state, CatapultState::WindingUp { .. }) {
            machine.state = CatapultState::Ready;
        }
    }

    /// A free call is used up as soon as somebody pays nothing for it. `before` is how many orders
    /// there were.
    pub(super) fn use_free_call(&mut self, owner: Owner, before: usize) {
        if self.has_called(owner, before) {
            self.aids[owner.index()].free_call = false;
        }
    }

    /// Whether this side has made a call since there were `before` orders. It pays for each one, also
    /// if that is nothing.
    pub(super) fn has_called(&self, owner: Owner, before: usize) -> bool {
        let calls = |order: &Order| matches!(order, Order::Pay { owner: who, .. } if *who == owner);
        self.orders[before..].iter().any(calls)
    }
}
