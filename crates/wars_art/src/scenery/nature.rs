//! Trees, bushes, rocks and animals for a look from afar. Each stands on the origin.

use super::ground::ease;
use super::kit::fine;
use crate::garden::Trees;
use crate::house::kit::noise;
use crate::mesh::{Grain, Material, Mesh, Surface};
use crate::palette::{self as p, Rgb};
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn leaves(c: Rgb) -> Surface {
    Surface::new(c, Material::Leaves)
}

/// Dark and light leaves of one tree.
pub type Greens = [Rgb; 2];

/// Leaves that suit the trees of the garden.
pub fn greens(trees: Trees, seed: u32) -> Greens {
    let tone = 0.88 + 0.24 * noise(seed, 1, 81);
    let warm = noise(seed, 2, 81);
    let pair = match trees {
        Trees::Autumn => [
            p::ROOF_BRICK.mix(p::PIPE_COPPER, warm),
            p::PIPE_COPPER.mix(p::WALL_BUTTER, 0.3 + 0.6 * warm),
        ],
        Trees::Pines => [
            p::HEDGE.mix(p::SKY_TOP, 0.10),
            p::HEDGE.mix(p::GRASS, 0.25 + 0.4 * warm),
        ],
        _ => [
            p::HEDGE.mix(p::GRASS, 0.15 + 0.3 * warm),
            p::GRASS.mix(p::GRASS_TIP, 0.7 * warm),
        ],
    };
    pair.map(|c| c.shade(tone))
}

/// A lumpy ball of leaves that is lighter on top.
pub fn clump(m: &mut Mesh, c: Vec3, r: Vec3, detail: u32, seed: u32, tones: Greens) {
    let first = m.vertices.len();
    m.ball(
        Vec3::ZERO,
        r,
        Quat::from_rotation_y(seed as f32),
        detail,
        leaves(tones[0]),
    );
    let s = seed as f32 * 1.7;
    for one in &mut m.vertices[first..] {
        let q = one.position() / r;
        let lump = 1.0
            + 0.10 * (q.x * 3.7 + s).sin() * (q.z * 3.1 + s).cos()
            + 0.06 * (q.y * 5.0 + s).sin();
        let t = ease(-0.7, 1.0, q.y);
        let tone = tones[0].mix(tones[1], t);
        one.pos = (one.position() * lump + c).to_array();
        one.color[..3].copy_from_slice(&[tone.0, tone.1, tone.2]);
    }
}

/// Square trunk without ends.
fn trunk(m: &mut Mesh, h: f32, r: f32, lean: Vec3, c: Rgb) {
    let bark = Surface::wood(c, Grain::Y);
    let ring = |y: f32, r: f32, by: Vec3| {
        [(r, r), (-r, r), (-r, -r), (r, -r)].map(|(x, z)| v(x, y, z) + by)
    };
    let (low, high) = (ring(-0.3, r, Vec3::ZERO), ring(h, r * 0.6, lean));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.panel([low[j], low[i], high[i], high[j]], bark);
    }
}

/// A round tree, `h` metres tall. `detail` is 5 near the fence and 3 far away.
pub fn round(h: f32, seed: u32, tones: Greens, detail: u32) -> Mesh {
    let mut m = Mesh::new();
    let n = |i: i32| noise(seed, i, 82) - 0.5;
    let lean = v(n(0), 0.0, n(1)) * h * 0.14;
    trunk(&mut m, h * 0.55, h * 0.045, lean, p::WOOD_DARK);
    let top = lean + Vec3::Y * h * 0.64;
    if detail < 4 || noise(seed, 9, 82) < 0.25 {
        let r = v(h * (0.27 + 0.08 * n(2)), h * 0.34, h * 0.28);
        clump(&mut m, top, r, detail + 1, seed, tones);
        return m;
    }
    let r = h * 0.19;
    for (i, (x, y, z, k)) in [
        (-0.9, -0.25, 0.25, 1.05),
        (0.95, -0.1, -0.1, 1.10),
        (0.0, 0.75, 0.0, 1.35),
    ]
    .into_iter()
    .enumerate()
    {
        let at = v(x + n(3 + i as i32) * 0.6, y, z + n(6 + i as i32) * 0.8);
        let size = v(1.15, 1.0, 1.1) * (r * k);
        let add = |m: &mut Mesh| clump(m, top + at * r, size, detail, seed + i as u32, tones);
        if i == 0 {
            fine(&mut m, add)
        } else {
            add(&mut m)
        }
    }
    m
}

/// A slim, tall tree, as they stand along country roads.
pub fn poplar(h: f32, seed: u32, tones: Greens) -> Mesh {
    let mut m = Mesh::new();
    trunk(&mut m, h * 0.2, h * 0.03, Vec3::ZERO, p::WOOD_DARK);
    clump(
        &mut m,
        Vec3::Y * h * 0.55,
        v(h * 0.12, h * 0.45, h * 0.12),
        4,
        seed,
        tones,
    );
    m
}

/// A fir with `skirts` skirts of needles.
pub fn fir(h: f32, seed: u32, tones: Greens, skirts: u32, sides: u32) -> Mesh {
    let mut m = Mesh::new();
    trunk(
        &mut m,
        h * 0.25,
        h * 0.032,
        Vec3::ZERO,
        p::WOOD_DARK.shade(0.8),
    );
    let turn = noise(seed, 1, 83) * TAU;
    for k in 0..skirts {
        let t = k as f32 / skirts as f32;
        let low = h * (0.12 + 0.72 * t);
        let r = h * (0.23 - 0.16 * t) * (0.9 + 0.2 * noise(seed, k as i32, 84));
        let tip = Vec3::Y * (low + h * (0.86 / skirts as f32 + 0.16)).min(h);
        let hem = |i: u32| {
            let a = turn + k as f32 * 0.5 + i as f32 / sides as f32 * TAU;
            // Every other corner hangs lower and farther out.
            let out = if i.is_multiple_of(2) { 1.0 } else { 0.72 };
            v(
                a.cos() * r * out,
                low - (out - 0.86) * h * 0.13,
                a.sin() * r * out,
            )
        };
        for i in 0..sides {
            let (a, b) = (hem(i), hem((i + 1) % sides));
            // Soft across the skirt, so that it looks round.
            let round = |q: Vec3| v(q.x, r * 0.55, q.z);
            let ids = [
                m.vertex(a, round(a), leaves(tones[0])),
                m.vertex(
                    tip,
                    round((a + b) * 0.5),
                    leaves(tones[0].mix(tones[1], 0.55 + 0.45 * t)),
                ),
                m.vertex(b, round(b), leaves(tones[0])),
            ];
            m.tri(ids[0], ids[1], ids[2]);
        }
    }
    m
}

/// A palm that leans a little.
pub fn palm(h: f32, seed: u32, tones: Greens) -> Mesh {
    const LEAVES: i32 = 8;
    let mut m = Mesh::new();
    let n = |i: i32| noise(seed, i, 86) - 0.5;
    let lean = v(n(0), 0.0, n(1)) * h * 0.3;
    let bark = Surface::wood(p::WOOD_LIGHT.mix(p::WOOD_DARK, 0.35), Grain::Y);
    let ring = |t: f32| {
        let r = h * (0.034 - 0.014 * t);
        let at = lean * t * t + Vec3::Y * (h * t - 0.3 * (1.0 - t));
        [(r, r), (-r, r), (-r, -r), (r, -r)].map(|(x, z)| at + v(x, 0.0, z))
    };
    for k in 0..3 {
        let (low, high) = (ring(k as f32 / 3.0), ring((k + 1) as f32 / 3.0));
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.panel([low[j], low[i], high[i], high[j]], bark);
        }
    }
    let top = lean + Vec3::Y * h;
    for i in 0..LEAVES {
        let a = (i as f32 + n(i + 4) * 0.7) / LEAVES as f32 * TAU;
        let (way, side) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()));
        let long = h * (0.36 + 0.1 * n(i + 20));
        let (rise, wide) = (h * (0.08 + 0.08 * n(i + 40)), h * 0.055);
        let middle = top + way * long * 0.5 + Vec3::Y * rise;
        let tip = top + way * long - Vec3::Y * h * 0.14;
        // A leaf is folded along its middle, and one sees it from below too.
        for s in [1.0f32, -1.0] {
            let edge = middle + side * (s * wide) - Vec3::Y * wide * 0.6;
            for q in [[top, middle, edge], [middle, tip, edge]] {
                let up = (q[1] - q[0]).cross(q[2] - q[0]);
                let up = up * up.y.signum();
                for (k, c) in [(1.0f32, tones[1]), (-1.0, tones[0])] {
                    let ids = q.map(|q| m.vertex(q + Vec3::Y * 0.01 * k, up * k, leaves(c)));
                    let turned = (q[1] - q[0]).cross(q[2] - q[0]).dot(up * k) < 0.0;
                    let [a, b, c] = ids;
                    if turned {
                        m.tri(a, c, b)
                    } else {
                        m.tri(a, b, c)
                    }
                }
            }
        }
    }
    m
}

/// Reeds at the edge of a lake, about `wide` metres across.
pub fn reeds(wide: f32, seed: u32) -> Mesh {
    let mut m = Mesh::new();
    let look = leaves(p::HEDGE.mix(p::HAY, 0.4));
    for i in 0..9 {
        let n = |k: i32| noise(seed, i * 4 + k, 87);
        let at = v(n(0) - 0.5, -0.3 / wide, n(1) - 0.5) * wide;
        let tip = at + v(n(2) - 0.5, 1.5 + 0.9 * n(3), n(1) - 0.5);
        let a = n(2) * TAU;
        let side = v(a.cos(), 0.0, a.sin()) * 0.11;
        for s in [1.0f32, -1.0] {
            let q = [at - side * s, at + side * s, tip];
            let out = (q[1] - q[0]).cross(q[2] - q[0]);
            let ids = q.map(|q| m.vertex(q, out, look));
            m.tri(ids[0], ids[1], ids[2]);
        }
        if i % 3 == 0 {
            fine(&mut m, |m| {
                let brown = Surface::paint(p::WOOD_DARK);
                m.ball(tip, v(0.07, 0.24, 0.07), Quat::IDENTITY, 3, brown);
            });
        }
    }
    m
}

/// A round bed of flowers, `r` metres.
pub fn flowers(r: f32, seed: u32, tones: Greens) -> Mesh {
    let mut m = Mesh::new();
    m.lathe(
        Vec3::ZERO,
        &[(r, 0.0), (r, 0.22), (r * 0.9, 0.3), (0.0, 0.42)],
        12,
        leaves(tones[0]),
    );
    let colors = [
        p::BLOSSOM,
        p::MONEY,
        p::DOOR_RED,
        p::EYE_WHITE,
        p::WALL_LILAC,
    ];
    let first = (noise(seed, 1, 88) * 5.0) as usize;
    for i in 0..26 {
        // Each ring has a colour of its own.
        let (ring, a) = match i {
            0..14 => (0, i as f32 / 14.0),
            14..23 => (1, (i - 14) as f32 / 9.0),
            _ => (2, (i - 23) as f32 / 3.0),
        };
        let at = r * [0.8, 0.5, 0.2][ring];
        let (s, c) = (a * TAU).sin_cos();
        let q = v(c * at, 0.4, s * at);
        let look = Surface::new(colors[(first + ring) % 5], Material::Soft);
        let size = v(1.0, 0.7, 1.0) * r * 0.13;
        let add = |m: &mut Mesh| m.ball(q, size, Quat::IDENTITY, 3, look);
        if i % 2 == 0 {
            add(&mut m)
        } else {
            fine(&mut m, add)
        }
    }
    m
}

/// A bush or a clipped hedge, `size` as half-widths.
pub fn bush(size: Vec3, seed: u32, tones: Greens) -> Mesh {
    let mut m = Mesh::new();
    clump(&mut m, Vec3::Y * size.y * 0.8, size, 3, seed, tones);
    m
}

/// A straight hedge along X, `long` metres.
pub fn hedge(long: f32, h: f32, wide: f32, tones: Greens) -> Mesh {
    let mut m = Mesh::new();
    let (x, z) = (long * 0.5, wide * 0.5);
    let (dark, light) = (leaves(tones[0]), leaves(tones[0].mix(tones[1], 0.7)));
    let k = h * 0.82;
    let e = z * 0.7;
    m.panel([v(-x, 0.0, z), v(x, 0.0, z), v(x, k, z), v(-x, k, z)], dark);
    m.panel(
        [v(x, 0.0, -z), v(-x, 0.0, -z), v(-x, k, -z), v(x, k, -z)],
        dark,
    );
    m.panel(
        [v(-x, k, z), v(x, k, z), v(x - 0.1, h, e), v(0.1 - x, h, e)],
        light,
    );
    m.panel(
        [
            v(x, k, -z),
            v(-x, k, -z),
            v(0.1 - x, h, -e),
            v(x - 0.1, h, -e),
        ],
        light,
    );
    m.panel(
        [
            v(0.1 - x, h, e),
            v(x - 0.1, h, e),
            v(x - 0.1, h, -e),
            v(0.1 - x, h, -e),
        ],
        light,
    );
    for s in [1.0f32, -1.0] {
        let q = [
            v(s * x, 0.0, s * z),
            v(s * x, 0.0, -s * z),
            v(s * x, h, -s * e),
            v(s * x, h, s * e),
        ];
        m.panel(q, dark);
    }
    m
}

/// A boulder of flat faces, about `r` metres.
pub fn rock(r: f32, seed: u32, c: Rgb) -> Mesh {
    let mut round = Mesh::new();
    let look = Surface::new(c, Material::Stone);
    round.ball(
        Vec3::Y * r * 0.35,
        v(1.2, 0.8, 1.0) * r,
        Quat::from_rotation_y(seed as f32),
        3,
        look,
    );
    let mut m = Mesh::new();
    for t in round.indices.chunks_exact(3) {
        let q = [0, 1, 2].map(|i| {
            let at = round.vertices[t[i] as usize].position();
            let cell = |a: f32| (a / r * 5.0).round() as i32;
            let k = 0.8 + 0.45 * noise(seed, cell(at.x) + 40 * cell(at.y), cell(at.z));
            at * k
        });
        let n = (q[1] - q[0]).cross(q[2] - q[0]);
        let tone = look.color(c.shade(0.9 + 0.2 * noise(seed, t[0] as i32, 7)));
        let ids = q.map(|a| m.vertex(a, n, tone));
        m.tri(ids[0], ids[1], ids[2]);
    }
    m
}

/// A mountain of flat faces with snow on top, `h` metres high and `r` metres wide at its foot.
pub fn peak(h: f32, r: f32, seed: u32, stone: Rgb, foot: Rgb) -> Mesh {
    const SIDES: i32 = 11;
    const LEVELS: [(f32, f32); 5] = [
        (0.0, 1.0),
        (0.28, 0.72),
        (0.55, 0.42),
        (0.78, 0.2),
        (1.0, 0.0),
    ];
    let mut m = Mesh::new();
    let at = |level: usize, i: i32| {
        let (y, out) = LEVELS[level];
        let n = noise(seed, i.rem_euclid(SIDES), level as i32) - 0.5;
        let a = (i as f32 + 0.5 * (level % 2) as f32 + n * 0.5) / SIDES as f32 * TAU;
        // Ridges run down from the top.
        let ridge = if i.rem_euclid(3) == 0 { 1.16 } else { 0.94 };
        let out = out * r * ridge * (1.0 + 0.3 * n);
        let y = if level == 4 {
            y
        } else {
            y + 0.13 * n * f32::from(u8::from(level > 0))
        };
        v(a.cos() * out, y * h, a.sin() * out)
    };
    let mut face = |q: [Vec3; 3]| {
        let n = (q[1] - q[0]).cross(q[2] - q[0]);
        let middle = (q[0].y + q[1].y + q[2].y) / (3.0 * h);
        let own = noise(seed, (q[0].x * 7.0) as i32, (q[1].z * 7.0) as i32);
        let steep = n.normalize_or(Vec3::Y).y;
        let c = if middle + 0.12 * own + 0.10 * steep > 0.68 {
            p::CLOUD.mix(p::WATER_LIGHT, 0.25)
        } else if middle < 0.2 {
            foot
        } else {
            stone.mix(foot, 0.3 * own)
        };
        let look = Surface::new(c.shade(0.93 + 0.12 * own), Material::Grit);
        let ids = q.map(|a| m.vertex(a, n, look));
        m.tri(ids[0], ids[1], ids[2]);
    };
    for level in 0..LEVELS.len() - 1 {
        for i in 0..SIDES {
            let [a, b, c, d] = [
                at(level, i),
                at(level, i + 1),
                at(level + 1, i),
                at(level + 1, i + 1),
            ];
            face([a, c, b]);
            if level + 2 < LEVELS.len() {
                face([b, c, d]);
            }
        }
    }
    m
}

/// A cow that grazes, or a sheep. Both look along +Z.
pub fn grazer(sheep: bool, seed: u32) -> Mesh {
    let mut m = Mesh::new();
    let dark = Surface::new(p::EYE_DARK, Material::Fur);
    let coat = if sheep {
        Surface::new(p::CLOUD, Material::Soft)
    } else {
        Surface::new(
            [p::EYE_WHITE, p::WOOD_DARK, p::WOOD_LIGHT][seed as usize % 3],
            Material::Fur,
        )
    };
    let k = if sheep { 0.62 } else { 1.0 };
    let body = if sheep {
        v(0.5, 0.48, 0.72)
    } else {
        v(0.42, 0.46, 0.92)
    };
    m.ball(v(0.0, 1.0, 0.0), body, Quat::IDENTITY, 3, coat);
    let head = if sheep { dark } else { coat };
    m.ball(
        v(0.0, 0.62, 1.12),
        v(0.2, 0.22, 0.34),
        Quat::from_rotation_x(0.8),
        3,
        head,
    );
    if !sheep && seed.is_multiple_of(3) {
        for (x, y, z, r) in [
            (0.34, 1.15, 0.3, 0.26),
            (-0.36, 1.05, -0.35, 0.3),
            (0.3, 0.95, -0.6, 0.2),
        ] {
            fine(&mut m, |m| {
                m.ball(v(x, y, z), v(0.14, r, r), Quat::IDENTITY, 3, dark);
            });
        }
    }
    for (x, z) in [(0.25, 0.55), (-0.25, 0.55), (0.25, -0.55), (-0.25, -0.55)] {
        let leg = |w: f32| [(w, w), (-w, w), (-w, -w), (w, -w)].map(|(a, b)| v(x + a, 0.0, z + b));
        let q = leg(0.08);
        let side = |m: &mut Mesh, i: usize| {
            let j = (i + 1) % 4;
            m.panel(
                [q[j], q[i], q[i] + Vec3::Y * 0.75, q[j] + Vec3::Y * 0.75],
                if sheep { dark } else { coat },
            );
        };
        for i in 0..4 {
            if i % 2 == 0 {
                side(&mut m, i);
            } else {
                fine(&mut m, |m| side(m, i));
            }
        }
    }
    m.transform_from(0, glam::Affine3A::from_scale(Vec3::splat(k)));
    m
}

/// The colour of a crow, `CABLE_BLACK` in a haze.
pub const CROW: Rgb = Rgb::hex(0x3E3E4E);

/// A bird seen from below: a body and two wings that point up. [`super::Motion::Fly`] flaps them.
pub fn bird(size: f32, c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let look = Surface::paint(c);
    let (nose, tail) = (v(0.0, 0.0, 0.5) * size, v(0.0, 0.0, -0.45) * size);
    for s in [1.0f32, -1.0] {
        let elbow = v(s * 0.6, 0.28, 0.1) * size;
        let tip = v(s * 1.25, 0.18, -0.25) * size;
        for q in [[nose, elbow, tail], [elbow, tip, tail]] {
            // From both sides.
            for q in [q, [q[0], q[2], q[1]]] {
                let out = (q[1] - q[0]).cross(q[2] - q[0]);
                let ids = q.map(|a| m.vertex(a, out, look));
                m.tri(ids[0], ids[1], ids[2]);
            }
        }
    }
    m
}
