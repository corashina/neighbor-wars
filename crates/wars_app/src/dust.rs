//! Turns what happens in a step into clouds of dust, chips and clods, and into blasts and haze.

use wars_art::palette::{self, Rgb};
use wars_core::{Owner, RoomKind};
use wars_render::{Burst, Soil};
use wars_sim::{Event, Sim, Vector, Who};
use wars_tools::{Cloud as Lingering, Event as Used, Item, Moment, RoomMoment, StormKind};

use crate::{animals, blasts};

/// Landings below this many joules raise no dust, and dust is thickest at the second number.
const DUST_JOULES: [f32; 2] = [60.0, 6000.0];
/// More clouds in one step look no better.
const CLOUDS_PER_STEP: usize = 4;
/// Clouds that may wait for the next frame.
const MOST_WAITING: usize = 256;
/// A laser throws sparks once in this many steps.
const SPARKS: u32 = 6;
/// Dust closer to your eye than this would hide everything, in metres.
const TOO_CLOSE: f32 = 1.2;

/// With more lingering clouds than this, each of them puffs less often.
const MOST_PUFFING: usize = 12;
/// A lingering cloud puffs for the last time this long before it is gone, in seconds.
const LAST_PUFF: f32 = 1.2;

/// A burst pipe shoots up for as long as the walls around it stay wet, in steps. Then it drips.
const GUSHES: u32 = 12 * 60;
/// Closer than this to the middle of a lost room, across the ground, its fountain, steam or feathers
/// would hide too much. So whoever stands there sees only drops and the dust. In metres.
const BESIDE: f32 = 5.0;

const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// A cloud of dust or chips: what, where and in which direction.
pub type Cloud = (Burst, [f32; 3], [f32; 3]);

pub struct Dust {
    waiting: Vec<Cloud>,
    steps: u32,
    /// Steps with a burning laser.
    burnt: u32,
    /// What the simulation's numbers for materials look like.
    splinters: Vec<Rgb>,
    /// Whose house nothing can break now.
    sheltered: [bool; 2],
    /// The burst pipe of each house: where the bathroom was, and for how many steps it has run.
    pipes: [Option<(Vector, u32)>; 2],
}

impl Dust {
    pub fn new(sim: &Sim) -> Self {
        Self {
            waiting: Vec::new(),
            steps: 0,
            burnt: 0,
            splinters: sim.materials().map(splinters).collect(),
            sheltered: [false; 2],
            pipes: [None; 2],
        }
    }

    /// Whose house nothing can break from now on. What hits it bounces off with a spark.
    pub fn shelter(&mut self, houses: [bool; 2]) {
        self.sheltered = houses;
    }

    /// Raises the dust of the last step. `lingering` is what hangs in the air for longer.
    pub fn step(&mut self, sim: &Sim, used: &[Used], lingering: &[Lingering]) {
        // Without a picture nobody takes the clouds, so do not let them pile up.
        self.waiting.truncate(MOST_WAITING);
        self.steps = self.steps.wrapping_add(1);
        // All blasts show, however much dust there is.
        for event in sim.events() {
            if let Event::Burst { kind, at, .. } = *event {
                let all = blasts::blast(kind, at).map(|burst| (burst, at.to_array(), UP));
                self.waiting.extend(all);
            }
        }
        for event in used {
            let shows = match *event {
                Used::Gift { moment, at, .. } => blasts::gift(moment).map(|one| (one, at)),
                Used::Special { moment, at, .. } => blasts::special(moment).map(|one| (one, at)),
                Used::Room {
                    kind,
                    moment: RoomMoment::Lost,
                    at,
                    owner,
                } => {
                    if kind == RoomKind::Bathroom {
                        self.pipes[owner.index()] = Some((at, 0));
                    }
                    let burst = blasts::room(kind).filter(|_| !is_beside(sim, at));
                    burst.map(|burst| ((burst, 0.0), at))
                }
                _ => None,
            };
            if let Some(((burst, up), at)) = shows {
                let at = at + Vector::Y * up;
                self.waiting.push((burst, at.to_array(), UP));
            }
        }
        self.linger(lingering);
        let clouds = self.waiting.len() + CLOUDS_PER_STEP;
        let eye = sim.person().eye();
        let seen = sim.events().iter().filter_map(|event| self.of(event));
        let seen = seen.chain(used.iter().filter_map(of_tool));
        let seen: Vec<Cloud> = seen
            .filter(|cloud| eye.distance(cloud.1.into()) > TOO_CLOSE)
            .take(clouds.saturating_sub(self.waiting.len()))
            .collect();
        self.waiting.extend(seen);
    }

    /// Lets each cloud puff in turn, so that they do not all do it in the same step.
    fn linger(&mut self, clouds: &[Lingering]) {
        let crowd = clouds.len().div_ceil(MOST_PUFFING) as u32;
        for (i, cloud) in clouds.iter().enumerate() {
            let (sprays, every) = blasts::haze(cloud.kind);
            let turn = self.steps.wrapping_add(i as u32 * 5);
            if cloud.left > LAST_PUFF && turn.is_multiple_of(every * crowd) {
                let puff = Burst::Haze(sprays, cloud.reach() * 0.75);
                self.waiting.push((puff, cloud.at.to_array(), UP));
            }
        }
    }

    /// Lets the burst pipes run on. `hurts` says which side still feels the loss of its bathroom.
    pub fn leak(&mut self, sim: &Sim, hurts: [bool; 2]) {
        for (pipe, hurts) in self.pipes.iter_mut().zip(hurts) {
            pipe.take_if(|_| !hurts);
            let Some((at, steps)) = pipe else { continue };
            let (burst, every) = blasts::pipe(*steps < GUSHES && !is_beside(sim, *at));
            if steps.is_multiple_of(every) {
                // The rubble moves, so look again each time where its top is.
                let top = sim.look_at(*at, -Vector::Y, at.y + 1.0);
                let top = top.map_or(at.with_y(0.0), |top| top.at);
                self.waiting.push((burst, top.to_array(), UP));
            }
            *steps += 1;
        }
    }

    fn of(&self, event: &Event) -> Option<Cloud> {
        let crash = |at: Vector, energy: f32| {
            let size = (energy / DUST_JOULES[1]).sqrt().clamp(0.15, 1.0);
            (energy > DUST_JOULES[0]).then_some((Burst::Crash(size), at.to_array(), UP))
        };
        match *event {
            // Clods fly out of the lawn, and chips back out of the wall.
            Event::Hit {
                at, material: None, ..
            } => Some((Burst::Dig(Soil::Topsoil), at.to_array(), UP)),
            Event::Hit { at, .. } if self.sheltered[Owner::of_side(at.z).index()] => {
                Some((blasts::BOUNCE, at.to_array(), UP))
            }
            Event::Hit {
                kind,
                at,
                direction,
                energy,
                material: Some(material),
                ..
            } => {
                let chips = Burst::Splinters(self.splinters[material]);
                // What goes off has a look of its own, and dust would hide it.
                let dust = crash(at, energy).filter(|_| kind.goes_off().is_none());
                dust.or(Some((chips, at.to_array(), (-direction).to_array())))
            }
            Event::Cracked { at, material, .. } => Some((
                Burst::Splinters(self.splinters[material]),
                at.to_array(),
                UP,
            )),
            Event::Impact { at, energy, .. } => crash(at, energy),
            Event::KnockedOver { who, at } => {
                (who != Who::You).then_some((Burst::Crash(0.2), at.to_array(), UP))
            }
            Event::Exploded { at, .. } => Some((Burst::Crash(1.0), at.to_array(), UP)),
            Event::Crumbled { at, count, .. } => {
                let size = (0.1 + 0.03 * count as f32).min(0.4);
                Some((Burst::Crash(size), at.to_array(), UP))
            }
            // The ceiling warns before the room falls.
            Event::Cracking { at, .. } => Some((Burst::Trickle, at.to_array(), UP)),
            Event::RoomFell { at, .. } => Some((Burst::Crash(0.8), at.to_array(), UP)),
            Event::Stopped { at, .. } => Some((Burst::Crash(0.15), at.to_array(), UP)),
            Event::Burst { .. }
            | Event::Fell { .. }
            | Event::Threw { .. }
            | Event::BlownBack { .. }
            | Event::Door { .. } => None,
        }
    }

    /// A laser burns here in this step.
    pub fn burn(&mut self, at: Vector) {
        self.burnt += 1;
        if self.burnt.is_multiple_of(SPARKS) && self.waiting.len() < MOST_WAITING {
            self.waiting.push((Burst::Sparks, at.to_array(), UP));
        }
    }

    /// Hands over the clouds since the last call.
    pub fn take(&mut self) -> impl Iterator<Item = Cloud> + '_ {
        self.waiting.drain(..)
    }
}

/// Whether you stand in or beside a lost room with its middle here.
fn is_beside(sim: &Sim, at: Vector) -> bool {
    (sim.person().feet - at).with_y(0.0).length() < BESIDE
}

fn of_tool(event: &Used) -> Option<Cloud> {
    let (burst, at) = match *event {
        Used::CatapultShot { at, .. } => (Burst::Crash(0.2), at),
        Used::Used {
            item: Item::Cannon,
            moment: Moment::Fires,
            at,
            ..
        } => (Burst::Crash(0.02), at),
        Used::Used {
            item, moment, at, ..
        } if let Some(kind) = item.storm() => match (kind, moment) {
            (StormKind::Thunder, Moment::Fires) => (Burst::Sparks, at),
            (StormKind::Tornado | StormKind::Cyclone, Moment::Works | Moment::Stopped) => {
                (Burst::Crash(0.5), at)
            }
            _ => return None,
        },
        Used::MachineHit { at, .. } | Used::MachineBroke { at, .. } | Used::Nailed { at, .. } => {
            (Burst::Splinters(palette::WOOD_LIGHT), at)
        }
        Used::Used {
            item, moment, at, ..
        } => (animals::dust(item, moment)?, at),
        _ => return None,
    };
    Some((burst, at.to_array(), UP))
}

/// Colour of the chips that fly off a material.
fn splinters(material: &str) -> Rgb {
    match material {
        "brick" => palette::BRICK,
        "stone" => palette::PATH_STONE,
        "concrete" => palette::CONCRETE,
        "glass" => palette::WINDOW_GLASS,
        "metal" => palette::METAL,
        "roof_tile" => palette::ROOF_BRICK,
        _ => palette::WOOD_LIGHT,
    }
}

#[cfg(test)]
mod tests {
    use wars_core::{BurstKind, Owner};
    use wars_levels::campaign;
    use wars_sim::Intent;
    use wars_tools::CloudKind;

    use super::*;

    #[test]
    fn every_blast_shows_however_much_goes_off() {
        let campaign = campaign().expect("the levels load");
        let mut sim = Sim::new([&campaign.houses[0]; 2], &campaign.rules);
        let mut dust = Dust::new(&sim);
        for kind in BurstKind::ALL {
            sim.burst(wars_sim::Burst {
                kind,
                owner: Owner::You,
                at: Vector::new(0.0, 1.5, -6.0),
            });
        }
        sim.step(&Intent::default());
        dust.step(&sim, &[], &[]);
        let blasts = dust.take().filter(|one| matches!(one.0, Burst::Blast(_)));
        assert_eq!(blasts.count(), BurstKind::ALL.len());
    }

    #[test]
    fn a_burst_pipe_gushes_then_drips_and_never_gushes_beside_you() {
        let campaign = campaign().expect("the levels load");
        let sim = Sim::new([&campaign.houses[0]; 2], &campaign.rules);
        let (fountain, drips) = (blasts::pipe(true).0, blasts::pipe(false).0);
        let run = |at: Vector, seconds: usize| {
            let mut dust = Dust::new(&sim);
            let lost = Used::Room {
                owner: Owner::You,
                kind: RoomKind::Bathroom,
                moment: RoomMoment::Lost,
                at,
            };
            dust.step(&sim, &[lost], &[]);
            for _ in 0..seconds * 60 {
                dust.leak(&sim, [true, false]);
            }
            let all: Vec<Burst> = dust.take().map(|cloud| cloud.0).collect();
            for _ in 0..60 {
                dust.leak(&sim, [false; 2]);
            }
            assert_eq!(dust.take().count(), 0, "it stops when nobody feels it");
            all
        };
        let far = sim.person().feet + Vector::new(0.0, 2.0, 9.0);
        assert!(run(far, 12).iter().all(|burst| *burst == fountain));
        assert_eq!(run(far, 20).last(), Some(&drips));
        let near = sim.person().feet + Vector::new(0.0, 2.0, 3.0);
        assert!(run(near, 12).iter().all(|burst| *burst == drips));
    }

    #[test]
    fn a_cloud_puffs_on_until_it_is_gone() {
        let campaign = campaign().expect("the levels load");
        let sim = Sim::new([&campaign.houses[0]; 2], &campaign.rules);
        let mut dust = Dust::new(&sim);
        let mut puffs = |count: usize, left: f32| {
            let cloud = Lingering {
                kind: CloudKind::Stink,
                at: Vector::Y,
                left,
            };
            for _ in 0..240 {
                dust.step(&sim, &[], &vec![cloud; count]);
            }
            dust.take().count()
        };
        assert_eq!(puffs(1, 5.0), 20);
        assert_eq!(puffs(12, 5.0), puffs(24, 5.0), "a crowd puffs no more");
        assert_eq!(puffs(12, 0.5), 0);
        assert_eq!(puffs(0, 5.0), 0);
    }
}
