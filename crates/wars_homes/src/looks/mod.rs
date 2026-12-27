//! The ten looks. Each file dresses one house of `wars_levels`; read it as a list of what makes
//! that place different from the others.

mod annexes;
mod beach;
mod bungalow;
mod cabin;
mod cottage;
mod farm;
mod glass;
mod mansion;
mod shed;
mod town;
mod villa;

use glam::Vec3;
use wars_art::garden::{Between, Fence, Grounds, Land, Trees, Way};
use wars_art::home::{Coat, Fitting, Home, Thing};
use wars_art::house::Crook;
use wars_art::mesh::{Grain, Material, Mesh, Surface};
use wars_art::palette::{self as p, Rgb};
use wars_art::scenery::Kind;
use wars_art::sky::{self, Sky};
use wars_core::Owner;
use wars_levels::{Axis, House};

use self::annexes::{barn_leaves, bulbs, gate, vine};
use crate::fine::{self, Cover};
use crate::furniture::*;
use crate::rooms::{Den, railing};
use crate::shape::{Shape, cloth, glow, grit, leaves, paint, shiny, v, wood};
use crate::shell::{Style, Wing, chimney_top, fitting};
use crate::things::*;
use crate::trimmings::{Finish, Hanging, trimmings};

/// A house on its way to getting its look.
struct Site<'a> {
    house: &'a House,
    home: Home,
}

impl<'a> Site<'a> {
    fn new(house: &'a House, crook: Crook, mut grounds: Grounds) -> Self {
        // The way through the garden leads to the front door.
        grounds.door = house.blocks.iter().find_map(|b| {
            let door = b
                .garden_doors()
                .find(|d| d.side == wars_levels::Side::South)?;
            Some([b.at[0] + door.at, b.at[1] + b.size[1] * 0.5])
        });
        let home = Home {
            crook: Some(crook),
            grounds,
            sky: sky(&house.id),
            ..Home::default()
        };
        Self { house, home }
    }

    fn wing(&self, id: &str) -> Wing<'a> {
        Wing::new(self.house, id)
    }

    /// Paint for one wing.
    fn coat(&mut self, id: &str, coat: Coat) {
        let b = self.wing(id).block;
        let edge = |k: f32| [b.at[0] + k * b.size[0], b.at[1] + k * b.size[1]];
        self.home.coats.push(Coat {
            min: edge(-0.5),
            max: edge(0.5),
            ..coat
        });
    }

    /// Other paint for a part of the house, between two places along x. Call it before
    /// [`Self::coat`]. It must begin beside an inner wall and not on it.
    fn patch(&mut self, x: [f32; 2], coat: Coat) {
        let b = self.house.main();
        let z = [-0.5, 0.5].map(|k| b.at[1] + k * b.size[1]);
        self.home.coats.push(Coat {
            min: [x[0], z[0]],
            max: [x[1], z[1]],
            ..coat
        });
    }

    fn fit(&mut self, all: impl IntoIterator<Item = Fitting>) {
        self.home.fittings.extend(all);
    }

    /// The small shapes of a roof.
    fn roof(&mut self, wing: &Wing, cover: Cover) {
        let crook = self
            .home
            .crook
            .as_ref()
            .expect("every house bends a little");
        let all = fine::roof(wing, crook, &cover);
        self.home.fine.extend(all);
    }

    /// Wallpaper and furniture for the rooms.
    fn dens(&mut self, thick: f32, all: Vec<(&str, (Rgb, Material), Fill)>) {
        for (id, (color, material), fill) in all {
            let den = fill(Den::new(self.house, id, thick));
            self.home.rooms.push(den.paper(color, material));
            self.home.fittings.extend(den.fittings);
        }
    }

    /// Skirting, door frames, curtains and more for these rooms. `finish` gets the id of a room.
    fn finish(&mut self, finish: impl Fn(&str) -> Finish) {
        let rules = wars_levels::rules().expect("the rules load");
        let parts = self.house.parts(&rules);
        // A garage has bare walls.
        let main = &self.house.main().id;
        let mut rooms = self.house.rooms();
        rooms.retain(|r| &self.house.block_of(&r.id).id == main);
        self.fit(trimmings(&parts, &rooms, finish));
    }

    fn put(&mut self, mesh: Mesh, x: f32, z: f32, yaw: f32) {
        self.home.things.push(Thing {
            mesh,
            at: [x, z],
            yaw,
        });
    }

    fn chimneys(&mut self, rim: Surface, pots: u32) {
        for c in &self.house.chimneys {
            self.home.fittings.push(chimney_top(c, rim, pots));
        }
    }
}

type Fill = fn(Den) -> Den;

/// A light bend that suits a small house more than a large one.
fn crook(house: &House, lean: (f32, f32), twist: f32, flare: f32, sag: f32) -> Crook {
    let main = house.main();
    let half = |i: usize| main.at[i].abs() + main.size[i] * 0.5;
    let top = Wing::new(house, &main.id).top;
    Crook {
        half: (half(0), half(1)),
        lean,
        twist,
        flare,
        sag,
        sag_from: top - 0.6,
        sag_to: top + 1.2,
        // The ridge of a house with its gable to the front runs along Z.
        sag_along_x: main.span == Axis::Z,
    }
}

/// Boards up the front and the back, where the paint changes.
fn seam(x: f32, c: Rgb) -> Vec<Fitting> {
    let part = |(z, y): (f32, f32)| {
        let board = Shape::new().slab(v(x, y + 1.35, z * 4.02), v(0.2, 2.7, 0.12), paint(c));
        fitting(board.done(), v(x, y + 1.4, z * 3.95))
    };
    [(1.0, 0.0), (1.0, 2.7), (-1.0, 0.0), (-1.0, 2.7)]
        .map(part)
        .into()
}

fn tiles(c: Rgb) -> Surface {
    Surface::new(c, Material::Tiles)
}
fn boards(c: Rgb) -> Surface {
    Surface::new(c, Material::Boards)
}
const fn hex(c: u32) -> Rgb {
    Rgb::hex(c)
}

const BOARDS: Material = Material::Boards;
const PLAIN: Material = Material::Paint;
const BRICKS: Material = Material::Bricks;
const TILES: Material = Material::Tiles;

/// The sky over the house with this id. Free play can put it over any other house.
#[must_use]
pub fn sky(house: &str) -> Sky {
    match house {
        "garden_shed" => sky::SHED,
        "holiday_cabin" => sky::CABIN,
        "brick_cottage" => sky::COTTAGE,
        "bungalow" => sky::BUNGALOW,
        "beach_house" => sky::BEACH,
        "garden_villa" => sky::VILLA,
        "town_house" => sky::TOWN,
        "farmhouse" => sky::FARM,
        "glass_villa" => sky::GLASS,
        "grand_mansion" => sky::MANSION,
        _ => Sky::default(),
    }
}

/// What can lie beyond the fences at the house with this id. It has to suit the house and its sky.
#[must_use]
pub fn places(house: &str) -> &'static [Kind] {
    use Kind::{Forest, Lake, Plain, Sea, Street, Town};
    match house {
        "garden_shed" => &[Street, Plain, Forest],
        "holiday_cabin" => &[Forest, Plain, Lake],
        "bungalow" => &[Sea, Street, Plain],
        "beach_house" => &[Sea, Lake],
        "garden_villa" => &[Street, Town, Lake],
        "town_house" => &[Town, Street],
        "farmhouse" => &[Plain, Forest],
        "glass_villa" => &[Forest, Sea, Lake],
        "grand_mansion" => &[Forest, Lake, Street],
        _ => &[Street, Plain, Lake],
    }
}

/// The look of a level, with its neighbour living in it. A house without a look of its own gets the
/// plain one.
#[must_use]
pub fn home(house: &House) -> Home {
    look(house, Owner::Neighbour)
}

/// The look of your own house. You live in the same cottage as Mr Nowak, without his secrets.
#[must_use]
pub fn own_home(house: &House) -> Home {
    look(house, Owner::You)
}

fn look(house: &House, owner: Owner) -> Home {
    let mut home = match house.id.as_str() {
        "garden_shed" => shed::garden_shed(house),
        "holiday_cabin" => cabin::holiday_cabin(house),
        "brick_cottage" => cottage::brick_cottage(house, owner),
        "bungalow" => bungalow::bungalow(house),
        "beach_house" => beach::beach_house(house),
        "garden_villa" => villa::garden_villa(house),
        "town_house" => town::town_house(house),
        "farmhouse" => farm::farmhouse(house),
        "glass_villa" => glass::glass_villa(house),
        "grand_mansion" => mansion::grand_mansion(house),
        _ => Home::default(),
    };
    let annexes: Vec<_> = house.blocks[1..].iter().map(|b| (b.at, b.size)).collect();
    // What stood in the garden made room for them.
    home.things.retain(|t| {
        let (lo, hi) = t.mesh.bounds().unwrap_or_default();
        let r = hi.max(-lo);
        let r = r.x.max(r.z) * 0.8;
        annexes
            .iter()
            .all(|(at, size)| (0..2).any(|i| (t.at[i] - at[i]).abs() > size[i] * 0.5 + r))
    });
    let clear = &mut home.grounds.clear;
    clear.extend(house.footprints());
    for t in &home.things {
        let (lo, hi) = t.mesh.bounds().unwrap_or_default();
        let r = hi.max(-lo);
        let r = r.x.max(r.z) * 0.7;
        clear.push([t.at[0] - r, t.at[1] - r, t.at[0] + r, t.at[1] + r]);
    }
    home
}
