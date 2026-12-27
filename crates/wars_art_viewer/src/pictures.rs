//! What the pictures for the menus show. `cargo xtask pictures` lets this page draw them, and
//! `studio.rs` holds the camera.

use std::f32::consts::PI;

use glam::{EulerRot, Quat, Vec3};
use wars_art::garden::Between;
use wars_core::StormKind;
use wars_render::{
    Action, Animal, AnimalAction, AnimalKind, Catapult, Kind, Person, Plane, Storm, Thing,
    ThingKind,
};

/// Everything that stands alone does so high above the garden, where no house throws a shadow on it.
pub const FLOOR: Vec3 = Vec3::new(0.0, 20.0, 0.0);

/// Where storms are. They always reach the lawn, so theirs is far away from both houses.
const FIELD: Vec3 = Vec3::new(300.0, 0.0, 300.0);

/// What stands in a picture, in place of all that a fight shows.
#[derive(Clone, Debug, Default)]
pub struct Stage {
    pub people: Vec<Person>,
    pub things: Vec<Thing>,
    pub animals: Vec<Animal>,
    pub catapults: Vec<Catapult>,
    pub planes: Vec<Plane>,
    pub storms: Vec<Storm>,
}

impl Stage {
    /// Turns everything about [`FLOOR`] and moves it from there. Storms stay where they are.
    fn turn_and_move(&mut self, yaw: f32, by: Vec3) {
        let spin = Quat::from_rotation_y(yaw);
        let place = |at: &mut [f32; 3]| {
            *at = (FLOOR + spin * (Vec3::from(*at) - FLOOR) + by).to_array();
        };
        for one in &mut self.things {
            place(&mut one.position);
            one.rotation = (spin * Quat::from_array(one.rotation)).to_array();
        }
        for one in &mut self.animals {
            place(&mut one.position);
            one.yaw += yaw;
        }
        for one in &mut self.catapults {
            place(&mut one.position);
            one.yaw += yaw;
        }
    }
}

/// Where the camera is.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: Vec3,
    pub at: Vec3,
    /// Height of the picture as an angle.
    pub lens: f32,
}

/// What a picture leaves out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shows {
    /// Nothing: it fills the screen.
    All,
    /// The houses, the gardens and the sky.
    Stage,
    /// All that is further away than this from the eye.
    Near(f32),
}

/// One picture.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Folder and name of its file.
    pub name: String,
    /// In pixels, larger than in the game. The smaller picture gets smooth edges.
    pub size: (u32, u32),
    /// The neighbour's house, as its place in the street.
    pub house: usize,
    /// The house has come down.
    pub ruin: bool,
    /// What stands between the gardens in place of the neighbour's own fence.
    pub fence: Option<Between>,
    pub shows: Shows,
    pub stage: Stage,
    pub view: View,
}

/// Fills a screen.
const WIDE: (u32, u32) = (2880, 1620);

/// All pictures. `houses` and `tools` are ids. The pictures of one house come one after the other.
#[must_use]
pub fn all(houses: &[&str], tools: &[&str]) -> Vec<Picture> {
    let mut all = Vec::new();
    for (house, id) in houses.iter().enumerate() {
        let ruin = Picture {
            name: format!("ruins/{id}"),
            size: WIDE,
            house,
            ruin: true,
            fence: None,
            shows: Shows::All,
            stage: Stage {
                people: vec![waits(house, Action::Panic, 0.4 + 0.13 * house as f32)],
                ..Stage::default()
            },
            view: View {
                eye: Vec3::new(3.8, 1.2, -0.5),
                at: Vec3::new(-0.9, 1.75, -7.6),
                lens: 1.0,
            },
        };
        all.push(Picture {
            name: format!("houses/{id}"),
            ruin: false,
            stage: at_home(house),
            ..ruin.clone()
        });
        match house {
            0 => all.push(sale()),
            LINE_UP => all.extend([line_up(), lawn()]),
            _ => {}
        }
        all.push(ruin);
    }
    let kinds = houses.iter().zip(Kind::NEIGHBOURS);
    all.extend(kinds.zip(POSES).map(|((id, kind), (action, seconds))| {
        person(&format!("people/{id}"), kind, action, seconds, 0.15)
    }));
    let (you, behind) = (Kind::Player, PI - 0.6);
    all.push(person("people/you", you, Action::Gloat, 0.5, 0.3));
    all.push(person("people/you-ready", you, Action::Alert, 1.0, behind));
    let known = tools
        .iter()
        .filter_map(|id| tool(id).map(|shown| (id, shown)));
    all.extend(known.map(|(id, shown)| alone_in_a_square(&format!("tools/{id}"), shown)));
    use ThingKind as Is;
    for (name, kind, wide) in [
        ("red", Is::BoardRed, 3.7),
        ("cream", Is::BoardCream, 3.7),
        ("dark", Is::BoardDark, 3.7),
        ("shelf", Is::Shelf, 4.0),
    ] {
        all.push(board(&format!("wood/{name}"), kind, wide));
    }
    all
}

/// Where a neighbour waits for you, and what they like best beside them.
fn at_home(house: usize) -> Stage {
    let (action, seconds) = POSES[house];
    let (what, x, z, yaw) = LOVED[house];
    let mut stage = tool(what).map_or_else(Stage::default, |shown| shown.stage);
    stage.turn_and_move(yaw, Vec3::new(x, 0.0, z) - FLOOR);
    stage.people.push(waits(house, action, seconds));
    stage
}

fn waits(house: usize, action: Action, seconds: f32) -> Person {
    Person {
        position: [1.5, 0.0, -3.2],
        ..somebody(Kind::NEIGHBOURS[house], action, seconds, 0.6)
    }
}

/// What each neighbour likes best, where it stands and how far it is turned.
const LOVED: [(&str, f32, f32, f32); 10] = [
    ("gnomes", 2.3, -2.7, 0.4),
    ("slingshot", 2.6, -3.4, 0.4),
    ("catapult", 3.0, -4.0, 0.5),
    ("dog", 2.5, -2.9, -0.9),
    ("cannon", 2.8, -3.5, 0.5),
    ("water_truck", 4.0, -6.0, 0.9),
    ("laser", 2.6, -3.4, 0.4),
    ("moles", 2.4, -2.7, 0.4),
    ("crane", 4.2, -6.0, 0.8),
    ("bees", 2.5, -3.1, 0.0),
];

/// The house behind everybody on the starting screen.
const LINE_UP: usize = 3;

/// The starting screen: the whole street against you, under the name of the game.
fn line_up() -> Picture {
    let n = Kind::NEIGHBOURS;
    let people = [
        (Kind::Player, Action::Alert, 1.0, -0.55, -3.0, 0.35),
        (n[3], Action::Gloat, 0.5, 0.75, -3.1, -0.2),
        (n[0], Action::Gloat, 0.7, -1.75, -3.6, 0.3),
        (n[7], Action::Alert, 0.6, 1.95, -3.7, -0.3),
        (n[4], Action::Idle, 1.0, 0.05, -4.4, 0.1),
        (n[9], Action::Point, 0.8, 1.25, -4.5, -0.1),
        (n[1], Action::Point, 1.2, -1.1, -4.5, 0.1),
        (n[2], Action::Alert, 1.0, -2.8, -4.2, 0.4),
        (n[8], Action::Gloat, 0.6, 3.1, -4.2, -0.4),
        (n[5], Action::Point, 1.0, -2.4, -5.2, 0.2),
        (n[6], Action::Idle, 2.0, 2.5, -5.2, -0.2),
    ]
    .map(|(kind, action, seconds, x, z, yaw)| Person {
        position: [x, 0.0, z],
        ..somebody(kind, action, seconds, yaw)
    });
    Picture {
        name: "scenes/street".to_owned(),
        size: WIDE,
        house: LINE_UP,
        ruin: false,
        fence: None,
        shows: Shows::All,
        stage: Stage {
            people: people.to_vec(),
            things: vec![Thing {
                kind: ThingKind::Name,
                position: [0.0, 3.1, -5.4],
                rotation: turn(0.05, 0.0, 0.04).to_array(),
                stretch: 1.0,
            }],
            ..Stage::default()
        },
        view: View {
            eye: Vec3::new(0.0, 0.8, 0.0),
            at: Vec3::new(0.0, 2.2, -5.0),
            lens: 1.0,
        },
    }
}

/// Your own lawn up to the fence. It lies over the picture of any house, so the fence is a plain one.
fn lawn() -> Picture {
    let eye = Vec3::new(0.0, 2.0, 7.8);
    Picture {
        name: "scenes/lawn".to_owned(),
        size: WIDE,
        house: LINE_UP,
        ruin: false,
        fence: Some(Between::Pickets),
        shows: Shows::Near(eye.z + 0.3),
        stage: Stage::default(),
        view: View {
            eye,
            at: Vec3::new(0.0, 1.15, 0.0),
            lens: 0.74,
        },
    }
}

/// The shop: Grandpa at his garden sale. The goods and the price tags lie over the picture.
fn sale() -> Picture {
    Picture {
        name: "scenes/sale".to_owned(),
        size: WIDE,
        house: 0,
        ruin: false,
        fence: None,
        shows: Shows::All,
        stage: Stage {
            people: vec![Person {
                position: [1.35, 0.0, -2.9],
                ..somebody(Kind::Grandpa, Action::Gloat, 0.6, -0.3)
            }],
            ..Stage::default()
        },
        view: View {
            eye: Vec3::new(-0.2, 0.95, -0.4),
            at: Vec3::new(-0.1, 1.25, -6.0),
            lens: 0.86,
        },
    }
}

/// Something flat, seen from the front.
fn board(name: &str, kind: ThingKind, wide: f32) -> Picture {
    Picture {
        name: name.to_owned(),
        size: (1600, 500),
        house: 0,
        ruin: false,
        fence: None,
        shows: Shows::Stage,
        stage: Stage {
            things: vec![Thing {
                kind,
                position: FLOOR.to_array(),
                rotation: Quat::IDENTITY.to_array(),
                stretch: 1.0,
            }],
            ..Stage::default()
        },
        view: View {
            eye: FLOOR + Vec3::new(0.0, 0.6, 20.0),
            at: FLOOR,
            // So far away that the board shows no perspective.
            lens: 2.0 * (wide * 500.0 / 1600.0 / 40.0).atan(),
        },
    }
}

/// What each neighbour does, in the order of the houses.
const POSES: [(Action, f32); 10] = [
    (Action::Gloat, 0.7),
    (Action::Point, 1.2),
    (Action::Alert, 1.0),
    (Action::Gloat, 0.5),
    (Action::Idle, 1.0),
    (Action::Point, 1.0),
    (Action::Idle, 2.0),
    (Action::Alert, 0.6),
    (Action::Gloat, 0.6),
    (Action::Point, 0.8),
];

fn person(name: &str, kind: Kind, action: Action, seconds: f32, yaw: f32) -> Picture {
    Picture {
        name: name.to_owned(),
        size: (1600, 2000),
        house: 0,
        ruin: false,
        fence: None,
        shows: Shows::Stage,
        stage: Stage {
            people: vec![somebody(kind, action, seconds, yaw)],
            ..Stage::default()
        },
        view: View {
            eye: FLOOR + Vec3::new(0.5, 1.1, 4.4),
            at: FLOOR + Vec3::Y,
            lens: 0.56,
        },
    }
}

fn somebody(kind: Kind, action: Action, seconds: f32, yaw: f32) -> Person {
    Person {
        kind,
        action,
        seconds,
        position: FLOOR.to_array(),
        yaw,
        throws: None,
        limp: None,
    }
}

/// A tool in its picture.
struct Shown {
    stage: Stage,
    /// Where it stands.
    foot: Vec3,
    /// Height of its middle above its origin, and how far it reaches from there, in metres.
    middle: f32,
    reach: f32,
}

fn alone_in_a_square(name: &str, shown: Shown) -> Picture {
    let far = shown.reach * 2.75;
    let at = shown.foot + Vec3::Y * shown.middle;
    Picture {
        name: name.to_owned(),
        size: (768, 768),
        house: 0,
        ruin: false,
        fence: None,
        shows: Shows::Stage,
        stage: shown.stage,
        view: View {
            eye: at + Vec3::new(-0.5, 0.34, 0.8) * far,
            at,
            lens: 0.75,
        },
    }
}

/// How the good with this id stands for its picture. A new tool needs a line here.
#[expect(clippy::too_many_lines, reason = "one line for each tool")]
fn tool(id: &str) -> Option<Shown> {
    use ThingKind as Is;
    // The front of nearly everything looks along -Z, and the camera stands on +Z.
    let front = turn(0.0, PI, 0.0);
    let shown = |stage: Stage, middle, reach| {
        Some(Shown {
            foot: if stage.storms.is_empty() {
                FLOOR
            } else {
                FIELD
            },
            stage,
            middle,
            reach,
        })
    };
    let things = |parts: &[(Is, f32, Quat)], middle, reach| {
        let things = parts.iter().map(|(kind, up, rotation)| Thing {
            kind: *kind,
            position: (FLOOR + Vec3::Y * *up).to_array(),
            rotation: rotation.to_array(),
            stretch: 1.0,
        });
        let stage = Stage {
            things: things.collect(),
            ..Stage::default()
        };
        shown(stage, middle, reach)
    };
    let animal = |kind, action, yaw| Stage {
        animals: vec![Animal {
            kind,
            action,
            seconds: 1.0,
            position: FLOOR.to_array(),
            yaw,
            carries: None,
        }],
        ..Stage::default()
    };
    let storm = |kind| Stage {
        storms: vec![Storm {
            kind,
            at: FIELD.to_array(),
            cloud: 1.0,
            falls: 0.0,
            bolt: (kind == StormKind::Thunder)
                .then(|| ((FIELD + Vec3::new(-0.6, 5.0, 1.5)).to_array(), 0.02)),
            wind: matches!(kind, StormKind::Tornado | StormKind::Cyclone)
                .then(|| (FIELD.to_array(), 1.0)),
        }],
        ..Stage::default()
    };
    // Head and shoulders.
    let relative = |kind, action, seconds| Stage {
        people: vec![somebody(kind, action, seconds, -0.45)],
        ..Stage::default()
    };
    match id {
        "rocks" => things(&[(Is::Rock, 0.0, front)], 0.0, 0.16),
        "catapult" => shown(
            Stage {
                catapults: vec![Catapult {
                    position: FLOOR.to_array(),
                    yaw: PI,
                    power: 0.5,
                    since: -1.0,
                    loaded: true,
                    broken: false,
                }],
                ..Stage::default()
            },
            0.8,
            1.55,
        ),
        "plane" => shown(
            Stage {
                planes: vec![Plane {
                    position: (FLOOR + Vec3::Y * 0.6).to_array(),
                    yaw: PI,
                    left: 1.0,
                    loaded: true,
                    load: Is::Piano,
                }],
                ..Stage::default()
            },
            0.6,
            4.4,
        ),
        "gnomes" => things(&[(Is::Gnome, 0.0, front)], 0.0, 0.24),
        "mattress" => things(&[(Is::Mattress, 0.0, front)], 0.95, 1.3),
        "mirror" => things(&[(Is::Mirror, 0.0, front)], 0.95, 1.3),
        "frying_pan" => things(&[(Is::FryingPan, 0.0, turn(1.2, 0.3, 0.4))], 0.0, 0.42),
        "pizza" => things(&[(Is::Courier, 0.0, front)], 0.95, 1.35),
        "bowling_ball" => things(&[(Is::BowlingBall, 0.0, turn(0.6, PI, 0.0))], 0.0, 0.15),
        "trampoline" => things(&[(Is::Trampoline, 0.0, turn(0.75, 0.0, 0.0))], 0.0, 0.62),
        "paint_balloon" => things(&[(Is::Balloon, 0.0, turn(0.0, PI, 0.3))], 0.0, 0.2),
        "vacuum" => things(&[(Is::Vacuum, 0.3, turn(0.0, -0.9, 0.0))], 0.0, 0.95),
        "slingshot" => things(
            &[(Is::Slingshot, 0.0, front), (Is::FlowerPot, 1.4, front)],
            0.85,
            1.2,
        ),
        "butterfly_net" => things(&[(Is::ButterflyNet, 0.0, turn(1.3, 0.4, 0.5))], 0.1, 0.85),
        "rug" => things(&[(Is::Rug, 0.0, turn(0.7, 0.5, 0.0))], 0.0, 1.8),
        "cannon" => things(
            &[
                (Is::Cannon, 0.0, front),
                (Is::CannonBarrel, 0.62, turn(0.45, PI, 0.0)),
            ],
            0.65,
            1.25,
        ),
        "leaf_blower" => things(&[(Is::LeafBlower, 0.0, front)], 0.05, 0.5),
        "hose" => things(&[(Is::Nozzle, 0.0, front)], 0.0, 0.6),
        "tennis_machine" => things(
            &[
                (Is::TennisMachine, 0.0, front),
                (Is::TennisBarrel, 1.15, turn(0.3, PI, 0.0)),
            ],
            0.75,
            1.15,
        ),
        "remote_car" => things(&[(Is::ToyCar, 0.0, front)], 0.45, 0.72),
        "fireworks" => things(&[(Is::FireworkBox, 0.0, front)], 0.4, 0.7),
        "barbecue" => things(
            &[(Is::Grill, 0.0, front), (Is::SausageGolden, 0.86, front)],
            0.5,
            0.8,
        ),
        "cardboard_house" => things(&[(Is::CardboardHouse, 0.0, front)], 1.2, 1.7),
        "lawnmower" => things(&[(Is::Lawnmower, 0.0, front)], 0.42, 0.75),
        "water_truck" => things(&[(Is::WaterTruck, 0.0, front)], 1.4, 3.2),
        "party_speaker" => things(&[(Is::PartySpeaker, 0.0, front)], 0.22, 0.42),
        "laser" => things(
            &[
                (Is::Laser, 0.0, front),
                (Is::LaserHead, 1.1, turn(0.15, PI, 0.0)),
            ],
            0.75,
            1.0,
        ),
        "washing_machine" => things(&[(Is::Washer, 0.0, front)], 0.75, 1.1),
        "magnet" => things(&[(Is::Magnet, 0.0, front)], 0.8, 1.2),
        "crane" => things(&[(Is::Crane, 0.0, front)], 1.4, 3.2),
        "moles" => {
            let mut stage = animal(AnimalKind::Mole, AnimalAction::Peek, PI);
            stage.things.push(Thing {
                kind: Is::Molehill,
                position: FLOOR.to_array(),
                rotation: front.to_array(),
                stretch: 1.0,
            });
            shown(stage, 0.3, 0.7)
        }
        "dog" => shown(animal(AnimalKind::Dog, AnimalAction::Idle, PI), 0.4, 0.75),
        "goats" => shown(animal(AnimalKind::Goat, AnimalAction::Idle, PI), 0.6, 1.0),
        "bees" => shown(animal(AnimalKind::Bees, AnimalAction::Idle, PI), 0.0, 0.6),
        "thundercloud" => shown(storm(StormKind::Thunder), 11.0, 9.0),
        "hail" => shown(storm(StormKind::Hail), 11.0, 7.5),
        "storm" => shown(storm(StormKind::Tornado), 7.5, 9.0),
        "cyclone" => shown(storm(StormKind::Cyclone), 7.5, 9.0),
        "grandpa" => shown(relative(Kind::Grandpa, Action::Idle, 1.0), 1.38, 0.62),
        "son" => shown(relative(Kind::Son, Action::Gloat, 0.6), 1.3, 0.92),
        _ => None,
    }
}

/// First a turn about Z, then about X, and then about Y.
fn turn(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y, x, z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_house_neighbour_and_tool_has_its_picture() {
        let campaign = wars_levels::campaign().expect("the houses can be read");
        let houses: Vec<&str> = campaign.houses.iter().map(|h| h.id.as_str()).collect();
        let tools: Vec<&str> = campaign.stock.goods.iter().map(|g| g.id.as_str()).collect();
        let all = all(&houses, &tools);
        for name in houses
            .iter()
            .flat_map(|id| ["houses", "ruins", "people"].map(|folder| format!("{folder}/{id}")))
            .chain(tools.iter().map(|id| format!("tools/{id}")))
        {
            assert!(all.iter().any(|one| one.name == name), "{name} is missing");
        }
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../wars_app/web/pictures");
        for one in &all {
            let file = std::path::Path::new(folder).join(format!("{}.avif", one.name));
            assert!(
                file.is_file(),
                "{} is missing: run `cargo xtask pictures`",
                one.name
            );
        }
    }
}
