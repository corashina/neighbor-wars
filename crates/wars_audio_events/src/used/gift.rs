//! The parcel that comes to whoever is far behind.

use wars_audio::{Fight, Sound};
use wars_core::Owner;
use wars_sim::Vector;
use wars_tools::{GiftMoment, Help, Use};

use super::{Cx, Hum, Running, Used, makes};

/// Good news of the neighbour is this much deeper than yours, so that nobody takes it for their own.
const THEIRS: f32 = 0.75;

pub fn moment(owner: Owner, moment: GiftMoment, at: Vector) -> Fight {
    let news = match owner {
        Owner::You => 1.0,
        Owner::Neighbour => THEIRS,
    };
    let (sound, pitch) = match moment {
        GiftMoment::Comes if owner == Owner::You => (Sound::GiftForYou, 1.0),
        GiftMoment::Comes => (Sound::GiftForThem, 1.0),
        GiftMoment::Lands => (Sound::GiftLands, 1.0),
        GiftMoment::Opens => (Sound::GiftOpens, news),
        GiftMoment::Smashed => (Sound::GiftSmashed, 1.0),
        GiftMoment::Picked(Help::Machines) => (Sound::GiftMachines, news),
        GiftMoment::Picked(Help::Call) => (Sound::GiftCall, news),
        GiftMoment::Picked(Help::Shelter) => (Sound::GiftShelter, news),
        GiftMoment::ShelterEnds => (Sound::GiftShelterPops, news),
    };
    makes(sound, at, pitch)
}

/// The paper rustles for as long as somebody unwraps it, and more and more eagerly.
pub fn hums(used: &mut Used, owner: Owner, cx: &Cx) {
    let opens = cx.tools.offer(owner) == Some(Use::Open);
    if let (true, Some(done), Some(gift)) = (opens, cx.tools.work(owner), cx.tools.gift(owner)) {
        used.now.push(Running {
            id: Hum::Parcel.id(owner),
            sound: Sound::GiftRustles,
            at: gift.middle(),
            pitch: 0.9 + 0.25 * done,
            level: 0.8 + 0.2 * done,
        });
    }
}
