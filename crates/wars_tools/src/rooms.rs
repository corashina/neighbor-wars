//! Rooms that matter: when the kitchen, the living room, the bathroom or the bedroom of a house falls
//! for the first time, its owner feels it for a while. [`crate::Tools`] does the work, see
//! `tools/rooms.rs`.

use wars_core::{Owner, RoomKind};

use crate::{Item, STEP, Vec3, Way, over};

/// Seconds for which the owner feels it.
pub const HURTS: f32 = 60.0;
/// Waits that begin without a kitchen or a bathroom are this much longer.
pub(crate) const SLOWER: f32 = 1.25;
/// After a call without a living room, the next one of the same kind can be made so many seconds
/// later.
pub(crate) const LATER: f32 = 10.0;
/// Seconds on the ground without a bedroom.
pub(crate) const DOWN: f32 = 5.0;
/// The burst pipe of a bathroom wets everything this close to its middle, in metres. That is as far
/// as the corners of the largest one.
pub(crate) const PIPE: f32 = 3.0;

/// What happens with a room that matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomMoment {
    /// It has fallen, and its owner begins to feel it.
    Lost,
    /// Its owner feels it no more. The room stays lost.
    Over,
}

/// One of these rooms after it has fallen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Loss {
    pub at: Vec3,
    /// Seconds for which its owner still feels it.
    pub left: f32,
}

impl Loss {
    pub fn new(at: Vec3) -> Self {
        Self { at, left: HURTS }
    }

    /// Lets one step pass. Returns whether the effect ends in it.
    pub fn pass(&mut self) -> bool {
        let before = self.left;
        self.left = (self.left - STEP).max(0.0);
        if over(self.left) {
            self.left = 0.0;
        }
        before > 0.0 && self.left == 0.0
    }
}

/// A call that somebody made without a living room. The next one of this kind has to wait, once
/// whoever came has left.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Late {
    pub owner: Owner,
    pub item: Item,
    pub left: f32,
}

/// The room without which it takes longer until this can be used again.
pub(crate) fn slowed_by(item: Item) -> Option<RoomKind> {
    match item.way() {
        Way::Hand => Some(RoomKind::Kitchen),
        Way::Machine => Some(RoomKind::Bathroom),
        // A shield has no waits, and calls have their own rule.
        Way::Shield | Way::Phone => None,
    }
}
