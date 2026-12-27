//! Things that stand at the water or swim on it. Fronts look along +Z, like in [`super::kit`].

use super::kit::{crate_, cream, fine, plate, tapered, v, window};
use crate::mesh::{Grain, Material, Mesh, Surface};
use crate::palette::{self as p, Rgb};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// A flat face with three or four corners that looks away from `inside`.
pub fn face(m: &mut Mesh, corners: &[Vec3], inside: Vec3, s: Surface) {
    let out = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
    let turned = out.dot(corners[0] - inside) < 0.0;
    let ids: Vec<u32> = corners
        .iter()
        .map(|&q| m.vertex(q, if turned { -out } else { out }, s))
        .collect();
    for i in 1..ids.len() - 1 {
        if turned {
            m.tri(ids[0], ids[i + 1], ids[i]);
        } else {
            m.tri(ids[0], ids[i], ids[i + 1]);
        }
    }
}

/// The same, seen from both sides.
fn cloth(m: &mut Mesh, corners: &[Vec3], s: Surface) {
    let out = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .normalize_or(Vec3::Y);
    for side in [1.0, -1.0] {
        let lifted: Vec<Vec3> = corners.iter().map(|&q| q + out * (0.02 * side)).collect();
        face(m, &lifted, corners[0], s);
    }
}

/// A gable roof along Z, from the eaves at `(half, low)` to the ridge at `high`.
fn gable(
    m: &mut Mesh,
    (half, low): (f32, f32),
    high: f32,
    z: [f32; 2],
    roof: Surface,
    wall: Surface,
) {
    let inside = v(0.0, low, (z[0] + z[1]) * 0.5);
    for s in [-1.0f32, 1.0] {
        let over = 0.3;
        let drop = (high - low) * over / half;
        let (x, y) = (s * (half + over), low - drop);
        let q = [
            v(x, y, z[0] - over),
            v(x, y, z[1] + over),
            v(0.0, high, z[1] + over),
            v(0.0, high, z[0] - over),
        ];
        face(m, &q, inside, roof);
        let end = if s > 0.0 { z[1] } else { z[0] };
        let q = [
            v(-half, low, end),
            v(half, low, end),
            v(0.0, high - 0.1, end),
        ];
        face(m, &q, inside, wall);
    }
}

/// A parasol with a towel and a deck chair.
pub fn parasol(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    crate_(&mut m, v(0.0, 1.1, 0.0), v(0.09, 2.2, 0.09), cream());
    let (inside, top) = (v(0.0, 1.6, 0.0), v(0.0, 2.75, 0.0));
    let rim = |i: usize| {
        let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
        v(c * 1.55, 2.15, s * 1.55)
    };
    for i in 0..8 {
        let look = Surface::new([c, p::TRIM_CREAM][i % 2], Material::Cloth);
        face(&mut m, &[rim(i), rim(i + 1), top], inside, look);
        fine(&mut m, |m| {
            let below = look.color(look.color.shade(0.75));
            face(m, &[rim(i), rim(i + 1), v(0.0, 2.4, 0.0)], top, below);
        });
    }
    let q = [(0.6, -1.0), (1.6, -1.0), (1.6, 1.1), (0.6, 1.1)];
    let towel = q.map(|(x, z)| v(x, 0.05, z));
    face(
        &mut m,
        &towel,
        Vec3::NEG_Y,
        Surface::new(c, Material::Cloth),
    );
    let wood = Surface::wood(p::WOOD_LIGHT, Grain::X);
    let seat = Surface::new(p::TRIM_CREAM, Material::Cloth);
    crate_(&mut m, v(-1.1, 0.3, 0.2), v(0.7, 0.12, 1.3), wood);
    let back = [
        v(-1.45, 0.35, -0.4),
        v(-0.75, 0.35, -0.4),
        v(-0.75, 1.0, -0.95),
        v(-1.45, 1.0, -0.95),
    ];
    cloth(&mut m, &back, seat);
    m
}

/// A small striped hut to change in.
pub fn beach_hut(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let wall = Surface::new(p::TRIM_CREAM, Material::Boards);
    let paint = Surface::new(c, Material::Boards);
    crate_(&mut m, v(0.0, 1.25, 0.0), v(2.1, 2.1, 2.2), wall);
    crate_(
        &mut m,
        v(0.0, 0.12, 0.3),
        v(2.4, 0.24, 3.0),
        Surface::wood(p::WOOD_LIGHT, Grain::X),
    );
    for x in [-0.9, 0.9] {
        plate(&mut m, v(x, 1.25, 1.12), 0.3, 2.1, paint);
    }
    for s in [1.0f32, -1.0] {
        for z in [-0.75, 0.0, 0.75] {
            let q = [(-0.18, 0.2), (0.18, 0.2), (0.18, 2.3), (-0.18, 2.3)];
            let q = q.map(|(a, y)| v(s * 1.07, y, z + a));
            face(&mut m, &q, v(0.0, 1.0, z), paint);
        }
    }
    plate(&mut m, v(0.0, 1.15, 1.12), 0.95, 1.8, paint);
    let tiles = Surface::new(c.shade(0.8), Material::Tiles);
    gable(&mut m, (1.05, 2.3), 3.3, [-1.1, 1.1], tiles, wall);
    m
}

/// A tower with a lamp for ships, and rocks around its foot.
pub fn lighthouse() -> Mesh {
    let mut m = Mesh::new();
    let line = |y: f32| 2.3 - 0.075 * y;
    for i in 0..5 {
        let (a, b) = (i as f32 * 2.8, (i + 1) as f32 * 2.8);
        let c = [p::WALL_WHITE, p::DOOR_RED][i % 2];
        let look = Surface::new(c, Material::Plaster);
        m.lathe(Vec3::ZERO, &[(line(a), a), (line(b), b)], 12, look);
    }
    let iron = Surface::paint(p::METAL_DARK);
    m.lathe(
        v(0.0, 14.0, 0.0),
        &[(1.2, -0.1), (2.0, 0.1), (2.0, 0.3), (0.0, 0.3)],
        12,
        iron,
    );
    fine(&mut m, |m| {
        m.lathe(v(0.0, 14.3, 0.0), &[(1.9, 0.75), (1.9, 0.9)], 12, iron);
        for i in 0..8 {
            let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
            crate_(m, v(c * 1.9, 14.8, s * 1.9), v(0.08, 0.9, 0.08), iron);
        }
    });
    let lamp = Surface::new(p::WINDOW_GLOW, Material::Glow);
    m.lathe(v(0.0, 14.3, 0.0), &[(0.95, 0.0), (0.95, 1.7)], 8, lamp);
    m.lathe(
        v(0.0, 16.0, 0.0),
        &[(1.35, 0.0), (0.7, 0.9), (0.0, 1.5)],
        10,
        Surface::paint(p::DOOR_RED),
    );
    for (y, z) in [(4.2, 2.0), (9.6, 1.6)] {
        window(&mut m, v(0.0, y, z), (0.6, 0.9), None, true);
    }
    m
}

/// A bridge of planks into the water with a pavilion at its end. It begins at the origin.
pub fn pier(long: f32) -> Mesh {
    let mut m = Mesh::new();
    let deck = Surface::wood(p::WOOD_LIGHT, Grain::X);
    let post = Surface::wood(p::WOOD_DARK, Grain::Y);
    crate_(&mut m, v(0.0, 1.0, long * 0.5), v(3.4, 0.24, long), deck);
    let end = long + 4.0;
    crate_(&mut m, v(0.0, 1.0, end), v(9.0, 0.26, 9.0), deck);
    let count = (long / 4.0) as i32;
    for i in 0..=count {
        let z = i as f32 / count as f32 * long;
        for x in [-1.6, 1.6] {
            crate_(&mut m, v(x, 0.7, z), v(0.24, 2.7, 0.24), post);
        }
    }
    for s in [-1.0f32, 1.0] {
        crate_(
            &mut m,
            v(s * 1.6, 1.95, long * 0.5),
            v(0.1, 0.12, long),
            cream(),
        );
        for z in [-1.0, 1.0] {
            let (x, z) = (s * 3.0, end + z * 3.0);
            crate_(&mut m, v(s * 4.2, 0.3, end), v(0.3, 1.8, 0.3), post);
            crate_(&mut m, v(x, 2.6, z), v(0.22, 3.0, 0.22), cream());
        }
    }
    let roof = Surface::new(p::ROOF_SEA, Material::Tiles);
    tapered(&mut m, v(0.0, 4.2, end), v(7.6, 0.24, 7.6), 1.0, cream());
    tapered(&mut m, v(0.0, 5.3, end), v(7.6, 2.0, 7.6), 0.3, roof);
    tapered(&mut m, v(0.0, 6.9, end), v(2.0, 1.2, 2.0), 0.05, roof);
    m
}

/// Half a boat's width at its deck, how far it reaches ahead and back, and its height there.
struct Hull {
    wide: f32,
    ahead: f32,
    back: f32,
    high: f32,
}

impl Hull {
    fn add(&self, m: &mut Mesh, paint: Surface, inner: Surface) {
        let (w, h) = (self.wide, self.high);
        let bow = v(0.0, h * 1.35, self.ahead);
        let keel = [
            v(0.0, -0.3, self.ahead * 0.72),
            v(0.0, -0.3, -self.back * 0.8),
        ];
        let inside = v(0.0, h * 0.6, 0.0);
        let at = |s: f32| {
            [
                v(s * w, h, self.ahead * 0.25),
                v(s * w * 0.8, h * 1.08, -self.back),
            ]
        };
        for s in [1.0f32, -1.0] {
            let [middle, stern] = at(s);
            face(m, &[bow, middle, keel[0]], inside, paint);
            face(m, &[middle, keel[1], keel[0]], inside, paint);
            face(m, &[middle, stern, keel[1]], inside, paint);
        }
        let ([a, b], [d, c]) = (at(1.0), at(-1.0));
        face(m, &[b, c, keel[1]], inside, paint);
        let low = |q: Vec3| q * v(0.86, 0.75, 0.93);
        face(
            m,
            &[low(bow), low(a), low(b), low(c), low(d)],
            Vec3::NEG_Y * 9.0,
            inner,
        );
    }
}

/// A sailing boat that heads along +Z.
pub fn sail_boat(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let hull = Hull {
        wide: 1.05,
        ahead: 3.0,
        back: 2.5,
        high: 0.75,
    };
    let deck = Surface::wood(p::WOOD_LIGHT, Grain::Z);
    hull.add(&mut m, Surface::paint(p::WALL_WHITE), deck);
    crate_(&mut m, v(0.0, 3.9, 0.5), v(0.12, 7.0, 0.12), deck);
    let sail = Surface::new(p::TRIM_CREAM, Material::Cloth);
    // The wind blows it out to one side.
    cloth(
        &mut m,
        &[v(0.0, 1.5, 0.4), v(0.0, 7.2, 0.4), v(0.7, 1.5, -2.6)],
        sail,
    );
    cloth(
        &mut m,
        &[v(0.0, 1.2, 2.9), v(0.0, 6.4, 0.6), v(0.6, 1.3, 0.7)],
        Surface::new(c, Material::Cloth),
    );
    m
}

/// A rowing boat with its oars laid in.
pub fn row_boat(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let hull = Hull {
        wide: 0.72,
        ahead: 1.8,
        back: 1.5,
        high: 0.5,
    };
    let wood = Surface::wood(p::WOOD_LIGHT, Grain::X);
    hull.add(&mut m, Surface::paint(c), wood.color(p::WOOD_DARK));
    for z in [-0.8, 0.3] {
        crate_(&mut m, v(0.0, 0.5, z), v(1.2, 0.07, 0.3), wood);
    }
    fine(&mut m, |m| {
        for s in [-1.0, 1.0] {
            crate_(m, v(s * 0.45, 0.6, -0.2), v(0.07, 0.07, 2.6), wood);
        }
    });
    m
}

/// Where a big wheel turns, over the foot of [`wheel_stand`].
pub const AXLE: Vec3 = v(0.0, 10.4, 0.0);
const WHEEL: f32 = 8.4;

/// The legs of a big wheel and the platform below it.
pub fn wheel_stand() -> Mesh {
    let mut m = Mesh::new();
    let paint = Surface::paint(p::WALL_WHITE);
    for z in [-1.5f32, 1.5] {
        for x in [-4.6f32, 4.6] {
            m.beam(
                v(x, 0.0, z * 1.3),
                AXLE + Vec3::Z * z,
                (0.4, 0.4),
                0.8,
                0.03,
                paint,
            );
        }
    }
    crate_(
        &mut m,
        v(0.0, 0.3, 0.0),
        v(11.0, 0.6, 5.4),
        Surface::wood(p::WOOD_LIGHT, Grain::X),
    );
    crate_(
        &mut m,
        v(-4.4, 1.7, 3.4),
        v(2.0, 2.4, 1.6),
        Surface::new(p::DOOR_RED, Material::Boards),
    );
    tapered(&mut m, v(-4.4, 3.2, 3.4), v(2.6, 0.7, 2.2), 0.3, cream());
    m
}

/// The big wheel itself, around the origin. Cabins are round, so that they need not turn.
pub fn wheel(dark: f32) -> Mesh {
    let mut m = Mesh::new();
    let paint = Surface::paint(p::WALL_WHITE);
    let lit = if dark > 0.4 {
        Material::Glow
    } else {
        Material::Shiny
    };
    let at = |i: f32, r: f32, z: f32| {
        let (s, c) = (i / 16.0 * TAU).sin_cos();
        v(c * r, s * r, z)
    };
    for i in 0..16 {
        let (a, b) = (i as f32, (i + 1) as f32);
        for z in [-0.9f32, 0.9] {
            // A flat ring that shows on both sides, and its rim.
            let q = [
                at(a, WHEEL, z),
                at(b, WHEEL, z),
                at(b, WHEEL - 0.4, z),
                at(a, WHEEL - 0.4, z),
            ];
            cloth(&mut m, &q, paint);
            let q = [
                at(a, WHEEL, z - 0.12),
                at(b, WHEEL, z - 0.12),
                at(b, WHEEL, z + 0.12),
                at(a, WHEEL, z + 0.12),
            ];
            face(&mut m, &q, Vec3::ZERO, paint);
        }
        if i % 2 == 0 {
            for z in [-0.9f32, 0.9] {
                let side = at(a + 4.0, 0.13, 0.0);
                let q = [
                    side,
                    at(a, WHEEL, 0.0) + side,
                    at(a, WHEEL, 0.0) - side,
                    -side,
                ];
                cloth(&mut m, &q.map(|q| q + Vec3::Z * z), paint);
            }
            let c = [p::DOOR_RED, p::WALL_BUTTER, p::WALL_TEAL, p::WALL_SKY][i / 2 % 4];
            m.ball(
                at(a, WHEEL, 0.0),
                v(0.95, 0.95, 0.8),
                Quat::IDENTITY,
                3,
                Surface::paint(c),
            );
        } else {
            let light = Surface::new(p::WINDOW_GLOW, lit);
            m.ball(
                at(a, WHEEL, 0.95),
                Vec3::splat(0.2),
                Quat::IDENTITY,
                3,
                light,
            );
        }
    }
    let mut hub = Mesh::new();
    hub.lathe(
        Vec3::ZERO,
        &[(0.0, -1.3), (0.7, -1.3), (0.7, 1.3), (0.0, 1.3)],
        8,
        Surface::paint(p::DOOR_RED),
    );
    m.append_at(&hub, Affine3A::from_rotation_x(FRAC_PI_2));
    m
}

/// A green island far out, about `r` metres wide.
pub fn island(r: f32, seed: u32, c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let look = Surface::new(c, Material::Grit);
    for (i, (x, k, h)) in [(-0.45, 0.6, 0.20), (0.2, 0.75, 0.34), (0.75, 0.4, 0.14)]
        .into_iter()
        .enumerate()
    {
        let k = k * (0.8 + 0.4 * crate::house::kit::noise(seed, i as i32, 95));
        let tone = look.color(c.shade(0.94 + 0.06 * i as f32));
        let mut hill = Mesh::new();
        let line = [
            (1.0, -0.1),
            (0.93, 0.35),
            (0.7, 0.72),
            (0.36, 0.94),
            (0.0, 1.0),
        ];
        hill.lathe(
            Vec3::ZERO,
            &line.map(|(a, y)| (a * k * r, y * h * r)),
            10,
            tone,
        );
        let flat = Affine3A::from_scale_rotation_translation(
            v(1.0, 1.0, 0.5),
            Quat::IDENTITY,
            v(x * r, 0.0, 0.0),
        );
        m.append_at(&hill, flat);
    }
    m
}

/// A wooden landing stage that begins at the origin, `long` metres.
pub fn jetty(long: f32) -> Mesh {
    let mut m = Mesh::new();
    let deck = Surface::wood(p::WOOD_LIGHT, Grain::X);
    let post = Surface::wood(p::WOOD_DARK, Grain::Y);
    crate_(&mut m, v(0.0, 0.32, long * 0.5), v(2.0, 0.16, long), deck);
    for i in 0..=(long / 3.0) as i32 {
        for x in [-0.95, 0.95] {
            crate_(&mut m, v(x, 0.2, i as f32 * 3.0), v(0.2, 1.7, 0.2), post);
        }
    }
    m
}

/// A house for boats with a wide gate.
pub fn boat_house(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let wall = Surface::new(c, Material::Boards);
    crate_(&mut m, v(0.0, 1.6, 0.0), v(6.4, 3.2, 8.0), wall);
    let tiles = Surface::new(p::ROOF_SLATE, Material::Tiles);
    gable(&mut m, (3.2, 3.2), 5.7, [-4.0, 4.0], tiles, wall);
    plate(&mut m, v(0.0, 1.5, 4.04), 4.2, 3.0, cream());
    plate(
        &mut m,
        v(0.0, 1.4, 4.08),
        3.8,
        2.8,
        Surface::new(p::WOOD_DARK, Material::Boards),
    );
    window(&mut m, v(0.0, 4.2, 4.0), (0.9, 0.9), None, true);
    for s in [1.0f32, -1.0] {
        let mut side = Mesh::new();
        for x in [-2.2, 0.2, 2.6] {
            window(&mut side, v(x, 1.9, 3.2), (1.0, 1.1), None, false);
        }
        m.append_at(&side, Affine3A::from_rotation_y(s * FRAC_PI_2));
    }
    m
}

/// A round roof on posts, where bands play.
pub fn bandstand() -> Mesh {
    let mut m = Mesh::new();
    let stone = Surface::new(p::PATH_STONE, Material::Stone);
    m.lathe(Vec3::ZERO, &[(3.9, 0.0), (3.9, 0.8), (0.0, 0.8)], 8, stone);
    for i in 0..8 {
        let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
        let at = v(c * 3.5, 0.0, s * 3.5);
        crate_(&mut m, at + Vec3::Y * 2.3, v(0.2, 3.0, 0.2), cream());
        let (s, c) = ((i + 1) as f32 / 8.0 * TAU).sin_cos();
        let next = v(c * 3.5, 0.0, s * 3.5);
        // It is open towards the plot.
        if i != 1 && i != 2 {
            let q = [at, next, next, at].map(|q| q + Vec3::Y * 1.55);
            let q = [q[0], q[1], q[2] + Vec3::Y * 0.16, q[3] + Vec3::Y * 0.16];
            cloth(&mut m, &q, cream());
        }
    }
    m.lathe(
        v(0.0, 3.8, 0.0),
        &[(3.9, -0.1), (4.2, 0.0), (4.2, 0.2)],
        8,
        cream(),
    );
    m.lathe(
        v(0.0, 4.0, 0.0),
        &[(4.2, 0.0), (2.4, 1.1), (0.9, 1.7), (0.0, 2.9)],
        8,
        Surface::new(p::ROOF_SEA, Material::Tiles),
    );
    m
}

/// A park bench.
pub fn bench() -> Mesh {
    let mut m = Mesh::new();
    let wood = Surface::wood(p::WOOD_LIGHT, Grain::X);
    crate_(&mut m, v(0.0, 0.48, 0.0), v(1.8, 0.09, 0.5), wood);
    crate_(&mut m, v(0.0, 0.85, -0.27), v(1.8, 0.4, 0.07), wood);
    for x in [-0.75, 0.75] {
        crate_(
            &mut m,
            v(x, 0.25, 0.0),
            v(0.09, 0.5, 0.5),
            Surface::paint(p::METAL_DARK),
        );
    }
    m
}

/// A swan that swims along +Z.
pub fn swan() -> Mesh {
    let mut m = Mesh::new();
    let white = Surface::new(p::EYE_WHITE, Material::Soft);
    m.ball(
        v(0.0, 0.22, 0.0),
        v(0.36, 0.32, 0.66),
        Quat::IDENTITY,
        4,
        white,
    );
    face(
        &mut m,
        &[v(-0.2, 0.3, -0.5), v(0.2, 0.3, -0.5), v(0.0, 0.62, -0.95)],
        v(0.0, 0.0, 0.0),
        white,
    );
    m.tube(
        &[
            (v(0.0, 0.3, 0.5), 0.13),
            (v(0.0, 0.8, 0.62), 0.08),
            (v(0.0, 1.12, 0.55), 0.08),
            (v(0.0, 1.16, 0.74), 0.1),
        ],
        5,
        white,
    );
    tapered(
        &mut m,
        v(0.0, 1.12, 0.92),
        v(0.09, 0.09, 0.24),
        0.8,
        Surface::paint(p::HAZARD),
    );
    m
}
