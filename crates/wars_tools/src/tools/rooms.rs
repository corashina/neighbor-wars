//! What a side feels when one of its rooms has fallen. The numbers are in [`crate::rooms`].

use wars_core::{Owner, RoomKind};

use super::Tools;
use crate::{
    Event, Item, Order, RoomMoment, STEP, Vec3, Way,
    garden::DRIES,
    over,
    rooms::{self, LATER, Late, Loss, PIPE, SLOWER},
};

impl Tools {
    /// Tells the tools that this room of `owner` has fallen, with its middle at `at`. Only the first
    /// time counts, and nothing begins any more once somebody has won.
    pub fn lose_room(&mut self, owner: Owner, kind: RoomKind, at: Vec3) {
        let loss = &mut self.losses[owner.index()][kind.index()];
        if self.triumph.is_some() || loss.is_some() {
            return;
        }
        *loss = Some(Loss::new(at));
        if kind == RoomKind::Bathroom {
            self.pipes.push(at);
        }
        self.tell_room(owner, kind, RoomMoment::Lost, at);
    }

    /// Seconds for which this side still feels that the room is gone. 0 while it stands, and once
    /// the effect is over.
    #[must_use]
    pub fn room_hurts(&self, owner: Owner, kind: RoomKind) -> f32 {
        self.losses[owner.index()][kind.index()].map_or(0.0, |loss| loss.left)
    }

    /// Seconds for which whoever of this side falls now lies on the ground, for `Sim::lie_for`.
    #[must_use]
    pub fn down_for(&self, owner: Owner) -> f32 {
        if self.room_hurts(owner, RoomKind::Bedroom) > 0.0 {
            rooms::DOWN
        } else {
            wars_core::DOWN
        }
    }

    fn tell_room(&mut self, owner: Owner, kind: RoomKind, moment: RoomMoment, at: Vec3) {
        self.events.push(Event::Room {
            owner,
            kind,
            moment,
            at,
        });
    }

    /// Lets the effects run out and the pipes burst.
    pub(super) fn step_rooms(&mut self) {
        let burst = self.pipes.drain(..).map(|at| Order::Soak {
            at,
            radius: PIPE,
            seconds: DRIES,
        });
        self.orders.extend(burst);
        for owner in Owner::BOTH {
            for kind in RoomKind::ALL {
                let loss = &mut self.losses[owner.index()][kind.index()];
                let ends = loss.as_mut().and_then(|one| one.pass().then_some(one.at));
                if let Some(at) = ends {
                    self.tell_room(owner, kind, RoomMoment::Over, at);
                }
            }
        }
        let mut calls = std::mem::take(&mut self.calls);
        calls.retain_mut(|call| {
            // It begins to count when whoever came has left.
            if !self.is_out(call.owner, call.item) {
                call.left -= STEP;
            }
            !over(call.left)
        });
        self.calls = calls;
    }

    /// Nobody feels a lost room any more, because the fight is decided.
    pub(super) fn close_rooms(&mut self) {
        for loss in self.losses.iter_mut().flatten().flatten() {
            loss.left = 0.0;
        }
        self.calls.clear();
        self.pipes.clear();
    }

    /// How much longer a wait for this tool is that begins now.
    pub(super) fn slowness(&self, owner: Owner, item: Item) -> f32 {
        self.slowness_of(owner, rooms::slowed_by(item))
    }

    /// The same for whatever takes longer without this room.
    pub(super) fn slowness_of(&self, owner: Owner, room: Option<RoomKind>) -> f32 {
        let hurts = room.is_some_and(|kind| self.room_hurts(owner, kind) > 0.0);
        if hurts { SLOWER } else { 1.0 }
    }

    /// Whether what this side has phoned for is still there.
    fn is_out(&self, owner: Owner, item: Item) -> bool {
        match item {
            Item::Plane => self.plane(owner).is_some(),
            _ => self
                .slot(owner, item)
                .is_some_and(|slot| !slot.gadget.at_rest()),
        }
    }

    /// The last call for this without a living room, for as long as nobody can make the next one.
    pub(super) fn late_call(&self, owner: Owner, item: Item) -> Option<&Late> {
        let mut calls = self.calls.iter();
        calls.find(|call| (call.owner, call.item) == (owner, item))
    }

    /// The share that is left of the longer wait after such a call, once whoever came has left.
    #[must_use]
    pub fn line_waits(&self, owner: Owner, item: Item) -> Option<f32> {
        let call = self.late_call(owner, item)?;
        (!self.is_out(owner, item)).then_some(call.left / LATER)
    }

    /// A tool has asked for this since there were `before` orders. Without a living room, a call
    /// among it makes the next one wait.
    pub(super) fn note_call(&mut self, owner: Owner, item: Item, before: usize) {
        if item.way() == Way::Phone
            && self.room_hurts(owner, RoomKind::Living) > 0.0
            && self.has_called(owner, before)
        {
            let left = LATER;
            self.calls.push(Late { owner, item, left });
        }
    }
}
