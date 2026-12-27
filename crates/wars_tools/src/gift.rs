//! The parcel: help for a side that is far behind. It comes once in a fight, by the same rule for
//! both sides.

use glam::Vec3;
use wars_core::Owner;

use crate::{Model, Part, STEP, ahead, over};

/// A side gets one when this much more of its own house has come down than of the other one.
const BEHIND: f32 = 0.2;
/// Where it lands on your side, as x and z in metres. For the neighbour it is turned by half a turn.
const PLACE: [f32; 2] = [1.2, 3.4];
/// Seconds on the parachute, and how high it begins, in metres.
const COMES: f32 = 6.0;
const HIGH: f32 = 14.0;
/// Its middle and its top, in metres.
const MIDDLE: f32 = 0.4;
const TOP: f32 = 0.8;
/// How close to it something must land or fly past to smash it, in metres.
const SMASHED: f32 = 0.6;
/// What rolls slower than this does not break it, in metres per second.
pub(crate) const SLOW: f32 = 2.0;
/// Seconds for which the use key must stay down to open it.
const OPENS: f32 = 3.0;
/// Seconds for which nothing breaks the house of whoever picks [`Help::Shelter`].
const SHELTER: f32 = 15.0;

/// What the owner of an open parcel can pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Help {
    /// All machines are whole, full, switched on and ready at once.
    Machines,
    /// The next phone call is free.
    Call,
    /// Nothing breaks the own house for a while.
    Shelter,
}

impl Help {
    /// In the order of the keys that pick them.
    pub const ALL: [Self; 3] = [Self::Machines, Self::Call, Self::Shelter];
}

/// The parcel of one side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gift {
    pub owner: Owner,
    /// The middle of its bottom.
    pub at: Vec3,
    pub state: GiftState,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GiftState {
    /// It hangs on its parachute and lands in `left` seconds. `at` is in the air.
    Comes { left: f32 },
    /// It stands on the lawn. Somebody can open or smash it.
    Lands,
    /// It is open, and its owner has not picked yet.
    Open,
}

/// What happens to a parcel, for sound, hints and dust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiftMoment {
    Comes,
    Lands,
    Opens,
    Smashed,
    Picked(Help),
    /// The time of [`Help::Shelter`] is over.
    ShelterEnds,
}

impl Gift {
    fn new(owner: Owner) -> Self {
        Self {
            owner,
            at: Self::place(owner) + Vec3::Y * HIGH,
            state: GiftState::Comes { left: COMES },
        }
    }

    /// Where the parcel of a side comes down.
    #[must_use]
    pub fn place(owner: Owner) -> Vec3 {
        let [x, z] = PLACE;
        Vec3::new(x, 0.0, z) * owner.sign()
    }

    /// The middle, where hits and hands reach it.
    #[must_use]
    pub fn middle(&self) -> Vec3 {
        self.at + Vec3::Y * MIDDLE
    }

    /// Lets one step pass. Returns whether it lands in this step.
    fn fall(&mut self) -> bool {
        let GiftState::Comes { left } = &mut self.state else {
            return false;
        };
        *left -= STEP;
        let lands = over(*left);
        self.at.y = if lands { 0.0 } else { HIGH * *left / COMES };
        if lands {
            self.state = GiftState::Lands;
        }
        lands
    }

    pub(crate) fn show(&self, out: &mut Vec<Part>) {
        let model = match self.state {
            GiftState::Open => Model::GiftOpen,
            _ => Model::Gift,
        };
        let yaw = ahead(self.owner);
        out.push(Part::new(model, self.at, yaw));
        if matches!(self.state, GiftState::Comes { .. }) {
            out.push(Part::new(Model::Parachute, self.at + Vec3::Y * TOP, yaw));
        }
    }
}

/// The parcel of one side and what came out of it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Aid {
    pub gift: Option<Gift>,
    /// It came already. There is only one in a fight.
    came: bool,
    /// Seconds for which nothing breaks the house.
    pub sheltered: f32,
    /// The next call costs nothing.
    pub free_call: bool,
}

impl Aid {
    /// Lets one step pass for the side that is `behind` by this share of a house.
    pub fn step(&mut self, owner: Owner, behind: f32) -> Option<GiftMoment> {
        if self.sheltered > 0.0 {
            self.sheltered -= STEP;
            if over(self.sheltered) {
                self.sheltered = 0.0;
                return Some(GiftMoment::ShelterEnds);
            }
        }
        // Shares of houses don't subtract exactly.
        if behind > BEHIND - 1e-4 && !self.came {
            self.came = true;
            self.gift = Some(Gift::new(owner));
            return Some(GiftMoment::Comes);
        }
        let lands = self.gift.as_mut().is_some_and(Gift::fall);
        lands.then_some(GiftMoment::Lands)
    }

    /// Goes on with opening it, after `seconds` of that. Returns whether it is open now.
    pub fn open(&mut self, seconds: f32) -> bool {
        let done = seconds > OPENS - STEP / 2.0;
        if done && let Some(gift) = &mut self.gift {
            gift.state = GiftState::Open;
        }
        done
    }

    /// Something hard of the other side came down at `at`, or `flies` past there. Returns where the
    /// parcel was, if this smashed it.
    pub fn smash(&mut self, at: Vec3, flies: bool) -> Option<Vec3> {
        let near = |gift: &mut Gift| {
            let way = at - gift.middle();
            let far = match flies {
                true => way.length(),
                // What lies on the lawn is beside it, not below it.
                false if way.y.abs() <= SMASHED => way.with_y(0.0).length(),
                false => f32::INFINITY,
            };
            gift.state == GiftState::Lands && far <= SMASHED
        };
        let gift = self.gift.take_if(near)?;
        Some(gift.at)
    }

    /// Takes the help out of an open parcel. What it does to the tools is up to them.
    pub fn pick(&mut self, help: Help) -> Option<Vec3> {
        let open = |gift: &mut Gift| gift.state == GiftState::Open;
        let gift = self.gift.take_if(open)?;
        match help {
            Help::Machines => {}
            Help::Call => self.free_call = true,
            Help::Shelter => self.sheltered = SHELTER,
        }
        Some(gift.at)
    }

    /// The fight is decided, so nobody gets anything more.
    pub fn close(&mut self) {
        let open = |gift: &mut Gift| gift.state == GiftState::Open;
        self.gift.take_if(open);
        (self.came, self.sheltered, self.free_call) = (true, 0.0, false);
    }
}

/// Share of the opening that is done after so many seconds.
pub(crate) fn opened(seconds: f32) -> f32 {
    (seconds / OPENS).min(1.0)
}
