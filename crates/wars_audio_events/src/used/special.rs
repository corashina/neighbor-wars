//! The special move of a neighbour. What it throws or sends sounds as always.

use wars_audio::{Fight, Sound};
use wars_core::Owner;
use wars_sim::Vector;
use wars_tools::{SpecialMoment, SpecialState, Tools};

use super::{Cx, Hum, Running, Used, announces, makes};

/// The music listens for a moment when the move begins, and is nervous for so many seconds.
const BEGINS: f32 = 4.0;

/// `None` for the end that nobody caused, because then nothing is left to say.
pub fn moment(tools: &Tools, owner: Owner, moment: SpecialMoment, at: Vector) -> Option<Fight> {
    Some(match moment {
        SpecialMoment::Warns => {
            let seconds = match tools.special(owner)?.state {
                SpecialState::Warns { left, .. } | SpecialState::Runs { left } => left,
            };
            announces(Sound::SpecialWarns, at, seconds)
        }
        SpecialMoment::Delayed => makes(Sound::SpecialDelayed, at, 1.0),
        SpecialMoment::Starts => announces(Sound::SpecialStarts, at, BEGINS),
        SpecialMoment::Stopped => makes(Sound::SpecialStopped, at, 1.0),
        SpecialMoment::Ends => return None,
    })
}

/// The drum roll says how much of the warning is over, whether it takes three seconds or six.
pub fn hums(used: &mut Used, owner: Owner, cx: &Cx) {
    let special = cx.tools.special(owner).map(|one| one.state);
    if let (Owner::Neighbour, Some(SpecialState::Warns { left, of })) = (owner, special) {
        let done = 1.0 - left / of.max(f32::EPSILON);
        used.now.push(Running {
            id: Hum::Drums.id(owner),
            sound: Sound::SpecialRolls,
            at: cx.there.at.into(),
            pitch: 0.8 + 0.45 * done,
            level: 0.5 + 0.5 * done,
        });
    }
}
