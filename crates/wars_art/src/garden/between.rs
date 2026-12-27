//! The low fence between the two gardens. It belongs to the neighbour and tells one thing about
//! them, right where you look when a fight starts.
//!
//! One must see through all of them, because the fight comes from the other side. You stand on the
//! side of +Z and the fence runs along x. Toy cars and animals pass below it, so none of them has a
//! wall at its foot.

use super::{ease, picket_fence, pickets, rope_tube, soft, v};
use crate::house::kit::{lid, noise, slab};
use crate::mesh::{Grain, Material, Mesh, Surface, frame};
use crate::palette::{self, Rgb};
use glam::{FloatExt, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// What stands between the gardens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Between {
    /// White pickets.
    #[default]
    Pickets,
    /// The same, mended with a cupboard door and whatever else was left over.
    Patched,
    /// Split logs on crossed stakes, with a towel and socks that have to dry.
    Logs,
    /// Low brick posts and painted bars, and a sign against parking.
    Bricks,
    /// Wire mesh. A dog dug a hole under it and left a shoe there.
    Wire,
    /// Driftwood and ropes with a buoy.
    Driftwood,
    /// A trellis with clipped plants, all alike, and a staff to measure them.
    Trellis,
    /// Black railings that hold an aerial and its cable.
    Aerial,
    /// Farm wire on rough posts. A football is stuck on one.
    Farm,
    /// Thin steel cables, and a windsock for the helicopter.
    Cables,
    /// Stone balusters with a very large mousetrap.
    Balusters,
}

const UP: Vec3 = Vec3::Y;

impl Between {
    /// One length from post to post. `h` is its height.
    pub(super) fn length(self, a: Vec3, b: Vec3, h: f32, seed: u32) -> Mesh {
        let here = |x: f32| (a.x..b.x).contains(&x).then_some(x);
        match self {
            Self::Pickets => picket_fence(a, b, h, palette::TRIM_CREAM, seed),
            Self::Patched => patched(a, b, h, seed, here(1.2).is_some()),
            Self::Logs => logs(a, b, h, seed, here(1.2).is_some()),
            Self::Bricks => bricks(a, b, h, here(2.0)),
            Self::Wire => wire(a, b, h, here(1.75)),
            Self::Driftwood => driftwood(a, b, h, seed, here(1.75)),
            Self::Trellis => trellis(a, b, h, here(1.33)),
            Self::Aerial => railings(a, b, h, here(1.2).is_some(), here(0.0).is_some()),
            Self::Farm => farm(a, b, h, seed, here(1.2).is_some()),
            Self::Cables => cables(a, b, h, here(-1.1).is_some()),
            Self::Balusters => balusters(a, b, h, here(1.75)),
        }
    }
}

/// A beam with a flat end at `b` (10 triangles). `size.0` goes along x on something upright, else
/// along z.
fn beam(m: &mut Mesh, a: Vec3, b: Vec3, size: (f32, f32), taper: f32, s: Surface) {
    let (x, _, z) = frame(b - a);
    let (x, z) = (x * size.0 * 0.5, z * size.1 * 0.5);
    let ring = |at: Vec3, k: f32| [x + z, x - z, -x - z, z - x].map(|d| at + d * k);
    let (low, top) = (ring(a, 1.0), ring(b, taper));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.panel([low[i], low[j], top[j], top[i]], s);
    }
    m.panel(top, s);
    if size.0.max(size.1) < 0.12 {
        let sides = (0..4).flat_map(|i| [i, (i + 1) % 4, (i + 1) % 4, i]);
        keep(m, sides.chain(0..4), s);
    }
}

/// Copies for the distance join corners that are close and alike, and thin bars would be gone. So
/// the edges of the last bar get different grains, which nobody sees on paint and steel.
fn keep(m: &mut Mesh, edges: impl Iterator<Item = u8>, s: Surface) {
    if matches!(s.material, Material::Paint | Material::Shiny) {
        let edges: Vec<u8> = edges.collect();
        let from = m.vertices.len() - edges.len();
        for (v, edge) in m.vertices[from..].iter_mut().zip(edges) {
            v.info[2] = edge.min(2);
        }
    }
}

/// A round bar or a rope (6 triangles for each step).
fn line(m: &mut Mesh, path: &[(Vec3, f32)], s: Surface) {
    rope_tube(m, path, s);
    let sides = [1, 0, 0, 1, 2, 1, 1, 2, 0, 2, 2, 0];
    keep(m, (1..path.len()).flat_map(|_| sides), s);
}

/// A flat strip that looks to both gardens (4 triangles).
fn strip(m: &mut Mesh, a: Vec3, b: Vec3, width: f32, s: Surface) {
    let up = Vec3::Z.cross(b - a).normalize_or(UP) * (width * 0.5);
    m.panel([a - up, b - up, b + up, a + up], s);
    m.panel([a + up, b + up, b - up, a - up], s);
    keep(m, [0, 0, 1, 1, 1, 1, 0, 0].into_iter(), s);
}

/// A trunk with flat sides and a flat end.
fn pole(m: &mut Mesh, path: &[(Vec3, f32)], sides: usize, s: Surface) {
    let ring = |(at, r): (Vec3, f32), along: Vec3| -> Vec<Vec3> {
        let (x, _, z) = frame(along);
        let turn = |i: usize| (i as f32 * TAU / sides as f32).sin_cos();
        let corners = (0..sides).map(turn);
        corners.map(|(sn, cs)| at + (x * cs + z * sn) * r).collect()
    };
    let along = path[path.len() - 1].0 - path[0].0;
    for w in path.windows(2) {
        let (p, q) = (ring(w[0], along), ring(w[1], along));
        for i in 0..sides {
            let j = (i + 1) % sides;
            m.panel([p[j], p[i], q[i], q[j]], s);
        }
    }
    let end = ring(path[path.len() - 1], along);
    let ids: Vec<u32> = end.iter().map(|&p| m.vertex(p, along, s)).collect();
    for i in 1..sides - 1 {
        m.tri(ids[0], ids[i + 1], ids[i]);
    }
}

/// A round plate that looks to +Z.
fn disc(m: &mut Mesh, at: Vec3, r: f32, s: Surface) {
    const N: u32 = 14;
    let hub = m.vertex(at, Vec3::Z, s);
    for i in 0..N {
        let (sn, cs) = (i as f32 * TAU / N as f32).sin_cos();
        m.vertex(at + v(cs, sn, 0.0) * r, Vec3::Z, s);
    }
    for i in 0..N {
        m.tri(hub, hub + 1 + i, hub + 1 + (i + 1) % N);
    }
}

fn wood(c: Rgb, grain: Grain) -> Surface {
    Surface::wood(c, grain)
}

fn patched(a: Vec3, b: Vec3, h: f32, seed: u32, mended: bool) -> Mesh {
    let white = palette::TRIM_CREAM;
    // The first three made room for the door and a gap.
    let mut m = pickets(a, b, h, white, seed, |i| mended && i < 4);
    if !mended {
        return m;
    }
    // A door from the kitchen that nobody was to know about.
    let first = m.vertices.len();
    let paint = Surface::paint(palette::DOOR_RED);
    let face = |x: f32, y: f32, z: f32, w: f32, t: f32| {
        [
            v(x, y, z),
            v(x + w, y, z),
            v(x + w, y + t, z),
            v(x, y + t, z),
        ]
    };
    let dark = paint.color(palette::DOOR_RED.shade(0.72));
    let (front, back) = (
        face(0.0, 0.0, 0.03, 0.62, 1.16),
        face(0.0, 0.0, -0.03, 0.62, 1.16),
    );
    lid(&mut m, front, back, 0.02, paint);
    m.panel([back[1], back[0], back[3], back[2]], dark);
    for (y, t) in [(0.1, 0.4), (0.6, 0.46)] {
        m.panel(face(0.09, y, 0.032, 0.44, t), dark);
        m.panel(face(0.12, y + 0.03, 0.036, 0.38, t - 0.06), paint);
    }
    let brass = Surface::new(palette::MONEY.shade(0.9), Material::Shiny);
    m.ball(
        v(0.545, 0.55, 0.06),
        Vec3::splat(0.042),
        Quat::IDENTITY,
        4,
        brass,
    );
    m.bend_from(first, |p| {
        Quat::from_rotation_z(0.07) * p + a + v(0.13, 0.0, 0.03)
    });
    // One plank from the wall of his house, across the gap, and one that never saw paint.
    let teal = wood(palette::WALL_TEAL, Grain::X);
    beam(
        &mut m,
        a + v(0.6, 0.79, 0.09),
        a + v(2.14, 1.0, 0.05),
        (0.035, 0.17),
        1.0,
        teal,
    );
    let raw = wood(palette::WOOD_LIGHT, Grain::Y);
    beam(
        &mut m,
        a + v(1.62, -0.05, 0.02),
        a + v(1.52, h * 1.12, 0.02),
        (0.15, 0.04),
        1.0,
        raw,
    );
    m
}

/// A quarter of a trunk: bark on one side and pale wood on the two others (8 triangles).
fn split(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, turn: f32, color: Rgb) {
    let (x, _, z) = frame(b - a);
    let d = [0.0, 1.0, 2.0].map(|i: f32| {
        let (sn, cs) = (turn + i * TAU / 3.0).sin_cos();
        x * cs + z * sn
    });
    let bark = wood(palette::WOOD_DARK.mix(color, 0.2), Grain::X);
    let pale = wood(color.mix(palette::PAPER, 0.15), Grain::X);
    for i in 0..3 {
        let (p, q) = (d[(i + 1) % 3] * r, d[i] * r);
        let s = if i == 0 { bark } else { pale };
        m.panel([a + p, a + q, b + q * 0.85, b + p * 0.85], s);
    }
    for (at, k, n) in [(a, 1.0, a - b), (b, 0.85, b - a)] {
        let mut t = d.map(|d| m.vertex(at + d * (r * k), n, pale));
        if n.dot(b - a) > 0.0 {
            t.reverse();
        }
        m.tri(t[0], t[1], t[2]);
    }
}

fn logs(a: Vec3, b: Vec3, h: f32, seed: u32, washing: bool) -> Mesh {
    let mut m = Mesh::new();
    let n = |k: i32| noise(seed, k, 6) - 0.5;
    let honey = palette::WOOD_LIGHT.mix(palette::WALL_HONEY, 0.4);
    for (k, side) in [(0, 1.0), (1, -1.0)] {
        let foot = a + v(0.09 * side, -0.05, 0.3 * side);
        let top = a + v(0.09 * side + 0.1 * n(k), h * 1.1, -0.16 * side);
        let bark = wood(palette::WOOD_DARK.shade(0.95 + 0.2 * n(k + 2)), Grain::Y);
        pole(&mut m, &[(foot, 0.075), (top, 0.055)], 5, bark);
    }
    let over = v(0.16, 0.0, 0.0);
    for (k, y, z) in [(4, 0.3, 0.13), (6, 0.62, 0.0), (8, 0.97, -0.02)] {
        let (p, q) = (a + UP * (y + 0.1 * n(k)), b + UP * (y + 0.1 * n(k + 1)));
        let turn = 0.6 + 3.0 * n(k + 10);
        let c = honey.shade(1.0 + 0.2 * n(k + 11));
        split(
            &mut m,
            p - over + Vec3::Z * z,
            q + over + Vec3::Z * z,
            0.105,
            turn,
            c,
        );
    }
    if washing {
        let top = |x: f32| {
            let t = (x - a.x) / (b.x - a.x);
            v(x, (0.97 + 0.1 * n(8)).lerp(0.97 + 0.1 * n(9), t) + 0.1, 0.0)
        };
        towel(&mut m, top(a.x + 0.3), top(a.x + 0.92));
        for (x, turn) in [(1.14, 0.05), (1.4, -0.08)] {
            sock(&mut m, top(a.x + x) + v(0.0, 0.02, 0.14), turn);
        }
    }
    m
}

/// A striped towel over a rail, from its left end to the right one.
fn towel(m: &mut Mesh, a: Vec3, b: Vec3) {
    let blue = soft(palette::PIPE_WATER.mix(palette::WALL_NAVY, 0.25));
    let white = soft(palette::CLOUD);
    let fold = |t: f32| {
        // Up behind the rail, over it and down in front.
        let wave = 0.02 * (t * 9.0).sin();
        match t {
            t if t < 0.0 => v(0.0, t, -0.12),
            _ => v(0.0, -t, 0.15 + wave),
        }
    };
    let mut rows = vec![-0.3f32, -0.02];
    rows.extend((0..=5).map(|i| 0.01 + 0.13 * i as f32));
    for (i, w) in rows.windows(2).enumerate() {
        let (p, q) = (fold(w[0]), fold(w[1]));
        let s = if i % 2 == 0 { white } else { blue };
        let q = [a + q, b + q + v(0.015, 0.0, 0.02), b + p, a + p];
        m.panel(q, s);
        m.panel([q[1], q[0], q[3], q[2]], s);
    }
}

/// A long sock with red rings, held at its top.
fn sock(m: &mut Mesh, at: Vec3, turn: f32) {
    let first = m.vertices.len();
    let (red, white) = (soft(palette::DOOR_RED), soft(palette::CLOUD));
    let flat = |x0: f32, x1: f32, y0: f32, y1: f32, z: f32| {
        [v(x0, y0, z), v(x1, y0, z), v(x1, y1, z), v(x0, y1, z)]
    };
    let mut piece = |x0: f32, x1: f32, y0: f32, y1: f32, s: Surface| {
        slab(
            m,
            flat(x0, x1, y0, y1, 0.022),
            flat(x0, x1, y0, y1, -0.022),
            s,
            s,
            s,
        );
    };
    for i in 0..5 {
        let y = -0.1 * i as f32;
        piece(
            -0.055,
            0.055,
            y - 0.1,
            y,
            if i % 2 == 0 { red } else { white },
        );
    }
    piece(-0.055, 0.17, -0.6, -0.5, red);
    m.bend_from(first, |p| at + Quat::from_rotation_z(turn) * p);
}

fn bricks(a: Vec3, b: Vec3, h: f32, sign: Option<f32>) -> Mesh {
    let mut m = Mesh::new();
    let brick = Surface::new(palette::BRICK, Material::Bricks);
    let stone = Surface::new(palette::PATH_STONE, Material::Grit);
    let paint = Surface::paint(palette::TRIM_CREAM);
    beam(
        &mut m,
        a - UP * 0.05,
        a + UP * (h * 0.93),
        (0.34, 0.34),
        1.0,
        brick,
    );
    beam(
        &mut m,
        a + UP * (h * 0.93),
        a + UP * (h * 0.98),
        (0.44, 0.44),
        1.0,
        stone,
    );
    beam(
        &mut m,
        a + UP * (h * 0.98),
        a + UP * (h * 1.1),
        (0.44, 0.44),
        0.25,
        stone,
    );
    // A course of brick level with the lawn. A wall would stop what comes below the fence.
    let (p, q) = (a + v(0.17, 0.0, 0.0), b - v(0.17, 0.0, 0.0));
    beam(&mut m, p, q, (0.26, 0.09), 1.0, brick);
    for y in [0.27, h * 0.84] {
        beam(&mut m, p + UP * y, q + UP * y, (0.035, 0.05), 1.0, paint);
    }
    for i in 0..9 {
        let at = p.lerp(q, (i as f32 + 0.5) / 9.0);
        line(
            &mut m,
            &[(at + UP * 0.19, 0.022), (at + UP * h * 0.84, 0.022)],
            paint,
        );
    }
    if let Some(x) = sign {
        // No parking. He means you.
        let at = v(x, 0.68, 0.045);
        let back = Surface::paint(palette::METAL);
        let first = m.vertices.len();
        disc(&mut m, v(0.0, 0.0, 0.0), 0.23, back);
        m.bend_from(first, |p| {
            Quat::from_rotation_y(PI) * p + at - Vec3::Z * 0.004
        });
        let red = Surface::paint(palette::DOOR_RED);
        disc(&mut m, at, 0.23, red);
        let blue = Surface::paint(palette::PIPE_WATER.mix(palette::WALL_NAVY, 0.6));
        disc(&mut m, at + Vec3::Z * 0.006, 0.175, blue);
        let d = v(-0.125, 0.125, 0.0);
        let w = v(0.02, 0.02, 0.0);
        let bar = [at - d - w, at - d + w, at + d + w, at + d - w].map(|p| p + Vec3::Z * 0.012);
        m.panel(bar, red);
    }
    m
}

/// Half the width of the hole under the wire, and its height.
const HOLE: (f32, f32) = (0.46, 0.42);

fn wire(a: Vec3, b: Vec3, h: f32, hole: Option<f32>) -> Mesh {
    let mut m = Mesh::new();
    let paint = Surface::paint(palette::WALL_CORAL);
    let zinc = Surface::paint(palette::METAL.mix(palette::CLOUD, 0.3));
    beam(&mut m, a - UP * 0.05, a + UP * h, (0.09, 0.09), 1.0, paint);
    beam(
        &mut m,
        a + UP * (h - 0.06),
        b + UP * (h - 0.06),
        (0.05, 0.05),
        1.0,
        paint,
    );
    let (low, top) = (0.05, h - 0.08);
    // Where the wire ends below. The dog bent it up.
    let hem = |x: f32| {
        let up = hole.map_or(0.0, |at| 1.0 - ((x - at) / HOLE.0).powi(2));
        low + HOLE.1 * up.max(0.0)
    };
    let cells = ((b.x - a.x) / 0.23).round();
    let cell = (b.x - a.x) / cells;
    let rows = (top - low) / cell;
    for way in [1.0f32, -1.0] {
        for i in 0..(cells + rows.ceil()) as i32 {
            // From the top down and to the side, until the hem or the next post.
            let from = if way > 0.0 { a.x } else { b.x } + way * (i as f32 + 0.5) * cell;
            let place = |t: f32| v(from - way * t, top - t, 0.0);
            let inside = |p: Vec3| (a.x..=b.x).contains(&p.x) && p.y >= hem(p.x);
            let steps = (0..=((top - low) / 0.02) as i32).map(|k| k as f32 * 0.02);
            let mut seen = steps.skip_while(|&t| !inside(place(t))).peekable();
            let Some(&start) = seen.peek() else { continue };
            let end = seen.take_while(|&t| inside(place(t))).last();
            let end = end.unwrap_or(start);
            if end - start > 0.05 {
                strip(&mut m, place(start), place(end), 0.013, zinc);
            }
        }
    }
    let Some(x) = hole else { return m };
    let steps = 8;
    let edge = |i: i32| {
        let x = x + HOLE.0 * (i as f32 / steps as f32 * 2.0 - 1.0);
        v(x, hem(x), 0.05 * (hem(x) - low) / HOLE.1)
    };
    for i in 0..steps {
        strip(&mut m, edge(i), edge(i + 1), 0.022, zinc);
    }
    dug(&mut m, v(x, 0.0, 0.0));
    shoe(&mut m, v(x + 0.38, 0.09, 0.27), -0.5);
    m
}

/// A shallow hole with the earth around it.
fn dug(m: &mut Mesh, at: Vec3) {
    const N: u32 = 12;
    let dark = Surface::new(palette::SOIL_MUD.shade(0.7), Material::Grit);
    let earth = Surface::new(palette::SOIL_TOPSOIL, Material::Grit);
    let hub = m.vertex(at + UP * 0.015, UP, dark);
    // Out of the hole, up the heap and down to the lawn.
    for (r, y, s) in [
        (0.26, 0.02, dark),
        (0.3, 0.03, earth),
        (0.42, 0.12, earth),
        (0.58, -0.01, earth),
    ] {
        for i in 0..N {
            let (sn, cs) = (i as f32 * TAU / N as f32).sin_cos();
            let wild = noise(5, i as i32, 0);
            let out = r * (0.9 + 0.25 * wild);
            // Most of the earth lies on your side.
            let up = y * (0.35 + 0.45 * wild + 0.5 * sn.max(0.0));
            let p = at
                + v(
                    cs * out * 1.1,
                    if y > 0.05 { up } else { y },
                    sn * out * 0.8,
                );
            // Out of the hole and over the heap.
            let tilt = if r > 0.5 {
                0.9
            } else if r > 0.4 {
                0.0
            } else {
                -0.6
            };
            let n = v(cs * tilt, 1.0, sn * tilt);
            m.vertex(p, n, s);
        }
    }
    for i in 0..N {
        let j = (i + 1) % N;
        m.tri(hub, hub + 1 + j, hub + 1 + i);
        for ring in 0..3 {
            let (p, q) = (hub + 1 + ring * N, hub + 1 + (ring + 1) * N);
            m.quad(p + i, p + j, q + j, q + i);
        }
    }
}

/// A left shoe that a dog has had for a while.
fn shoe(m: &mut Mesh, at: Vec3, yaw: f32) {
    let first = m.vertices.len();
    let rubber = Surface::paint(palette::CLOUD);
    let cloth = Surface::new(
        palette::PIPE_WATER.mix(palette::WALL_NAVY, 0.3),
        Material::Cloth,
    );
    beam(
        m,
        v(-0.19, 0.03, 0.0),
        v(0.2, 0.03, 0.0),
        (0.15, 0.06),
        0.85,
        rubber,
    );
    m.ball(
        v(0.08, 0.06, 0.0),
        v(0.13, 0.085, 0.07),
        Quat::IDENTITY,
        5,
        cloth,
    );
    let ankle = [
        (v(-0.08, 0.05, 0.0), 0.1),
        (v(-0.1, 0.16, 0.0), 0.075),
        (v(-0.12, 0.24, 0.0), 0.08),
    ];
    pole(m, &ankle, 7, cloth);
    let mouth = v(-0.1225, 0.246, 0.0);
    pole(
        m,
        &[(v(-0.12, 0.235, 0.0), 0.062), (mouth, 0.062)],
        7,
        Surface::paint(palette::INK),
    );
    for x in [-0.01, 0.03] {
        let y = 0.142 - 0.3 * x;
        beam(
            m,
            v(x, y, -0.045),
            v(x, y, 0.045),
            (0.02, 0.02),
            1.0,
            rubber,
        );
    }
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(0.18);
    m.bend_from(first, |p| at + turn * p);
}

fn driftwood(a: Vec3, b: Vec3, h: f32, seed: u32, buoy: Option<f32>) -> Mesh {
    let mut m = Mesh::new();
    let n = |k: i32| noise(seed, k, 7) - 0.5;
    let bleached = palette::ROOT.mix(palette::CLOUD, 0.45);
    let tall = h * (0.98 + 0.4 * n(0));
    let knee = a + v(0.14 * n(1), tall * 0.55, 0.12 * n(2));
    let top = a + v(0.3 * n(3), tall, 0.16 * n(4));
    let path = [(a - UP * 0.05, 0.12), (knee, 0.085), (top, 0.07)];
    pole(
        &mut m,
        &path,
        6,
        wood(bleached.shade(1.0 + 0.2 * n(5)), Grain::Y),
    );
    let hemp = Surface::new(palette::ROOT.shade(0.9), Material::Cloth);
    let sag = |t: f32, y: f32, deep: f32| a.lerp(b, t) + UP * (y - 4.0 * deep * t * (1.0 - t));
    for (y, deep, r) in [(0.92, 0.17, 0.032), (0.5, 0.11, 0.028)] {
        let rope: Vec<(Vec3, f32)> = (0..=6).map(|i| (sag(i as f32 / 6.0, y, deep), r)).collect();
        line(&mut m, &rope, hemp);
        // Wound around the post.
        let at = a.lerp(knee, (y / knee.y).min(1.0));
        pole(
            &mut m,
            &[(at - UP * 0.06, 0.125), (at + UP * 0.05, 0.12)],
            6,
            hemp,
        );
    }
    if let Some(x) = buoy {
        let at = sag((x - a.x) / (b.x - a.x), 0.92, 0.17) - UP * 0.28;
        line(
            &mut m,
            &[(at + UP * 0.3, 0.014), (at + UP * 0.18, 0.014)],
            hemp,
        );
        let first = m.vertices.len();
        let red = Surface::paint(palette::DOOR_RED);
        m.lathe(
            at,
            &[
                (0.03, -0.2),
                (0.13, -0.17),
                (0.18, -0.06),
                (0.181, -0.055),
                (0.181, 0.045),
                (0.18, 0.05),
                (0.12, 0.15),
                (0.05, 0.2),
                (0.0, 0.21),
            ],
            9,
            red,
        );
        m.tint_from(first, |p, c| {
            if (p.y - at.y + 0.005).abs() < 0.0525 {
                palette::CLOUD
            } else {
                c
            }
        });
        m.bend_from(first, |p| at + Quat::from_rotation_z(0.16) * (p - at));
    }
    m
}

fn trellis(a: Vec3, b: Vec3, h: f32, staff: Option<f32>) -> Mesh {
    let mut m = Mesh::new();
    let white = Surface::paint(palette::CLOUD);
    let slat = Surface::paint(palette::ROOF_MOSS.mix(palette::WALL_MINT, 0.35));
    beam(&mut m, a - UP * 0.05, a + UP * h, (0.1, 0.1), 1.0, white);
    beam(
        &mut m,
        a + UP * h,
        a + UP * (h + 0.1),
        (0.13, 0.13),
        0.1,
        white,
    );
    for y in [0.08, h - 0.07] {
        beam(&mut m, a + UP * y, b + UP * y, (0.05, 0.05), 1.0, white);
    }
    let cells = 9;
    for i in 1..cells {
        let at = a.lerp(b, i as f32 / cells as f32);
        strip(&mut m, at + UP * 0.1, at + UP * (h - 0.09), 0.032, slat);
    }
    for i in 1..4 {
        let up = UP * 0.08f32.lerp(h - 0.07, i as f32 / 4.0) + Vec3::Z * 0.012;
        strip(&mut m, a + up, b + up, 0.032, slat);
    }
    // Clipped with a spirit level.
    for t in [0.25, 0.75] {
        let at = a.lerp(b, t);
        let leaf = Surface::new(palette::HEDGE.mix(palette::GRASS, 0.3), Material::Grass);
        let first = m.vertices.len();
        beam(
            &mut m,
            at - UP * 0.05,
            at + UP * 0.46,
            (0.46, 0.4),
            1.0,
            leaf,
        );
        m.tint_from(first, |p, c| c.shade(0.75 + 0.5 * ease(0.0, 0.46, p.y)));
    }
    if let Some(x) = staff {
        let (yellow, black) = (palette::MONEY, palette::INK);
        let foot = v(x, 0.0, 0.07);
        for i in 0..14 {
            let y = |i: i32| UP * (0.11 * i as f32);
            let c = if i % 2 == 0 { yellow } else { black };
            let up = foot + y(i + 1);
            beam(
                &mut m,
                foot + y(i),
                up,
                (0.085, 0.03),
                1.0,
                Surface::paint(c),
            );
        }
        // How high a hedge may be.
        let red = Surface::paint(palette::DOOR_RED);
        beam(
            &mut m,
            foot + v(-0.2, h + 0.03, 0.01),
            foot + v(0.2, h + 0.03, 0.01),
            (0.045, 0.05),
            1.0,
            red,
        );
    }
    m
}

fn iron() -> Surface {
    Surface::paint(palette::CABLE_BLACK.mix(palette::METAL_DARK, 0.2))
}

fn railings(a: Vec3, b: Vec3, h: f32, aerial: bool, cable: bool) -> Mesh {
    let mut m = Mesh::new();
    let iron = iron();
    let kerb = Surface::new(
        palette::PATH_STONE.mix(palette::CONCRETE, 0.6),
        Material::Grit,
    );
    beam(&mut m, a, b, (0.24, 0.1), 1.0, kerb);
    for y in [0.24, h * 0.72, h * 0.86] {
        beam(&mut m, a + UP * y, b + UP * y, (0.04, 0.035), 1.0, iron);
    }
    const BARS: usize = 10;
    for i in 0..BARS {
        let at = a.lerp(b, i as f32 / BARS as f32);
        let (r, top) = if i == 0 {
            (0.045, h * 1.02)
        } else {
            (0.02, h * 0.95)
        };
        line(&mut m, &[(at + UP * 0.12, r), (at + UP * top, r)], iron);
        let tip = [(at + UP * top, r * 1.9), (at + UP * (top + 0.13), 0.002)];
        line(&mut m, &tip, iron);
    }
    let coax = Surface::paint(palette::CLOUD);
    let rail = h * 0.86;
    let mut hang = |x0: f32, x1: f32, loops: i32, deep: f32| {
        let at = |i: i32| {
            let t = i as f32 / (loops * 6) as f32;
            let sag = (t * loops as f32 * PI).sin().abs() * deep;
            let p = v(x0.lerp(x1, t), rail - sag, 0.05 + 0.02 * (t * 40.0).sin());
            (p, 0.013)
        };
        let path: Vec<(Vec3, f32)> = (0..=loops * 6).map(at).collect();
        line(&mut m, &path, coax);
    };
    if cable {
        hang(a.x, b.x, 2, 0.3);
    }
    if aerial {
        hang(a.x, a.x + 0.1, 1, 0.3);
        // The picture was bad indoors.
        let (foot, top) = (a + v(0.0, 0.5, 0.07), a + v(0.03, 1.98, 0.07));
        let tin = Surface::paint(palette::METAL.mix(palette::CLOUD, 0.35));
        line(&mut m, &[(foot, 0.024), (top, 0.022)], tin);
        let tape = Surface::paint(palette::MONEY);
        for y in [0.7, 0.98] {
            beam(
                &mut m,
                a + v(0.0, y, 0.03),
                a + v(0.0, y + 0.08, 0.03),
                (0.13, 0.17),
                1.0,
                tape,
            );
        }
        let boom = |x: f32| top + v(x, -0.06 + 0.1 * x, 0.02);
        line(&mut m, &[(boom(-0.42), 0.017), (boom(0.55), 0.017)], tin);
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let (at, half) = (boom(-0.4 + 0.93 * t), v(-0.02, 0.27 - 0.13 * t, 0.0));
            strip(&mut m, at - half, at + half, 0.022, tin);
        }
    }
    m
}

fn farm(a: Vec3, b: Vec3, h: f32, seed: u32, ball: bool) -> Mesh {
    let mut m = Mesh::new();
    let n = |k: i32| noise(seed, k, 8) - 0.5;
    let bark = palette::WOOD_DARK.mix(palette::SOIL_GRAVEL, 0.5 + 0.3 * n(0));
    let tall = if ball {
        h * 0.96
    } else {
        h * (1.04 + 0.3 * n(1))
    };
    let top = a + v(0.16 * n(2), tall, 0.14 * n(3));
    pole(
        &mut m,
        &[(a - UP * 0.05, 0.095), (top, 0.075)],
        6,
        wood(bark, Grain::Y),
    );
    let zinc = Surface::paint(palette::METAL.mix(palette::CLOUD, 0.25));
    // Close together below, where hens would get through.
    for (k, y) in [(4, 0.12), (5, 0.27), (6, 0.44), (7, 0.66), (8, 0.93)] {
        let sag = 0.05 * (0.5 + n(k));
        let middle = a.lerp(b, 0.5) + UP * (y - sag);
        strip(&mut m, a + UP * y, middle, 0.014, zinc);
        strip(&mut m, middle, b + UP * y, 0.014, zinc);
    }
    for i in 1..9 {
        let at = a.lerp(b, i as f32 / 9.0);
        strip(&mut m, at + UP * 0.1, at + UP * 0.93, 0.01, zinc);
    }
    if ball {
        // Your football. It hit his hen, so it stays here.
        let first = m.vertices.len();
        let r = 0.17;
        m.ball(
            Vec3::ZERO,
            Vec3::splat(r),
            Quat::IDENTITY,
            7,
            Surface::paint(palette::CLOUD),
        );
        let black = Surface::paint(palette::INK);
        for i in 0..12 {
            // The corners of an icosahedron.
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let g = if i % 4 < 2 { 1.618 } else { -1.618 };
            let out = [v(0.0, s, g), v(s, g, 0.0), v(g, 0.0, s)][i / 4].normalize();
            let (x, _, z) = frame(out);
            let hub = m.vertex(out * (r * 1.03), out, black);
            for k in 0..5 {
                let (sn, cs) = (k as f32 * TAU / 5.0).sin_cos();
                let edge = (out + (x * cs + z * sn) * 0.36).normalize();
                m.vertex(edge * (r * 1.015), out, black);
            }
            for k in 0..5 {
                m.tri(hub, hub + 1 + (k + 1) % 5, hub + 1 + k);
            }
        }
        m.bend_from(first, |p| {
            // The air is out: one side has caved in and it hangs over the post.
            let dent = 0.42 * ease(0.1, 1.0, (p / r).dot(v(0.5, 0.75, 0.42)));
            let p = p * (1.0 - dent) * v(1.08, 0.88, 1.08);
            top + v(0.0, 0.03, 0.0) + Quat::from_rotation_z(-0.2) * p
        });
    }
    m
}

fn cables(a: Vec3, b: Vec3, h: f32, sock: bool) -> Mesh {
    let mut m = Mesh::new();
    let steel = Surface::new(palette::METAL.mix(palette::CLOUD, 0.35), Material::Shiny);
    let middle = a.lerp(b, 0.5);
    for (i, at) in [a, middle].into_iter().enumerate() {
        beam(
            &mut m,
            at - UP * 0.05,
            at + UP * (h - 0.05),
            (0.045, 0.1),
            1.0,
            steel,
        );
        if i == 0 {
            let lamp = Surface::new(palette::WINDOW_GLOW, Material::Glow);
            beam(
                &mut m,
                at + UP * (h - 0.05),
                at + UP * (h + 0.02),
                (0.06, 0.1),
                1.0,
                lamp,
            );
        }
    }
    beam(
        &mut m,
        a + UP * (h - 0.06),
        b + UP * (h - 0.06),
        (0.09, 0.03),
        1.0,
        steel,
    );
    let cable = Surface::paint(palette::METAL.mix(palette::CLOUD, 0.8));
    for i in 0..5 {
        let y = UP * (0.16 + 0.19 * i as f32);
        line(&mut m, &[(a + y, 0.012), (b + y, 0.012)], cable);
    }
    if sock {
        let mast = a + UP * 2.15;
        line(
            &mut m,
            &[(a + UP * (h - 0.05), 0.028), (mast, 0.022)],
            steel,
        );
        // The wind comes from his side, a little.
        let at = |t: f32| mast + v(0.05 + 0.62 * t, -0.1 - 0.42 * t * t, 0.12 * t);
        let r = |t: f32| 0.155 - 0.075 * t;
        for i in 0..5 {
            let c = if i % 2 == 0 {
                palette::DOOR_RED
            } else {
                palette::CLOUD
            };
            let (t, u) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
            pole(&mut m, &[(at(t), r(t)), (at(u), r(u))], 8, soft(c));
        }
        let dark = soft(palette::DOOR_RED.shade(0.45));
        pole(&mut m, &[(at(0.02), 0.145), (at(-0.001), 0.15)], 8, dark);
    }
    m
}

fn balusters(a: Vec3, b: Vec3, h: f32, trap: Option<f32>) -> Mesh {
    let mut m = Mesh::new();
    let stone = Surface::new(
        palette::PATH_STONE.mix(palette::CLOUD, 0.45),
        Material::Stone,
    );
    let plain = Surface::new(
        palette::PATH_STONE.mix(palette::CLOUD, 0.55),
        Material::Grit,
    );
    beam(
        &mut m,
        a - UP * 0.05,
        a + UP * (h - 0.02),
        (0.32, 0.32),
        1.0,
        stone,
    );
    beam(
        &mut m,
        a + UP * (h - 0.02),
        a + UP * (h + 0.06),
        (0.42, 0.42),
        1.0,
        plain,
    );
    beam(
        &mut m,
        a + UP * (h + 0.06),
        a + UP * (h + 0.2),
        (0.3, 0.3),
        0.15,
        plain,
    );
    beam(&mut m, a, b, (0.3, 0.12), 1.0, plain);
    beam(
        &mut m,
        a + UP * (h - 0.09),
        b + UP * (h - 0.09),
        (0.26, 0.12),
        1.0,
        plain,
    );
    const COUNT: usize = 5;
    let (p, q) = (a + v(0.16, 0.0, 0.0), b - v(0.16, 0.0, 0.0));
    for i in 0..COUNT {
        let at = p.lerp(q, (i as f32 + 0.5) / COUNT as f32);
        let profile = [
            (0.05, 0.08),
            (0.3, 0.11),
            (0.62, 0.05),
            (0.96, 0.05),
            (h - 0.14, 0.085),
        ];
        for w in profile.windows(2) {
            let [(y0, r0), (y1, r1)] = [w[0], w[1]];
            let sides = |y: f32, r: f32| {
                [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)]
                    .map(|(x, z)| at + v(x * r, y, z * r))
            };
            let (low, top) = (sides(y0, r0), sides(y1, r1));
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.panel([low[i], low[j], top[j], top[i]], plain);
            }
        }
    }
    if let Some(x) = trap {
        mousetrap(&mut m, v(x, 0.0, 0.3));
    }
    m
}

/// A mousetrap for something as big as a dog. It leans on the fence, with its cheese to you.
fn mousetrap(m: &mut Mesh, foot: Vec3) {
    let first = m.vertices.len();
    let board = wood(palette::WOOD_LIGHT.mix(palette::PAPER, 0.25), Grain::Y);
    let steel = Surface::new(palette::METAL, Material::Shiny);
    beam(m, UP * 0.0, UP * 0.98, (0.56, 0.05), 1.0, board);
    let z = 0.055;
    // The bar that snaps, and its spring across the middle.
    let bar = [
        (v(-0.22, 0.5, z), 0.017),
        (v(-0.22, 0.12, z), 0.017),
        (v(0.22, 0.12, z), 0.017),
        (v(0.22, 0.5, z), 0.017),
    ];
    line(m, &bar, steel);
    for i in 0..5 {
        let x = -0.2 + 0.1 * i as f32;
        beam(
            m,
            v(x - 0.035, 0.5, z),
            v(x + 0.035, 0.5, z),
            (0.09, 0.09),
            1.0,
            steel,
        );
    }
    line(
        m,
        &[(v(0.02, 0.55, z), 0.012), (v(0.02, 0.93, z), 0.012)],
        steel,
    );
    // Cheese, a wedge with two holes.
    let cheese = Surface::paint(palette::MONEY);
    let c = [v(-0.14, 0.64, z), v(0.17, 0.62, z), v(0.1, 0.85, z)];
    let front = c.map(|p| p + Vec3::Z * 0.1);
    let ids = front.map(|p| m.vertex(p, Vec3::Z, cheese));
    m.tri(ids[0], ids[1], ids[2]);
    let rind = cheese.color(palette::WALL_HONEY);
    for i in 0..3 {
        let j = (i + 1) % 3;
        m.panel(
            [front[i], c[i], c[j], front[j]],
            if i == 0 { cheese } else { rind },
        );
    }
    for (x, y, r) in [(0.0, 0.68, 0.028), (0.08, 0.76, 0.022)] {
        disc(m, v(x, y, z + 0.104), r, rind);
    }
    let lean = Quat::from_rotation_z(-0.05) * Quat::from_rotation_x(-0.16);
    m.bend_from(first, |p| foot + lean * p);
}
