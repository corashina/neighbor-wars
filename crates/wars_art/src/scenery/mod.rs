//! What lies beyond the fence: a village street, an open plain, a forest below
//! mountains, a small place at the sea, the middle of a town, or a park at a lake.
//!
//! Nobody gets there and nothing there breaks, so it is made for a look from the gardens. Things
//! have no backs, and what is far away has few corners. Everything is one mesh. What moves has a
//! joint of its own, and [`Motion`] says where that is.
//!
//! The strips beside the plot stay free, because trucks and cranes drive there. So each kind of
//! scenery has a road or a track on both sides.

mod city;
mod forest;
mod ground;
mod kit;
mod lake;
pub mod look;
mod motion;
mod nature;
mod plain;
mod sea;
mod shade;
mod shore;
mod street;
mod town;
mod water;

pub use motion::{Motion, smoke};
pub use shade::{REACH, SIZE as SHADE};

use crate::garden::{Land, Trees};
use crate::mesh::{Mesh, Rng};
use crate::shader::MAX_JOINTS;
use glam::{Affine3A, Quat, Vec2, Vec3};
use rustc_hash::FxHashMap;
use shade::Shade;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Rows of houses along a street, with gardens, lamps and parked cars.
    #[default]
    Street,
    /// Fields to the horizon, a windmill and a farm.
    Plain,
    /// Dense trees that climb up to snowy mountains.
    Forest,
    /// A beach with a pier and a lighthouse, and houses on a hill.
    Sea,
    /// Tall houses with shops, and a square with the town hall.
    Town,
    /// A lake on one side and a park on the other one.
    Lake,
}

impl Kind {
    pub const ALL: [Self; 6] = [
        Self::Street,
        Self::Plain,
        Self::Forest,
        Self::Sea,
        Self::Town,
        Self::Lake,
    ];

    /// For saves and for the page.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Street => "street",
            Self::Plain => "plain",
            Self::Forest => "forest",
            Self::Sea => "sea",
            Self::Town => "town",
            Self::Lake => "lake",
        }
    }
}

/// Which scenery a fight has. Another seed puts other houses, trees and cars in other places.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Scenery {
    pub kind: Kind,
    pub seed: u32,
}

/// What the scenery has to suit.
#[derive(Clone, Copy, Debug)]
pub struct Around {
    /// Half the size of the plot, along x and z.
    pub half: Vec2,
    pub land: Land,
    pub trees: Trees,
    /// Points to the sun or the moon.
    pub sun: Vec3,
    /// 1 at night, when most windows are lit.
    pub dark: f32,
}

/// Scenery that is ready to draw.
#[derive(Clone, Debug, Default)]
pub struct Built {
    /// First what always shows, then what only fast PCs draw, then what moves.
    pub mesh: Mesh,
    /// Where the second and the third part begin, in triangles.
    pub parts: [u32; 2],
    /// One for each joint from 1 on. Joint 0 stands still.
    pub motions: Vec<Motion>,
    /// Where smoke comes out, see [`smoke`].
    pub chimneys: Vec<Vec3>,
    /// Shadows on the ground, [`SHADE`] bytes along each side. It covers [`REACH`] metres to each
    /// side of the middle, and 255 is the darkest.
    pub shade: Vec<u8>,
}

impl Scenery {
    pub fn build(self, around: &Around) -> Built {
        let mut set = Set {
            around: *around,
            rng: Rng::new(
                self.seed
                    .wrapping_mul(31)
                    .wrapping_add(self.kind as u32 + 7),
            ),
            still: Mesh::new(),
            small: Mesh::new(),
            moving: Mesh::new(),
            motions: Vec::new(),
            chimneys: Vec::new(),
            shade: Shade::new(around.sun),
        };
        match self.kind {
            Kind::Street => street::build(&mut set),
            Kind::Plain => plain::build(&mut set),
            Kind::Forest => forest::build(&mut set),
            Kind::Sea => sea::build(&mut set),
            Kind::Town => town::build(&mut set),
            Kind::Lake => lake::build(&mut set),
        }
        set.finish()
    }
}

/// Scenery that is being put together.
struct Set {
    around: Around,
    rng: Rng,
    still: Mesh,
    small: Mesh,
    moving: Mesh,
    motions: Vec<Motion>,
    chimneys: Vec<Vec3>,
    shade: Shade,
}

impl Set {
    /// Puts a thing with its foot at the origin on the ground, `size` times as large.
    fn put(&mut self, thing: &Mesh, at: Vec3, yaw: f32, size: f32) {
        let first = self.still.vertices.len();
        let place = Affine3A::from_scale_rotation_translation(
            Vec3::splat(size),
            Quat::from_rotation_y(yaw),
            at,
        );
        self.still.append_at(thing, place);
        // It is darker near the ground.
        for v in &mut self.still.vertices[first..] {
            let up = (v.pos[1] - at.y).max(0.0);
            v.color[3] = (255.0 * (1.0 - 0.45 * (-1.3 * up).exp())) as u8;
        }
        // What is fine moves over to the other mesh.
        let from = self.still.indices.len() - thing.indices.len();
        let all = self.still.indices.split_off(from);
        let mut moved = FxHashMap::default();
        for t in all.chunks_exact(3) {
            let corners = [t[0], t[1], t[2]].map(|i| self.still.vertices[i as usize]);
            if corners[0].info[3] != kit::FINE {
                self.shade.cast(corners.map(|v| v.position()), at.y);
                self.still.indices.extend(t);
                continue;
            }
            for (&i, mut v) in t.iter().zip(corners) {
                let new = *moved.entry(i).or_insert_with(|| {
                    v.info[3] = 0;
                    self.small.vertices.push(v);
                    self.small.vertices.len() as u32 - 1
                });
                self.small.indices.push(new);
            }
        }
    }

    /// The same for something that only fast PCs draw. It throws no shadow.
    fn put_small(&mut self, thing: &Mesh, at: Vec3, yaw: f32, size: f32) {
        let turn = Quat::from_rotation_y(yaw);
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
        let first = self.small.vertices.len();
        self.small.append_at(thing, place);
        for v in &mut self.small.vertices[first..] {
            v.info[3] = 0;
        }
    }

    /// Adds something that moves. Too many of them are left out.
    fn put_moving(&mut self, thing: &Mesh, motion: Motion) {
        if self.motions.len() + 1 >= MAX_JOINTS {
            return;
        }
        self.motions.push(motion);
        let first = self.moving.vertices.len();
        self.moving.append(thing);
        for v in &mut self.moving.vertices[first..] {
            v.info[3] = 0;
            v.info[1] = self.motions.len() as u8;
        }
    }

    fn finish(self) -> Built {
        let mut mesh = self.still;
        let mut parts = [mesh.triangle_count() as u32; 2];
        mesh.append(&self.small);
        parts[1] = mesh.triangle_count() as u32;
        mesh.append(&self.moving);
        Built {
            mesh,
            parts,
            motions: self.motions,
            chimneys: self.chimneys,
            shade: self.shade.finish(),
        }
    }

    /// Whether something happens that does so `share` of the time.
    fn chance(&mut self, share: f32) -> bool {
        self.rng.unit() < share
    }

    fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[(self.rng.unit() * all.len() as f32) as usize % all.len()]
    }

    /// Puts a list in another order.
    fn mix<T>(&mut self, all: &mut [T]) {
        for i in (1..all.len()).rev() {
            all.swap(i, (self.rng.unit() * (i + 1) as f32) as usize % (i + 1));
        }
    }
}

/// Turns something that looks along +Z so that it looks from one place to another.
fn facing(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    d.x.atan2(d.y)
}

/// A place on the ground.
fn on(at: Vec2, y: f32) -> Vec3 {
    Vec3::new(at.x, y, at.y)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::Grounds;
    use crate::house::tests::sound;

    #[test]
    fn sceneries_are_sound_and_leave_room_beside_the_plot() {
        let grounds = Grounds::default();
        let half = Vec2::new(12.0, 21.5);
        let around = Around {
            half,
            land: grounds.land,
            trees: grounds.trees,
            sun: Vec3::new(0.4, 0.6, 0.5).normalize(),
            dark: 0.0,
        };
        for kind in Kind::ALL {
            for seed in 0..8 {
                let built = Scenery { kind, seed }.build(&around);
                let [still, small] = built.parts;
                println!("{kind:?} {seed}: {still} triangles, {} fine", small - still);
                assert!(still <= 15_000, "{kind:?} {seed}: {still}");
                sound("scenery", &built.mesh);
                // Trucks and cranes drive here.
                for v in &built.mesh.vertices {
                    let p = v.position();
                    let lane = p.x.abs() < 19.0 && p.z.abs() < half.y;
                    assert!(v.info[1] > 0 || !lane || p.y < 0.5, "{kind:?} {seed}: {p}");
                }
            }
        }
    }
}
