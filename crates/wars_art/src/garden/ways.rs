//! The way from the front door to the fence. Each neighbour walks on something else.

use super::{Grounds, Parts, Plot, v};
use crate::house::kit::{lid, noise};
use crate::mesh::{Grain, Material, Mesh, Rng, Surface};
use crate::palette::{self, Rgb};
use glam::{FloatExt, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// What the way to the house is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    /// Stepping stones, none of them quite in line.
    #[default]
    Stones,
    /// The same, but somebody gave up after a few. The rest is trodden earth.
    Unfinished,
    /// Slices of a trunk.
    Slices,
    /// Brick with an edge, straight as a ruler.
    Bricks,
    /// Square slabs of concrete.
    Slabs,
    /// Old boards laid across the sand.
    Planks,
    /// Gravel in an even curve between two edges.
    Gravel,
    /// Black and white tiles.
    Chequer,
    /// Two ruts of a tractor.
    Ruts,
    /// Wide white plates.
    Plates,
    /// A broad drive of pale gravel between kerbs.
    Drive,
}

/// Where the way runs in the space of the house. It starts at a door and goes to +Z.
#[derive(Clone, Copy, Debug)]
pub(super) struct Walk {
    pub way: Way,
    /// The middle at the door.
    pub door: f32,
    pub from: f32,
    pub to: f32,
}

impl Walk {
    fn along(&self, z: f32) -> f32 {
        ((z - self.from) / (self.to - self.from)).clamp(0.0, 1.0)
    }

    /// Middle of the way at depth `z`.
    pub fn x(&self, z: f32) -> f32 {
        let t = self.along(z);
        let winding = 0.45 * (t * PI).sin() * (t * 5.0).cos();
        self.door
            + match self.way {
                Way::Stones | Way::Unfinished | Way::Slices => winding,
                Way::Planks => 0.6 * winding,
                Way::Gravel => 0.75 * (t * PI * 2.0).sin(),
                Way::Ruts => 0.35 * t * t,
                Way::Bricks | Way::Slabs | Way::Chequer | Way::Plates | Way::Drive => 0.0,
            }
    }

    pub fn half_width(&self) -> f32 {
        match self.way {
            Way::Ruts | Way::Plates => 0.9,
            Way::Drive => 1.0,
            _ => 0.55,
        }
    }

    /// Colour of the trodden grass around the way, and how much of it shows.
    pub fn worn(&self, path: Rgb, z: f32) -> (Rgb, f32) {
        let earth = palette::SOIL_TOPSOIL.mix(palette::SOIL_GRAVEL, 0.45);
        match self.way {
            Way::Unfinished if self.along(z) > 0.35 => (earth, 1.1),
            Way::Ruts => (earth, 0.45),
            Way::Bricks | Way::Gravel | Way::Chequer | Way::Plates | Way::Drive => (path, 0.0),
            _ => (path, 0.35),
        }
    }
}

/// Lays the way. Each part can sink into a hole without the others.
pub(super) fn lay(parts: &mut Parts, p: &Plot, grounds: &Grounds) {
    let walk = &p.walk;
    let mut rng = Rng::new(177);
    match walk.way {
        Way::Stones => stones(parts, p, grounds.path, walk.to, &mut rng),
        Way::Unfinished => {
            let last = walk.from + 0.38 * (walk.to - walk.from);
            stones(parts, p, grounds.path, last, &mut rng);
            // The others still wait here.
            let (x, z) = (walk.x(last) + 0.95, last + 0.1);
            parts.start(x, z);
            for i in 0..4 {
                let at = v(x + rng.range(-0.05, 0.05), 0.085 * i as f32, z);
                stone(
                    &mut parts.mesh,
                    at,
                    (0.34, 0.25),
                    0.085,
                    grounds.path,
                    &mut rng,
                );
            }
        }
        Way::Slices => slices(parts, p, &mut rng),
        Way::Bricks => {
            let brick = Surface::new(palette::BRICK.mix(palette::MORTAR, 0.25), Material::Bricks);
            let edge = Surface::new(palette::BRICK.shade(0.8), Material::Bricks);
            ribbon(parts, p, 1.0, 0.45, 0.03, brick);
            for side in [-1.0, 1.0] {
                band(parts, p, side * 0.52, 0.1, 1.0, 0.075, edge);
            }
        }
        Way::Slabs => {
            let one = Surface::new(grounds.path, Material::Grit);
            plates(parts, p, (1.02, 0.68), 0.07, 0.03, one, &mut rng);
        }
        Way::Plates => {
            let one = Surface::new(grounds.path, Material::Plaster);
            plates(parts, p, (1.75, 0.85), 0.27, 0.0, one, &mut rng);
        }
        Way::Planks => planks(parts, p, grounds.path, &mut rng),
        Way::Gravel => {
            let gravel = palette::SOIL_GRAVEL.mix(palette::MORTAR, 0.6);
            ribbon(
                parts,
                p,
                0.5,
                0.42,
                0.02,
                Surface::new(gravel, Material::Grit),
            );
            let edge = Surface::new(palette::ROOF_SLATE, Material::Grit);
            for side in [-1.0, 1.0] {
                band(parts, p, side * 0.46, 0.07, 0.5, 0.08, edge);
            }
        }
        Way::Chequer => chequer(parts, p),
        Way::Ruts => ruts(parts, p),
        Way::Drive => {
            ribbon(
                parts,
                p,
                1.0,
                0.86,
                0.02,
                Surface::new(grounds.path, Material::Grit),
            );
            let kerb = Surface::new(palette::PATH_STONE.shade(0.8), Material::Stone);
            for side in [-1.0, 1.0] {
                band(parts, p, side * 0.93, 0.15, 1.0, 0.09, kerb);
            }
        }
    }
}

/// A flat strip with its sides, in steps of `step` metres (6 triangles each).
fn ribbon(parts: &mut Parts, p: &Plot, step: f32, half: f32, up: f32, s: Surface) {
    band(parts, p, 0.0, half * 2.0, step, up, s);
}

/// The same beside the middle of the way.
fn band(parts: &mut Parts, p: &Plot, off: f32, width: f32, step: f32, up: f32, s: Surface) {
    let walk = &p.walk;
    let from = walk.from + 0.1;
    let steps = ((walk.to - from) / step).round().max(1.0);
    // Two steps are one thing.
    for i in 0..steps as u32 {
        let at = |i: u32| {
            let z = from.lerp(walk.to, i as f32 / steps);
            let slope = (walk.x(z + 0.05) - walk.x(z - 0.05)) / 0.1;
            let side = v(1.0, 0.0, -slope).normalize();
            let middle = v(walk.x(z), 0.0, z) + side * off;
            [middle - side * width * 0.5, middle + side * width * 0.5]
        };
        let ([a, b], [d, c]) = (at(i), at(i + 1));
        let m = &mut parts.mesh;
        if i % 2 == 0 {
            let foot = (a + c) * 0.5;
            parts
                .starts
                .push((m.vertices.len(), glam::Vec2::new(foot.x, foot.z)));
        }
        let (top, low) = (Vec3::Y * up, Vec3::Y * 0.05);
        m.panel([a + top, d + top, c + top, b + top], s);
        let side = s.color(s.color.shade(0.8));
        m.panel([a - low, d - low, d + top, a + top], side);
        m.panel([c - low, b - low, b + top, c + top], side);
    }
}

fn stones(parts: &mut Parts, p: &Plot, path: Rgb, to: f32, rng: &mut Rng) {
    let mut z = p.walk.from + 0.45;
    let mut side = 0.1;
    while z < to {
        let size = (rng.range(0.42, 0.56), rng.range(0.24, 0.31));
        let x = p.walk.x(z) + side;
        parts.start(x, z);
        let at = v(x, p.height(x, z), z);
        stone(&mut parts.mesh, at, size, 0.058, path, rng);
        z += size.1 * 2.0 + rng.range(0.1, 0.2);
        side = -side;
    }
}

/// A flat stone with an uneven outline (55 triangles).
fn stone(m: &mut Mesh, at: Vec3, (rx, rz): (f32, f32), up: f32, path: Rgb, rng: &mut Rng) {
    let turn = rng.range(-0.3, 0.3);
    let c = Surface::new(
        path.mix(palette::CONCRETE, rng.unit() * 0.5)
            .shade(rng.range(0.92, 1.1)),
        Material::Grit,
    );
    const N: usize = 11;
    let wobble: [f32; N] = std::array::from_fn(|_| rng.range(0.93, 1.06));
    let ring = |m: &mut Mesh, k: f32, h: f32, up: f32| -> [u32; N] {
        std::array::from_fn(|q| {
            let (s, co) = (q as f32 / N as f32 * TAU).sin_cos();
            let d = Quat::from_rotation_y(turn) * v(co * rx * wobble[q], 0.0, s * rz * wobble[q]);
            let n = d.normalize() * (1.0 - up) + Vec3::Y * up;
            m.vertex(at + Vec3::Y * h + d * k, n, c)
        })
    };
    let hub = m.vertex(at + Vec3::Y * (up + 0.004), Vec3::Y, c);
    let (top, rim, low) = (
        ring(m, 0.84, up, 1.0),
        ring(m, 1.0, up - 0.033, 0.25),
        ring(m, 1.02, -0.04, 0.0),
    );
    for a in 0..N {
        let b = (a + 1) % N;
        m.tri(hub, top[b], top[a]);
        m.quad(top[a], top[b], rim[b], rim[a]);
        m.quad(rim[a], rim[b], low[b], low[a]);
    }
}

/// Slices of one trunk after the other, two abreast where there was enough (32 triangles each).
fn slices(parts: &mut Parts, p: &Plot, rng: &mut Rng) {
    const N: u32 = 8;
    let mut z = p.walk.from + 0.45;
    let mut side = 1.0;
    while z < p.walk.to - 0.2 {
        let r = rng.range(0.2, 0.34);
        let x = p.walk.x(z) + side * rng.range(0.12, 0.24);
        parts.start(x, z);
        let m = &mut parts.mesh;
        let tone = rng.range(0.9, 1.1);
        let pale = palette::WOOD_LIGHT.mix(palette::PAPER, 0.4).shade(tone);
        let bark = Surface::wood(palette::WOOD_DARK.shade(tone), Grain::Y);
        let face = |c: Rgb| Surface::wood(c, Grain::Y);
        let up = rng.range(0.05, 0.09);
        let hub = m.vertex(
            v(x, up, z),
            Vec3::Y,
            face(pale.mix(palette::WOOD_LIGHT, 0.8)),
        );
        for (k, y, s, n) in [
            (0.86, up, face(pale), 1.0),
            (0.87, up, bark, 1.0),
            (1.0, up, bark, 0.4),
            (1.03, -0.04, bark, 0.0),
        ] {
            for q in 0..N {
                let (sn, cs) = ((q as f32 + tone * 9.0) * TAU / N as f32).sin_cos();
                let out = v(cs, 0.0, sn);
                let at = v(x, y, z) + out * (r * k);
                m.vertex(at, out * (1.0 - n) + Vec3::Y * n, s);
            }
        }
        for a in 0..N {
            let b = (a + 1) % N;
            m.tri(hub, hub + 1 + b, hub + 1 + a);
            for ring in [1, 2] {
                let (i, o) = (hub + 1 + ring * N, hub + 1 + (ring + 1) * N);
                m.quad(i + a, i + b, o + b, o + a);
            }
        }
        z += r * rng.range(1.25, 1.6);
        side = -side;
    }
}

/// Slabs across the way, `gap` metres apart. `slack` is how far they have sunk and turned.
fn plates(
    parts: &mut Parts,
    p: &Plot,
    (w, d): (f32, f32),
    gap: f32,
    slack: f32,
    s: Surface,
    rng: &mut Rng,
) {
    let mut z = p.walk.from + 0.2 + d * 0.5;
    while z + d * 0.4 < p.walk.to {
        let x = p.walk.x(z) + rng.range(-1.0, 1.0) * slack;
        let turn = Quat::from_rotation_y(rng.range(-1.0, 1.0) * slack)
            * Quat::from_rotation_z(rng.range(-0.5, 0.5) * slack);
        let up = 0.055;
        let corner = |x: f32, y: f32, z: f32| turn * v(x * w * 0.5, y, z * d * 0.5);
        let ring = |y: f32| {
            [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
                .map(|(a, b)| corner(a, y, b) + v(x, 0.0, z))
        };
        parts.start(x, z);
        let tone = s.color(s.color.shade(1.0 + rng.range(-2.0, 2.0) * slack));
        lid(&mut parts.mesh, ring(up), ring(-0.04), 0.018, tone);
        z += d + gap;
    }
}

/// Boards from the beach, as they came.
fn planks(parts: &mut Parts, p: &Plot, path: Rgb, rng: &mut Rng) {
    let mut z = p.walk.from + 0.3;
    let mut i = 0;
    while z < p.walk.to - 0.1 {
        let (half, deep) = (rng.range(0.42, 0.62), rng.range(0.085, 0.12));
        let x = p.walk.x(z) + rng.range(-0.06, 0.06);
        let turn = Quat::from_rotation_y(rng.range(-0.11, 0.11));
        let ring = |y: f32| {
            [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
                .map(|(a, b)| turn * v(a * half, y, b * deep) + v(x, 0.0, z))
        };
        // One was a piece of a boat.
        let c = if i == 13 { palette::ROOF_SEA } else { path };
        let s = Surface::wood(c.shade(rng.range(0.8, 1.1)), Grain::X);
        parts.start(x, z);
        let (top, low) = (ring(rng.range(0.03, 0.055)), ring(-0.03));
        parts.mesh.panel(top, s);
        for k in 0..4 {
            let j = (k + 1) % 4;
            parts.mesh.panel([low[k], low[j], top[j], top[k]], s);
        }
        z += deep * 2.0 + rng.range(0.03, 0.1);
        i += 1;
    }
}

/// Black and white tiles between two borders.
fn chequer(parts: &mut Parts, p: &Plot) {
    const SIDE: f32 = 0.31;
    let walk = &p.walk;
    let rows = ((walk.to - walk.from - 0.1) / SIDE) as u32;
    let colours = [palette::CLOUD, palette::CABLE_BLACK];
    for row in 0..rows {
        let z = walk.from + 0.1 + SIDE * row as f32;
        if row % 4 == 0 {
            parts.start(walk.door, z + SIDE * 2.0);
        }
        for k in 0..3 {
            let x = walk.door + SIDE * (k as f32 - 1.5);
            let c = colours[((row + k) % 2) as usize];
            let s = Surface::new(c, Material::Plaster);
            let y = 0.03;
            let q = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)];
            let q = q.map(|(a, b)| v(x + a * SIDE, y, z + b * SIDE));
            parts.mesh.panel(q, s);
        }
    }
    let edge = Surface::new(palette::ROOF_PLUM.shade(0.9), Material::Plaster);
    for side in [-1.0, 1.0] {
        band(parts, p, side * (SIDE * 1.5 + 0.05), 0.1, 1.0, 0.05, edge);
    }
}

/// Mud that the wheels of a tractor pressed down, with a wavy edge.
fn ruts(parts: &mut Parts, p: &Plot) {
    const STEP: f32 = 0.5;
    let walk = &p.walk;
    let mud = Surface::new(
        palette::SOIL_TOPSOIL
            .mix(palette::SOIL_GRAVEL, 0.45)
            .shade(0.6),
        Material::Grit,
    );
    let steps = ((walk.to - walk.from - 0.2) / STEP) as i32;
    for (number, side) in [(0, -0.62), (1, 0.62)] {
        for i in 0..steps {
            let edge = |i: i32, k: i32| {
                let z = walk.from + 0.2 + STEP * i as f32;
                let wild = 0.12 * noise(31 + number, i, k);
                let out = if k == 0 { -0.14 - wild } else { 0.14 + wild };
                v(walk.x(z) + side + out, 0.012, z)
            };
            if i % 2 == 0 {
                let at = edge(i + 1, 0);
                parts.start(at.x, at.z);
            }
            let s = mud.color(mud.color.shade(0.92 + 0.2 * noise(33, i, number as i32)));
            parts
                .mesh
                .panel([edge(i, 0), edge(i + 1, 0), edge(i + 1, 1), edge(i, 1)], s);
        }
    }
}
