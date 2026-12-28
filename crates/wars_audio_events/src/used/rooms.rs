//! The rooms that their owner misses for a while.

use wars_audio::{Fight, Sound};
use wars_core::{Owner, RoomKind};
use wars_sim::Vector;
use wars_tools::RoomMoment;

use super::makes;
use crate::side;

/// `None` when the neighbour does not miss their room any more, because that is not for your ears.
pub fn moment(owner: Owner, kind: RoomKind, moment: RoomMoment, at: Vector) -> Option<Fight> {
    let sound = match kind {
        RoomKind::Kitchen => Sound::KitchenLost,
        RoomKind::Living => Sound::LivingLost,
        RoomKind::Bathroom => Sound::BathroomLost,
        RoomKind::Bedroom => Sound::BedroomLost,
    };
    match moment {
        RoomMoment::Lost => Some(Fight::Misses {
            side: side(owner),
            sound,
            at: at.into(),
        }),
        RoomMoment::Over if owner == Owner::You => Some(makes(Sound::RoomForgotten, at, 1.0)),
        RoomMoment::Over => None,
    }
}
