//! Help for whoever is far behind: a parcel with a bow, the same one open, and the old bed sheet on
//! which it comes down. And the tea towel of whoever gives up.

use super::guard::{board, edge, flat, tape};
use super::{cloth, shiny, v, wood};
use crate::characters::shape::Sculpt;
use crate::mesh::{Corners, Grain, Material, Mesh, Surface};
use crate::palette::{self, Rgb};
use glam::{Quat, Vec2, Vec3, vec2};
use std::f32::consts::{PI, TAU};

/// Where the bow is on the closed parcel, above its origin.
pub const BOW: f32 = 0.88;
/// From the top of the box, where the parachute begins, to the middle of its cloth.
pub const CANOPY: f32 = 2.35;

const RIBBON: Rgb = palette::DOOR_RED;
/// Half the width of the ribbon, in metres.
const WIDE: f32 = 0.075;
/// Half the width and depth of the box, and its height.
const BOX: Vec3 = v(0.44, 0.76, 0.36);

/// The box is wider at the top and leans a little.
fn corners() -> Corners {
    std::array::from_fn(|i| {
        let [x, y, z] = [0, 1, 2].map(|bit| (i >> bit & 1) as f32);
        let wide = 0.96 + 0.05 * y;
        let side = |k: f32, half: f32| (2.0 * k - 1.0) * half * wide;
        v(
            side(x, BOX.x) + 0.02 * y,
            y * (BOX.y + 0.03 * x - 0.02 * z),
            side(z, BOX.z),
        )
    })
}

/// One side of the box as somebody sees it who stands before it: lower left, lower right, upper
/// right and upper left corner.
struct Face([Vec3; 4], Vec3);

impl Face {
    /// Front, right, back and left as seen from above, and the top with the front below.
    fn all() -> [Self; 5] {
        let c = corners();
        [
            Self([c[1], c[0], c[2], c[3]], Vec3::NEG_Z),
            Self([c[0], c[4], c[6], c[2]], Vec3::NEG_X),
            Self([c[4], c[5], c[7], c[6]], Vec3::Z),
            Self([c[5], c[1], c[3], c[7]], Vec3::X),
            Self([c[3], c[2], c[6], c[7]], Vec3::Y),
        ]
    }

    /// A place on it: metres to the right of its middle and up from its lower edge.
    fn at(&self, p: Vec2, lift: f32) -> Vec3 {
        let [a, b, c, d] = self.0;
        let (wide, high) = (a.distance(b), a.distance(d));
        let x = p.x / wide + 0.5;
        a.lerp(b, x).lerp(d.lerp(c, x), p.y / high) + self.1 * lift
    }

    fn high(&self) -> f32 {
        self.0[0].distance(self.0[3])
    }

    fn paint(&self, m: &mut Mesh, layer: f32, s: Surface, shape: &[Vec2]) {
        let all: Vec<Vec3> = shape.iter().map(|p| self.at(*p, 0.003 * layer)).collect();
        flat(m, &all, self.1, s);
    }
}

/// A turned rectangle.
fn card(at: Vec2, half: Vec2, turn: f32) -> [Vec2; 4] {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, y)| at + Vec2::from_angle(turn).rotate(vec2(x, y) * half))
}

fn blob(at: Vec2, r: f32, n: usize) -> Vec<Vec2> {
    let corner = |i| Vec2::from_angle(i as f32 * TAU / n as f32) * r;
    (0..n).map(|i| at + corner(i)).collect()
}

/// A band of cloth along `path` that one sees from both sides. `side` is half of its width.
fn band(m: &mut Mesh, path: &[Vec3], side: impl Fn(usize) -> Vec3, s: Surface, inner: Rgb) {
    for (k, c) in [(1.0, s.color), (-1.0, inner)] {
        let rows: Vec<Vec<Vec3>> = path
            .iter()
            .enumerate()
            .map(|(i, p)| vec![*p + side(i) * k, *p - side(i) * k])
            .collect();
        m.grid(&rows, false, s, &|_, _| c);
    }
}

/// The ribbon around the sides, up to a share of their height.
fn ribbon(m: &mut Mesh, up: f32) {
    let light = RIBBON.mix(palette::EYE_WHITE, 0.72);
    for face in Face::all() {
        let top = face.1 == Vec3::Y;
        let (low, high) = (0.0, face.high() * if top { 1.0 } else { up });
        if top && up < 1.0 {
            continue;
        }
        let strip = |m: &mut Mesh, layer: f32, half: f32, c: Rgb| {
            let (a, b) = (low - 0.004, high + 0.004);
            let up = [vec2(-half, a), vec2(half, a), vec2(half, b), vec2(-half, b)];
            face.paint(m, layer, cloth(c), &up);
            if top {
                let (wide, y) = (face.0[0].distance(face.0[1]) * 0.5 + 0.004, high * 0.5);
                face.paint(
                    m,
                    layer + 0.5,
                    cloth(c),
                    &card(vec2(0.0, y), vec2(wide, half), 0.0),
                );
            }
        };
        strip(m, 3.0, WIDE, RIBBON);
        strip(m, 4.0, 0.018, light);
    }
}

/// A rosette out of loops, 0.7 m across. `at` is where it is tied.
fn bow(m: &mut Mesh, at: Vec3, turn: Quat) {
    let deep = RIBBON.shade(0.62);
    let mut loop_ = |around: f32, rise: f32, long: f32, wide: f32| {
        let (s, c) = around.sin_cos();
        let (out, side) = (v(c, 0.0, s), v(-s, 0.0, c));
        // From the knot over the top and back below.
        let path: Vec<Vec3> = (0..=7)
            .map(|i| {
                let a = (i as f32 / 7.0 - 0.5) * TAU;
                let far = long * 0.5 * (1.0 + a.cos());
                let up = 0.30 * long * a.sin() * (1.0 - 0.35 * a.cos().max(-0.5));
                let p = vec2(far, -up).rotate(Vec2::from_angle(rise));
                at + turn * (out * p.x + Vec3::Y * p.y)
            })
            .collect();
        // Narrow at the knot.
        let half =
            |i: usize| turn * side * wide * [0.35, 0.85, 1.0, 1.05, 1.05, 1.0, 0.85, 0.35][i];
        band(m, &path, half, cloth(RIBBON), deep);
    };
    for i in 0..5 {
        loop_(0.35 + i as f32 * TAU / 5.0, 0.42, 0.38, 0.095);
    }
    for i in 0..2 {
        loop_(1.0 + i as f32 * PI, 1.12, 0.29, 0.080);
    }
    m.ball(
        at + turn * Vec3::Y * 0.05,
        v(0.075, 0.065, 0.075),
        turn,
        4,
        cloth(RIBBON.shade(0.85)),
    );
}

/// Stamp, address and signs for the postman.
fn labels(m: &mut Mesh) {
    let ink = Surface::paint(palette::WOOD_DARK);
    let paper = Surface::paint(palette::PAPER);
    let [front, right, back, left, _] = Face::all();
    for face in [&front, &back] {
        // The stamp shows a sun over a hill.
        let (at, turn) = (vec2(0.275, 0.58), -0.09);
        let on = |x: f32, y: f32| at + Vec2::from_angle(turn).rotate(vec2(x, y));
        face.paint(m, 2.0, paper, &card(at, vec2(0.105, 0.120), turn));
        let sky = Surface::paint(palette::PIPE_WATER);
        face.paint(m, 3.0, sky, &card(at, vec2(0.080, 0.095), turn));
        let sun = Surface::paint(palette::MONEY);
        face.paint(m, 4.0, sun, &blob(on(0.02, 0.02), 0.045, 8));
        let hill = [
            on(-0.080, -0.095),
            on(0.080, -0.095),
            on(0.080, -0.04),
            on(-0.03, -0.015),
        ];
        face.paint(m, 5.0, Surface::paint(palette::GRASS), &hill);
        // Waves of the postmark.
        for i in 0..3 {
            let y = 0.05 - 0.05 * i as f32;
            let from = on(-0.135, y);
            face.paint(m, 6.0, ink, &card(from, vec2(0.052, 0.008), turn + 0.12));
        }
        // An address that nobody can read.
        let (at, turn) = (vec2(-0.265, 0.27), 0.06);
        face.paint(m, 2.0, paper, &card(at, vec2(0.135, 0.105), turn));
        for (i, long) in [0.09, 0.10, 0.06].into_iter().enumerate() {
            let line = at + vec2(long - 0.105, 0.05 - 0.05 * i as f32);
            face.paint(m, 3.0, ink, &card(line, vec2(long, 0.011), turn));
        }
    }
    for face in [&right, &left] {
        for x in [0.17, 0.27] {
            let y = 0.46;
            face.paint(m, 2.0, ink, &card(vec2(x, y), vec2(0.016, 0.07), 0.0));
            let tip = [
                vec2(x - 0.045, y + 0.06),
                vec2(x + 0.045, y + 0.06),
                vec2(x, y + 0.14),
            ];
            face.paint(m, 2.0, ink, &tip);
        }
        face.paint(m, 2.0, ink, &card(vec2(0.22, 0.36), vec2(0.09, 0.010), 0.0));
        // Handle with love.
        let red = Surface::paint(palette::BLOSSOM);
        let at = vec2(-0.22, 0.30);
        let heart = [
            (0.0, -0.085),
            (0.075, 0.0),
            (0.062, 0.05),
            (0.03, 0.055),
            (0.0, 0.028),
        ];
        for side in [1.0, -1.0] {
            let half: Vec<Vec2> = heart.iter().map(|p| at + vec2(p.0 * side, p.1)).collect();
            face.paint(m, 2.0, red, &half);
        }
    }
}

/// The parcel stands on its origin, and its front is -Z. It is 0.9 m wide, and its bow is on top.
#[inline(never)]
pub fn gift() -> Mesh {
    let mut m = Mesh::new();
    m.hexa(corners(), 0.028, Surface::paint(board()));
    let faces = Face::all();
    // Tape over the lid, down on both sides.
    let top = &faces[4];
    let middle = vec2(0.0, top.high() * 0.5);
    top.paint(&mut m, 1.0, tape(), &card(middle, vec2(0.455, 0.125), 0.0));
    for face in [&faces[1], &faces[3]] {
        let at = vec2(0.0, face.high() - 0.10);
        face.paint(&mut m, 1.0, tape(), &card(at, vec2(0.125, 0.104), 0.0));
    }
    labels(&mut m);
    ribbon(&mut m, 1.0);
    let knot = v(0.02, BOX.y + 0.03, 0.0);
    // Two ends hang over the edge.
    for (side, out) in [(-1.0, -0.12), (1.0, 0.20)] {
        let path = [
            knot + Vec3::Y * 0.03,
            knot + v(0.6 * out, 0.045, 0.24 * side),
            knot + v(out, 0.02, 0.385 * side),
            knot + v(1.15 * out, -0.12, 0.425 * side),
            knot + v(1.1 * out, -0.25, 0.400 * side),
        ];
        let c = RIBBON.shade(1.06);
        band(&mut m, &path, |_| Vec3::X * 0.060, cloth(c), c.shade(0.8));
    }
    bow(&mut m, knot, Quat::from_rotation_y(0.2));
    m
}

/// A sheet of cardboard with a thickness. `out` is the side with the first colour.
fn sheet(m: &mut Mesh, c: [Vec3; 4], out: Vec3, colors: [Rgb; 2]) {
    let up = out.normalize() * 0.010;
    let middle = (c[0] + c[1] + c[2] + c[3]) * 0.25;
    for (k, color) in [(1.0, colors[0]), (-1.0, colors[1])] {
        flat(m, &c.map(|p| p + up * k), out * k, Surface::paint(color));
    }
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let quad = [a - up, b - up, b + up, a + up];
        flat(m, &quad, (a + b) * 0.5 - middle, Surface::paint(edge()));
    }
}

/// The same parcel with its flaps up and its ribbon undone. Warm light shines out, and something of
/// each help looks over the edge.
#[inline(never)]
pub fn gift_open() -> Mesh {
    let mut m = Mesh::new();
    let faces = Face::all();
    let glow = |c: Rgb| Surface::new(c, Material::Glow);
    let (hot, warm) = (palette::MONEY, palette::PIPE_COPPER);
    let low = 0.40;
    let bottom: Vec<Vec3> = faces[..4]
        .iter()
        .map(|face| face.at(vec2(-0.5 * face.0[0].distance(face.0[1]), low), 0.0))
        .collect();
    flat(&mut m, &bottom, Vec3::Y, glow(hot));
    // Each flap with how far it has turned over, from upright on.
    let flaps = [2.05f32, 0.55, 0.30, 1.35];
    for (face, turn) in faces[..4].iter().zip(flaps) {
        let (half, high) = (face.0[0].distance(face.0[1]) * 0.5, face.high());
        let outside = [
            vec2(-half, 0.0),
            vec2(half, 0.0),
            vec2(half, high),
            vec2(-half, high),
        ];
        face.paint(&mut m, 0.0, Surface::paint(board()), &outside);
        // Light climbs up on the inside.
        let rows: Vec<Vec<Vec3>> = [low, 0.5 * (low + high), high]
            .into_iter()
            .map(|y| {
                let x = half - 0.012;
                vec![face.at(vec2(-x, y), -0.012), face.at(vec2(x, y), -0.012)]
            })
            .collect();
        m.grid(&rows, false, glow(hot), &|r, _| {
            hot.mix(warm, 0.35 + 0.4 * r as f32)
        });
        let rim = [-half, half].map(|x| face.at(vec2(x, high), 0.0));
        let back = [half - 0.012, 0.012 - half].map(|x| face.at(vec2(x, high), -0.014));
        flat(
            &mut m,
            &[rim[0], rim[1], back[0], back[1]],
            Vec3::Y,
            Surface::paint(edge()),
        );
        let (s, c) = turn.sin_cos();
        let way = (face.1 * s + Vec3::Y * c) * 0.33;
        let slant = (rim[1] - rim[0]) * 0.07;
        let flap = [rim[0], rim[1], rim[1] + way - slant, rim[0] + way + slant];
        // Its inside catches the light near the box.
        let inside = face.1 * -c + Vec3::Y * s;
        let start = m.vertices.len();
        sheet(
            &mut m,
            flap,
            inside,
            [board().mix(palette::WALL_HONEY, 0.35), board()],
        );
        let hinge = (rim[0] + rim[1]) * 0.5;
        m.tint_from(start, |p, c| {
            let near = 1.0 - ((p - hinge).dot(way.normalize()) / 0.33).clamp(0.0, 1.0);
            c.mix(palette::MONEY, 0.45 * near)
        });
    }
    labels(&mut m);
    ribbon(&mut m, 0.93);
    // The ribbon lies on the lawn, and the bow beside it.
    for (side, long) in [(-1.0f32, 0.55), (1.0, 0.62)] {
        let path: Vec<Vec3> = (0..=6)
            .map(|i| {
                let k = i as f32 / 6.0;
                let curl = 0.10 * (k * 7.0).sin();
                v(
                    side * (0.45 + long * k),
                    0.018 + 0.05 * (k * 9.0).sin().abs(),
                    curl - 0.15 * k,
                )
            })
            .collect();
        band(
            &mut m,
            &path,
            |_| Vec3::Z * 0.065,
            cloth(RIBBON),
            RIBBON.shade(0.7),
        );
    }
    bow(&mut m, v(-0.52, 0.07, -0.42), Quat::from_rotation_z(0.25));
    inside(&mut m);
    m
}

/// What looks out: a cog, a telephone and an umbrella, in torn paper.
fn inside(m: &mut Mesh) {
    // Paper in all colours.
    let papers = [
        palette::BLOSSOM,
        palette::PAPER,
        palette::WALL_TEAL,
        palette::MONEY,
    ];
    for i in 0..12 {
        let a = i as f32 * 2.4;
        let at = v(0.36 * a.cos(), 0.62, 0.28 * a.sin()) * v(1.0, 1.0, 1.0);
        let out = v(a.cos(), 0.0, a.sin());
        let side = v(-a.sin(), 0.0, a.cos()) * 0.085;
        let tip = at + out * 0.06 + Vec3::Y * (0.20 + 0.05 * (i % 3) as f32) + side * 0.5;
        let c = Surface::paint(papers[i % 4]);
        for k in [1.0, -1.0] {
            flat(m, &[at - side, at + side, tip], out * k, c);
        }
    }
    // The cog leans at the back.
    let (at, turn) = (
        v(0.17, 0.90, 0.09),
        Quat::from_rotation_y(-0.35) * Quat::from_rotation_z(0.2),
    );
    let teeth = 9;
    let metal = shiny(palette::PIPE_COPPER);
    let ring: Vec<Vec3> = (0..teeth * 4)
        .map(|i| {
            let r = if i % 4 < 2 { 0.235 } else { 0.180 };
            let (s, c) = (i as f32 * TAU / (teeth * 4) as f32).sin_cos();
            v(c * r, s * r, 0.0)
        })
        .collect();
    let deep = Vec3::Z * 0.035;
    let put = |p: Vec3| at + turn * p;
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        for k in [-1.0, 1.0] {
            let face = [put(deep * k), put(a + deep * k), put(b + deep * k)];
            flat(m, &face, turn * deep * k, metal);
        }
        let side = [a - deep, b - deep, b + deep, a + deep].map(put);
        let along = b - a;
        flat(
            m,
            &side,
            turn * v(along.y, -along.x, 0.0),
            shiny(palette::PIPE_COPPER.shade(0.8)),
        );
    }
    let hub = shiny(palette::METAL_DARK);
    for k in [-1.0, 1.0] {
        let disc: Vec<Vec3> = (0..8)
            .map(|i| {
                let (s, c) = (i as f32 * TAU / 8.0).sin_cos();
                put(v(0.065 * c, 0.065 * s, 0.039 * k))
            })
            .collect();
        flat(m, &disc, turn * deep * k, hub);
    }
    // The telephone.
    let red = shiny(palette::WALL_TEAL);
    let (low, high) = (v(-0.27, 0.74, -0.12), v(-0.15, 1.10, -0.10));
    m.beam(low, high, (0.062, 0.050), 1.0, 0.018, red);
    let ear = v(-0.11, 0.035, -0.07);
    for p in [low, high] {
        m.beam(p - ear * 0.35, p + ear, (0.120, 0.120), 1.15, 0.028, red);
    }
    // The umbrella with its handle up.
    let foot = v(-0.02, 0.66, 0.20);
    let tip = v(-0.10, 1.10, 0.23);
    m.limb(
        &[
            (foot, 0.085),
            (foot.lerp(tip, 0.35), 0.075),
            (foot.lerp(tip, 0.75), 0.030),
        ],
        6,
        cloth(palette::WALL_LILAC),
    );
    let crook = [
        (foot, 0.022),
        (tip, 0.022),
        (tip + v(-0.03, 0.09, 0.01), 0.025),
        (tip + v(-0.09, 0.11, 0.01), 0.025),
        (tip + v(-0.13, 0.05, 0.01), 0.025),
    ];
    m.limb(&crook, 5, wood(palette::WOOD_DARK, Grain::Y));
}

/// An old bed sheet with stripes, 2.5 m wide. The origin is the top of the parcel, and the cords go
/// to the corners of that.
#[inline(never)]
pub fn parachute() -> Mesh {
    const GORES: usize = 10;
    let mut m = Mesh::new();
    // Height above the origin and radius, from the hem to the vent.
    let rows = [
        (1.50, 1.19),
        (1.72, 1.22),
        (2.03, 1.06),
        (2.29, 0.74),
        (2.44, 0.34),
        (2.47, 0.10),
    ];
    let place = |(y, r): (f32, f32), q: usize| {
        let a = q as f32 * PI / GORES as f32;
        // Each stripe is blown up between two cords, and its hem hangs in a bow.
        let full = if q % 2 == 1 { 1.0 } else { 0.0 };
        let r = r * (0.955 + 0.075 * full);
        let y = y + if y < 1.6 { 0.10 * full } else { 0.0 };
        v(a.cos() * r * 1.03, y, a.sin() * r * 0.98)
    };
    let around = 2 * GORES;
    let color = |q: usize| match q / 2 {
        // It was too small, so somebody sewed in a piece of curtain.
        3 => palette::WALL_TEAL,
        n if n % 2 == 0 => RIBBON,
        _ => palette::TRIM_CREAM,
    };
    let cloth_ = cloth(RIBBON);
    let outside: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|row| (0..around).map(|q| place(*row, q)).collect())
        .collect();
    m.grid(&outside, true, cloth_, &|_, q| color(q));
    // The sun shines through the cloth, so its inside takes the light of the outside.
    let start = m.vertices.len();
    let inside: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|row| {
            (0..around)
                .rev()
                .map(|q| place((row.0 - 0.006, row.1 * 0.994), q))
                .collect()
        })
        .collect();
    m.grid(&inside, true, cloth_, &|_, q| {
        let q = (2 * around - 2 - q) % around;
        color(q).shade(0.86)
    });
    for corner in &mut m.vertices[start..] {
        corner.normal = corner.normal.map(|n| -n);
    }
    // Thick cords, or one would not see them from the other garden.
    let string = cloth(palette::PAPER);
    let top = corners();
    for i in 0..GORES {
        let hem = place(rows[0], 2 * i);
        let corner = top[2 | usize::from(hem.x > 0.0) | usize::from(hem.z > 0.0) << 2];
        let foot = corner - Vec3::Y * 0.80;
        let (x, _, z) = crate::mesh::frame(hem - foot);
        let rows: Vec<Vec<Vec3>> = [foot, hem]
            .iter()
            .map(|p| {
                let corner = |q: usize| {
                    let (s, c) = (q as f32 * TAU / 3.0).sin_cos();
                    *p + (x * c + z * s) * 0.014
                };
                (0..3).map(corner).collect()
            })
            .collect();
        m.grid(&rows, true, string, &|_, _| string.color);
    }
    m
}

/// One metre of ribbon along +Y, to be stretched between a hand and a bow.
#[inline(never)]
pub fn strip() -> Mesh {
    let mut m = Mesh::new();
    let path: Vec<Vec3> = (0..=4).map(|i| Vec3::Y * (i as f32 / 4.0)).collect();
    // Two of them across, so that it is never seen from its edge alone.
    for (side, c) in [(Vec3::X, 1.0), (Vec3::Z, 0.85)] {
        let c = RIBBON.shade(c);
        band(&mut m, &path, |_| side * 0.024, cloth(c), c);
    }
    m
}

/// A white tea towel on a wooden spoon. The fist is at the origin, and the towel flies to +X.
#[inline(never)]
pub fn towel() -> Mesh {
    let mut m = Mesh::new();
    let spoon = palette::WOOD_LIGHT;
    m.limb(
        &[
            (v(0.0, -0.16, 0.0), 0.020),
            (v(0.0, 0.40, 0.0), 0.018),
            (v(0.0, 0.84, 0.0), 0.017),
        ],
        6,
        wood(spoon, Grain::Y),
    );
    m.ball(
        v(0.0, 0.92, 0.0),
        v(0.065, 0.095, 0.030),
        Quat::IDENTITY,
        5,
        wood(spoon.shade(1.05), Grain::Y),
    );
    let white = palette::EYE_WHITE;
    let place = |x: f32, k: f32| {
        // It hangs down more and more, and waves.
        let sag = 0.20 * x * x;
        let wave = 0.055 * x.sqrt() * (x * 9.0 - 0.8 * k).sin();
        v(
            0.015 + 0.80 * x - 0.05 * k * x,
            0.80 - 0.50 * k * (0.86 + 0.14 * x) - sag,
            wave,
        )
    };
    // Thin red lines cross each other all over it, so that it looks like a kitchen and not like the flag
    // of a country.
    let along = [0.0, 0.20, 0.24, 0.46, 0.50, 0.72, 0.76, 0.94, 1.0];
    let down = [0.0, 0.18, 0.24, 0.47, 0.53, 0.76, 0.82, 1.0];
    let red = palette::DOOR_RED;
    // The sides are a little apart: the copy for far away merges points in the same place, and then
    // both would take the light of one.
    for k in [1.0, -1.0] {
        let apart = Vec3::Z * 0.004 * k;
        let rows: Vec<Vec<Vec3>> = along
            .iter()
            .map(|x| {
                let mut row: Vec<Vec3> = down.iter().map(|k| place(*x, *k) + apart).collect();
                if k < 0.0 {
                    row.reverse();
                }
                row
            })
            .collect();
        m.grid(&rows, false, cloth(white), &|r, q| {
            if [1, 3, 5].contains(&r) || [1, 3, 5].contains(&q) {
                red
            } else {
                white
            }
        });
    }
    // Knots hold it on the spoon.
    for y in [0.78, 0.33] {
        m.ball(
            v(0.0, y, 0.0),
            v(0.038, 0.032, 0.038),
            Quat::IDENTITY,
            4,
            cloth(white.shade(0.93)),
        );
    }
    m
}
