//! One thing for each neighbour that nobody else would own. It tells the joke of their quarrel with
//! you (`wars_levels/data/neighbours.json`) without words. One sees it from your garden once the
//! front of the house is gone. Rooms that far from the eye leave out every part below half a metre
//! and everything thinner than 12 cm (`wars_render/src/rooms.rs`), so what carries the joke is
//! larger than that.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::Vec3;
use wars_art::house::kit::noise;
use wars_art::palette::{self as p, Rgb};

use super::seats::bare_sofa;
use super::{Item, middle, wall};
use crate::shape::{Shape, cloth, glow, grit, leaves, paint, pole, shiny, v, wood};

/// Moves the back of a thing that sticks out far to where [`wall`] expects it.
fn flush(s: Shape) -> Shape {
    let (lo, hi) = s.0.bounds().unwrap_or_default();
    s.shift(Vec3::Z * (lo.z + hi.z) * -0.5)
}

/// A disc of paper or paint that faces +Z.
fn dot(s: Shape, at: Vec3, r: f32, c: Rgb) -> Shape {
    let one = Shape::new()
        .disc(Vec3::ZERO, r, 9, paint(c))
        .tilt(FRAC_PI_2, 0.0, 0.0);
    s.with(&one.0, at, 0.0)
}

/// A flat line from `a` to `b` that faces +Z.
fn line(s: Shape, a: Vec3, b: Vec3, w: f32, c: Rgb) -> Shape {
    let side = (b - a).cross(Vec3::Z).normalize_or_zero() * w * 0.5;
    s.panel([a + side, b + side, b - side, a - side], paint(c))
}

/// A tyre with a hub, around the Z axis.
fn tyre(s: Shape, at: Vec3, r: f32, w: f32, hub: Rgb) -> Shape {
    let one = Shape::new()
        .turned(
            v(0.0, -w * 0.5, 0.0),
            &[(r * 0.6, 0.0), (r, w * 0.2), (r, w * 0.8), (r * 0.6, w)],
            12,
            paint(p::CABLE_BLACK),
        )
        .turned(
            v(0.0, w * 0.4, 0.0),
            &[(r * 0.62, 0.0), (r * 0.2, w * 0.2), (0.0, w * 0.2)],
            8,
            shiny(hub),
        )
        .tilt(FRAC_PI_2, 0.0, 0.0);
    s.with(&one.0, at, 0.0)
}

/// Gary has no kitchen, only a shed: a stove below a wheelbarrow.
pub fn secret_stove() -> Item {
    let enamel = p::CLOUD;
    let mut s = Shape::new()
        .soft(v(0.0, 0.05, 0.0), v(0.86, 0.84, 0.62), 0.04, shiny(enamel))
        .on(v(0.0, 0.0, 0.0), v(0.76, 0.06, 0.52), paint(p::INK))
        .raised(
            v(0.0, 0.36, 0.31),
            0.7,
            0.44,
            0.025,
            shiny(enamel.shade(0.9)),
        )
        .face(v(0.0, 0.35, 0.337), 0.48, 0.24, glow(p::PIPE_COPPER))
        .stick(
            v(-0.28, 0.54, 0.37),
            v(0.28, 0.54, 0.37),
            0.035,
            1.0,
            shiny(p::METAL),
        );
    for x in [-0.27, -0.09, 0.09, 0.27] {
        s = dot(s, v(x, 0.72, 0.315), 0.05, p::DOOR_RED);
    }
    // The handle of a pan sticks out below the wheelbarrow.
    s = s.rod(
        v(0.2, 0.92, 0.2),
        v(0.34, 0.95, 0.62),
        (0.028, 0.034),
        6,
        paint(p::CABLE_BLACK),
    );
    let steel = p::HEDGE;
    let barrow = Shape::new()
        .tub(Vec3::ZERO, v(1.1, 0.4, 0.74), 0.68, shiny(steel))
        // The rim, which is now below.
        .slab(
            v(0.0, 0.02, 0.36),
            v(1.16, 0.05, 0.05),
            shiny(steel.shade(0.8)),
        )
        .slab(
            v(0.55, 0.02, 0.0),
            v(0.05, 0.05, 0.74),
            shiny(steel.shade(0.8)),
        )
        .slab(
            v(-0.55, 0.02, 0.0),
            v(0.05, 0.05, 0.74),
            shiny(steel.shade(0.8)),
        );
    let mut barrow = tyre(barrow, v(-0.66, 0.38, 0.0), 0.23, 0.12, p::DOOR_RED);
    for z in [-0.24, 0.24] {
        barrow = barrow
            .stick(
                v(-0.68, 0.38, z * 0.45),
                v(0.98, 0.2, z * 1.3),
                0.055,
                1.0,
                wood(p::WOOD_LIGHT),
            )
            .rod(
                v(0.8, 0.22, z * 1.22),
                v(1.0, 0.198, z * 1.31),
                (0.042, 0.042),
                6,
                paint(p::DOOR_RED),
            )
            .stick(
                v(0.36, 0.3, z),
                v(0.42, 0.62, z * 1.1),
                0.05,
                1.0,
                shiny(p::METAL_DARK),
            );
    }
    let barrow = barrow.tilt(0.05, 0.0, -0.07);
    wall(
        ("secret stove", 60.0),
        s.with(&barrow.0, v(0.02, 0.92, 0.02), 0.06),
    )
}

/// What the council writes about it, held by a garden fork.
pub fn letters() -> Item {
    let mut s = Shape::new();
    for (i, (x, y, turn)) in [
        (-0.42, 1.86, 0.16),
        (0.4, 1.9, -0.12),
        (-0.18, 1.62, -0.2),
        (0.22, 1.58, 0.14),
        (0.0, 1.78, 0.04),
    ]
    .into_iter()
    .enumerate()
    {
        // The last one, in front, is the last warning.
        let k = if i == 4 { 1.5 } else { 1.0 };
        let mut one = Shape::new().sheet(
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, y)| v(x * 0.19, y * 0.25, 0.012 * (x + y))),
            paint(p::EYE_WHITE.shade(1.0 - 0.03 * i as f32)),
        );
        for (k, w) in [0.26, 0.2, 0.24].into_iter().enumerate() {
            let y = 0.17 - 0.06 * k as f32;
            let x = w * 0.5 - 0.14;
            one = one.face(v(x, y, 0.03), w, 0.022, paint(p::HAIR_GREY));
        }
        // A fat red stamp.
        one = dot(one, v(0.03, -0.09, 0.03), 0.13, p::CABLE_RED);
        one = dot(one, v(0.03, -0.09, 0.034), 0.085, p::EYE_WHITE);
        one = line(
            one,
            v(-0.09, -0.125, 0.038),
            v(0.15, -0.055, 0.038),
            0.05,
            p::CABLE_RED,
        );
        let one = one.scale(k).tilt(0.0, 0.0, turn);
        s = s.with(&one.0, v(x, y, 0.035 * i as f32), 0.0);
    }
    // The fork went in with some force.
    let mut fork = Shape::new()
        .rod(
            v(0.0, 0.3, 0.0),
            v(0.0, 1.0, 0.0),
            (0.024, 0.02),
            6,
            pole(p::WOOD_LIGHT),
        )
        .stick(
            v(-0.13, 0.26, 0.0),
            v(0.13, 0.26, 0.0),
            0.04,
            1.0,
            shiny(p::METAL_DARK),
        )
        .stick(
            v(-0.08, 1.02, 0.0),
            v(0.08, 1.02, 0.0),
            0.045,
            1.0,
            paint(p::DOOR_RED),
        );
    for x in [-0.12, -0.04, 0.04, 0.12] {
        fork = fork.stick(
            v(x, 0.27, 0.0),
            v(x, -0.02, 0.0),
            0.026,
            0.5,
            shiny(p::METAL_DARK),
        );
    }
    let fork = fork.tilt(1.05, 0.0, -0.45);
    wall(
        ("council letters", 4.0),
        flush(s.with(&fork.0, v(0.0, 1.78, 0.0), 0.35)),
    )
}

/// One boot or shoe with its toe towards -X. The colours are the shoe and its sole.
/// `bitten` leaves out the toe.
fn shoe((c, sole): (Rgb, Rgb), high: f32, bitten: bool) -> Shape {
    let mut path = vec![
        (v(-0.265, 0.095, 0.0), 0.035),
        (v(-0.245, 0.1, 0.0), 0.075),
        (v(-0.18, 0.11, 0.0), 0.098),
        (v(-0.06, 0.13, 0.0), 0.115),
        (v(0.06, 0.17, 0.0), 0.13),
        (v(0.11, 0.17 + high * 0.5, 0.0), 0.125),
        (v(0.12, 0.17 + high, 0.0), 0.118),
    ];
    let mut s = Shape::new();
    let from = if bitten { -0.17 } else { -0.29 };
    if bitten {
        path.drain(..2);
        path[0].1 = 0.108;
        // Shreds around a dark hole.
        s = s.turned(Vec3::ZERO, &[(0.106, 0.0), (0.0, 0.001)], 8, paint(p::INK));
        s = s.tilt(0.0, 0.0, FRAC_PI_2).shift(v(-0.178, 0.11, 0.0));
        for i in 0..7 {
            let (a, b) = (0.9 * i as f32 - 0.4, 0.9 * i as f32 + 0.4);
            let ring = |a: f32| v(-0.18, 0.11 + 0.106 * a.sin(), 0.106 * a.cos());
            let out = 0.03 + 0.06 * noise(3, i, 5);
            let tip = ring((a + b) * 0.5) - Vec3::X * out;
            s = s.sheet([ring(a), ring(b), tip, tip], cloth(c.shade(0.8)));
        }
    }
    s = s
        .pipe(&path, 8, cloth(c))
        .disc(v(0.12, 0.165 + high, 0.0), 0.117, 8, paint(p::INK));
    for i in 0..3 {
        let k = i as f32;
        let at = v(-0.07 + 0.06 * k, 0.25 + 0.036 * k, 0.0);
        s = s.stick(
            at - Vec3::Z * 0.09,
            at + Vec3::Z * 0.09,
            0.026,
            1.0,
            paint(sole),
        );
    }
    let (a, b) = (from, 0.25);
    s.soft(
        v((a + b) * 0.5, 0.0, 0.0),
        v(b - a, 0.075, 0.27),
        0.03,
        paint(sole),
    )
}

/// The shoes that Dennis has eaten, all left ones, shown like cups.
pub fn shoe_shelf() -> Item {
    let mut s = Shape::new();
    for (i, y) in [1.26, 1.82].into_iter().enumerate() {
        s = s.slab(v(0.0, y, 0.0), v(1.28, 0.05, 0.36), wood(p::WOOD_LIGHT));
        for x in [-0.55, 0.55] {
            s = s.stick(
                v(x, y - 0.22, -0.16),
                v(x, y - 0.02, 0.12),
                0.045,
                1.0,
                wood(p::WOOD_DARK),
            );
        }
        for (k, x) in [-0.33, 0.33].into_iter().enumerate() {
            let (c, high, bitten) = [
                (p::DOOR_RED, 0.1, true),
                (p::WALL_NAVY, 0.16, false),
                (p::WALL_BUTTER, 0.18, false),
                (p::HEDGE, 0.1, true),
            ][i * 2 + k];
            let mut one = shoe((c, p::EYE_WHITE), high, bitten);
            if !bitten {
                // Marks of teeth in the side.
                for j in 0..5 {
                    let a = 0.62 * j as f32 + 0.3;
                    let at = v(0.02 + 0.09 * a.cos(), 0.15 + 0.06 * a.sin(), 0.13);
                    one = dot(one, at, 0.022, p::INK);
                }
            }
            s = s
                .on(v(x, y + 0.025, 0.0), v(0.5, 0.05, 0.3), wood(p::WOOD_DARK))
                .face(v(x, y + 0.05, 0.153), 0.18, 0.034, shiny(p::MONEY))
                .with(&one.0, v(x + 0.02, y + 0.075, 0.0), 0.12);
        }
    }
    wall(("shoe collection", 8.0), s)
}

/// Where Dennis sleeps it off.
pub fn dog_basket() -> Item {
    let straw = cloth(p::HAY.shade(0.78));
    let mut s = Shape::new()
        .turned(
            Vec3::ZERO,
            &[
                (0.4, 0.0),
                (0.47, 0.26),
                (0.44, 0.3),
                (0.4, 0.26),
                (0.37, 0.1),
            ],
            14,
            straw,
        )
        // Lower in front, where he gets in.
        .bend(|q| {
            let low = ((q.z - 0.2) / 0.27).clamp(0.0, 1.0);
            v(q.x, q.y * (1.0 - 0.5 * low), q.z)
        })
        .cushion(v(0.0, 0.12, 0.0), v(0.38, 0.09, 0.38), cloth(p::WALL_TEAL));
    let bone = paint(p::BONE);
    let mut one = Shape::new().rod(
        v(-0.16, 0.0, 0.0),
        v(0.16, 0.0, 0.0),
        (0.035, 0.035),
        6,
        bone,
    );
    for (x, y) in [(-0.17, 0.04), (-0.17, -0.04), (0.17, 0.04), (0.17, -0.04)] {
        one = one.ball(v(x, y, 0.0), 0.055, bone);
    }
    let one = one.tilt(-0.9, 0.0, 0.3);
    s = s.with(&one.0, v(0.08, 0.27, 0.12), 0.3);
    wall(("dog basket", 5.0), s)
}

/// Norbert's old tent, pitched on the rug. One pole is missing, so a broom has to do.
pub fn indoor_tent() -> Item {
    let c = p::WALL_TEAL;
    let (half, deep, top) = (0.82, 0.78, 1.32);
    // From the ridge down to the floor, with a sag in the middle.
    let side = move |k: f32| {
        move |a: f32, b: f32| {
            let z = deep * (2.0 * a - 1.0);
            let ridge = top - 0.1 * (1.0 - (2.0 * a - 1.0).powi(2)) - 0.12 * (1.0 - a);
            let hang = 0.09 * (b * PI).sin();
            v(k * (half * b - hang), ridge * (1.0 - b), z)
        }
    };
    let look = move |i: u32, _: u32| cloth(if i == 1 { p::TRIM_CREAM } else { c });
    let dark = move |_: u32, _: u32| cloth(c.shade(0.55));
    let mut s = Shape::new()
        .drape((5, 4), side(1.0), dark)
        .drape(
            (5, 4),
            move |a, b| side(1.0)(1.0 - a, b),
            move |i, j| look(4 - i, j),
        )
        .drape((5, 4), move |a, b| side(-1.0)(1.0 - a, b), dark)
        .drape((5, 4), side(-1.0), look)
        // The back wall.
        .sheet(
            [
                v(-half, 0.0, -deep),
                v(half, 0.0, -deep),
                v(0.0, top - 0.12, -deep),
                v(0.0, top - 0.12, -deep),
            ],
            cloth(c.shade(0.7)),
        );
    // Flaps, folded back.
    for k in [-1.0, 1.0] {
        s = s.sheet(
            [
                v(k * half, 0.0, deep + 0.01),
                v(k * (half - 0.3), 0.02, deep + 0.16),
                v(k * 0.05, top - 0.12, deep + 0.03),
                v(k * 0.03, top - 0.02, deep + 0.01),
            ],
            cloth(p::TRIM_CREAM.mix(c, 0.35)),
        );
        // A rope and its peg, right through the floor boards.
        let peg = v(k * 0.66, 0.0, deep + 0.26);
        s = s
            .rod(
                peg + Vec3::Y * 0.14,
                v(0.0, top - 0.02, deep + 0.02),
                (0.011, 0.011),
                3,
                cloth(p::EYE_WHITE),
            )
            .stick(
                peg,
                peg + v(k * 0.04, 0.2, 0.05),
                0.05,
                1.3,
                pole(p::WOOD_LIGHT),
            );
    }
    // The broom.
    let up = v(0.02, top + 0.02, deep + 0.03);
    s = s
        .rod(
            v(0.0, 0.0, deep + 0.03),
            up,
            (0.026, 0.024),
            6,
            pole(p::WOOD_LIGHT),
        )
        .slab(up + Vec3::Y * 0.03, v(0.42, 0.07, 0.09), wood(p::DOOR_RED))
        .tub(up + Vec3::Y * 0.06, v(0.4, 0.2, 0.09), 1.15, cloth(p::HAY));
    // Patches, a sleeping bag and a lantern.
    for (a, b, k) in [(0.62, 0.45, 1.0), (0.3, 0.6, -1.0)] {
        let f = side(k);
        let out = v(k * 0.02, 0.012, 0.0);
        let q = [(0.0, 0.0), (0.0, 0.2), (0.15, 0.2), (0.15, 0.0)]
            .map(|(da, db)| f(a + da, b + db) + out);
        s = s.sheet(q, cloth(p::WALL_CORAL));
    }
    s = s
        .soft(
            v(0.12, 0.02, -0.1),
            v(0.62, 0.17, 1.4),
            0.07,
            cloth(p::DOOR_RED),
        )
        .cushion(v(0.12, 0.23, 0.48), v(0.26, 0.08, 0.16), cloth(p::PAPER))
        .drum(v(-0.42, 0.0, 0.6), 0.075, 0.06, 7, paint(p::HEDGE))
        .drum(v(-0.42, 0.06, 0.6), 0.06, 0.16, 7, glow(p::WINDOW_GLOW))
        .drum(v(-0.42, 0.22, 0.6), 0.08, 0.05, 7, paint(p::HEDGE));
    // Boots wait outside, as they should.
    for (x, turn) in [(-0.2, 1.3), (0.16, 1.75)] {
        let one = shoe((p::WOOD_DARK, p::BOOT), 0.24, false).scale(0.9);
        s = s.with(&one.0, v(x - 0.1, 0.0, deep + 0.3), turn);
    }
    middle(("indoor tent", 12.0), s)
}

/// Mr Nowak still looks for the car that stood across his gate in 1998.
pub fn suspect_board() -> Item {
    let (w, h, y) = (1.02, 0.86, 1.62);
    let mut s = Shape::new()
        .slab(
            v(0.0, y, -0.02),
            v(w + 0.1, h + 0.1, 0.02),
            wood(p::WOOD_DARK),
        )
        .face(v(0.0, y, -0.004), w, h, grit(p::ROOT))
        .border(v(0.0, y, -0.006), (w, h), 0.06, wood(p::WOOD_DARK));
    // The photo of your car, as large as it deserves.
    let car = |s: Shape, at: Vec3, k: f32, c: Rgb| {
        let q = |x: f32, y: f32, z: f32| at + v(x * k, y * k, z);
        let s = s
            .panel(
                [
                    q(-0.21, -0.07, 0.004),
                    q(0.21, -0.07, 0.004),
                    q(0.13, 0.02, 0.004),
                    q(-0.13, 0.02, 0.004),
                ],
                paint(c),
            )
            .panel(
                [
                    q(0.21, -0.07, 0.004),
                    q(0.21, -0.07, 0.004),
                    q(0.2, 0.02, 0.004),
                    q(0.13, 0.02, 0.004),
                ],
                paint(c),
            )
            .panel(
                [
                    q(-0.21, -0.07, 0.004),
                    q(-0.21, -0.07, 0.004),
                    q(-0.13, 0.02, 0.004),
                    q(-0.21, 0.02, 0.004),
                ],
                paint(c),
            )
            .panel(
                [
                    q(-0.13, 0.02, 0.004),
                    q(0.13, 0.02, 0.004),
                    q(0.07, 0.11, 0.004),
                    q(-0.08, 0.11, 0.004),
                ],
                paint(c.shade(0.85)),
            )
            .panel(
                [
                    q(-0.09, 0.025, 0.009),
                    q(0.09, 0.025, 0.009),
                    q(0.055, 0.092, 0.009),
                    q(-0.065, 0.092, 0.009),
                ],
                paint(p::WINDOW_GLASS),
            );
        [-0.12, 0.12].into_iter().fold(s, |s, x| {
            let s = dot(s, q(x, -0.075, 0.009), 0.05 * k, p::INK);
            dot(s, q(x, -0.075, 0.013), 0.022 * k, p::METAL)
        })
    };
    let photo = |s: Shape, (x, y): (f32, f32), (w, h): (f32, f32), turn: f32, back: Rgb| {
        let one = Shape::new()
            .face(v(0.0, 0.0, 0.0), w + 0.05, h + 0.05, paint(p::EYE_WHITE))
            .face(v(0.0, 0.0, 0.004), w, h, paint(back))
            .tilt(0.0, 0.0, turn);
        s.with(&one.0, v(x, y, 0.006), 0.0)
    };
    s = photo(s, (0.0, y - 0.02), (0.68, 0.42), 0.03, p::WALL_SKY);
    s = s.face(v(0.0, y - 0.165, 0.013), 0.64, 0.11, paint(p::CONCRETE));
    s = car(s, v(0.0, y - 0.04, 0.014), 1.45, p::DOOR_RED);
    // Clues: tyres, a key, your house and somebody with a scarf.
    let clues = [
        (-0.37, 0.29),
        (0.37, 0.3),
        (-0.39, -0.3),
        (0.38, -0.31),
        (0.02, 0.33),
    ];
    let backs = [
        p::WALL_BUTTER,
        p::GRASS_TIP,
        p::WALL_MINT,
        p::WALL_LILAC,
        p::WALL_CORAL,
    ];
    for (i, ((x, dy), back)) in clues.into_iter().zip(backs).enumerate() {
        let turn = 0.3 * (noise(4, i as i32, 2) - 0.5);
        s = photo(s, (x, y + dy), (0.15, 0.13), turn, back);
        let at = v(x, y + dy, 0.016);
        s = match i {
            0 => dot(dot(s, at, 0.05, p::INK), at + Vec3::Z * 0.004, 0.022, back),
            1 => s
                .face(at - Vec3::Y * 0.02, 0.08, 0.06, paint(p::BRICK))
                .panel(
                    [
                        at + v(-0.055, 0.01, 0.002),
                        at + v(0.055, 0.01, 0.002),
                        at + v(0.0, 0.055, 0.002),
                        at + v(0.0, 0.055, 0.002),
                    ],
                    paint(p::ROOF_PLUM),
                ),
            3 => dot(s, at, 0.04, p::SKIN_PEACH).face(
                at - v(0.0, 0.045, 0.0),
                0.09,
                0.03,
                paint(p::MONEY),
            ),
            _ => car(s, at, 0.3, p::DOOR_RED),
        };
    }
    // Every thread ends at the car.
    let pin = |(x, dy): (f32, f32)| v(x, y + dy + 0.05, 0.034);
    let car_at = [
        (-0.3, 0.12),
        (0.3, 0.12),
        (-0.3, -0.23),
        (0.3, -0.23),
        (0.02, 0.13),
    ];
    for (from, to) in clues.into_iter().zip(car_at) {
        s = line(s, pin(from), pin(to), 0.018, p::CABLE_RED);
        s = dot(s, pin(from) + Vec3::Z * 0.004, 0.026, p::DOOR_RED);
        s = dot(s, pin(to) + Vec3::Z * 0.004, 0.026, p::MONEY);
    }
    s = line(s, pin(clues[0]), pin(clues[2]), 0.018, p::CABLE_RED);
    s = line(s, pin(clues[1]), pin(clues[3]), 0.018, p::CABLE_RED);
    wall(("evidence board", 6.0), s)
}

/// Binoculars on three legs. They look at your gate.
pub fn spyglass() -> Item {
    let mut s = Shape::new();
    let head = v(0.0, 1.12, 0.0);
    for i in 0..3 {
        let (z, x) = (i as f32 * TAU / 3.0 + FRAC_PI_2).sin_cos();
        s = s.rod(
            v(x * 0.36, 0.0, z * 0.36),
            head + v(x, 0.0, z) * 0.04,
            (0.022, 0.032),
            6,
            pole(p::WOOD_LIGHT),
        );
    }
    let mut pair = Shape::new()
        .slab(v(0.0, -0.01, -0.02), v(0.2, 0.07, 0.16), paint(p::BOOT))
        .rod(
            v(0.0, -0.12, -0.02),
            v(0.0, 0.0, -0.02),
            (0.05, 0.05),
            8,
            shiny(p::MONEY),
        );
    for x in [-0.15, 0.15] {
        let one = Shape::new()
            .turned(
                v(0.0, -0.32, 0.0),
                &[
                    (0.0, 0.0),
                    (0.065, 0.0),
                    (0.065, 0.1),
                    (0.1, 0.16),
                    (0.1, 0.34),
                ],
                10,
                paint(p::BOOT),
            )
            .turned(
                v(0.0, 0.0, 0.0),
                &[(0.1, 0.0), (0.15, 0.1), (0.15, 0.3)],
                10,
                paint(p::BOOT.shade(1.2)),
            )
            .turned(
                v(0.0, 0.22, 0.0),
                &[(0.155, 0.0), (0.158, 0.09), (0.125, 0.09), (0.12, 0.05)],
                10,
                shiny(p::MONEY),
            )
            .turned(
                v(0.0, 0.27, 0.0),
                &[(0.125, 0.0), (0.07, 0.03), (0.0, 0.04)],
                10,
                shiny(p::SKY_TOP),
            )
            .tilt(FRAC_PI_2, 0.0, 0.0);
        pair = pair.with(&one.0, v(x, 0.0, 0.0), 0.0);
        // A glint, so that they seem to look at somebody.
        pair = dot(pair, v(x - 0.045, 0.045, 0.32), 0.026, p::EYE_WHITE);
    }
    let pair = pair.tilt(-0.04, 0.0, 0.03);
    middle(
        ("binoculars", 9.0),
        s.with(&pair.0, head + Vec3::Y * 0.14, 0.0),
    )
}

/// Your ladder. Kev sleeps on it, and there is room for a friend below.
pub fn ladder_bed() -> Item {
    let metal = shiny(p::METAL.mix(p::EYE_WHITE, 0.35));
    let mut s = Shape::new();
    // Drink crates and a cool box for legs.
    for (x, y, c, turn) in [
        (-0.86, 0.0, p::WALL_CORAL, 0.06),
        (-0.84, 0.36, p::WALL_BUTTER, -0.08),
        (-0.87, 0.72, p::WALL_CORAL, 0.03),
        (0.88, 0.0, p::ROOF_SEA, -0.05),
        (0.85, 0.36, p::WALL_CORAL, 0.07),
        (0.87, 0.72, p::ROOF_SEA, -0.03),
    ] {
        let one = Shape::new()
            .soft(Vec3::ZERO, v(0.46, 0.35, 0.6), 0.035, paint(c))
            .face(v(0.0, 0.22, 0.302), 0.22, 0.07, paint(p::INK))
            .face(v(0.0, 0.08, 0.302), 0.36, 0.03, paint(c.shade(0.75)));
        s = s.with(&one.0, v(x, y, 0.0), turn);
    }
    // The mattress has got the shape of him.
    let (y, long, deep) = (1.08, 1.96, 0.66);
    let sag = |x: f32| 0.07 * (1.0 - (x / (long * 0.5)).powi(2));
    s = s
        .soft(
            v(0.0, y, -0.02),
            v(long, 0.24, deep),
            0.07,
            cloth(p::WALL_NAVY),
        )
        .bend(move |q| {
            let low = if q.y > y { sag(q.x) } else { 0.0 };
            v(q.x, q.y - low, q.z)
        })
        .with(
            &Shape::new()
                .cushion(Vec3::ZERO, v(0.26, 0.11, 0.27), cloth(p::WALL_BUTTER))
                .tilt(0.0, 0.0, -0.3)
                .0,
            v(-0.72, y + 0.34, -0.03),
            0.1,
        );
    // The ladder on its edge, longer than the bed, so nobody can miss whose it is.
    let (low, high, front) = (0.92, 1.42, deep * 0.5 + 0.06);
    for (y, tilt) in [(low, 0.02), (high, 0.03)] {
        let (a, b) = (v(-1.1, y - tilt, front), v(1.26, y + tilt, front));
        s = s.slab((a + b) * 0.5, v(2.36, 0.125, 0.05), metal);
        for x in [a, b] {
            s = s.slab(x, v(0.11, 0.15, 0.075), paint(p::DOOR_RED));
        }
    }
    for i in 0..6 {
        let x = -0.87 + 0.39 * i as f32;
        let middle = v(x, (low + high) * 0.5, front - 0.004);
        s = s.slab(middle, v(0.125, high - low, 0.04), metal);
    }
    // A beach towel to dry.
    let stripes = [p::DOOR_RED, p::EYE_WHITE];
    let towel = move |a: f32, b: f32| {
        let x = 0.12 + 0.62 * a;
        let wave = 0.018 * (a * 9.0).sin() * b;
        let over = (b * 6.0).min(1.0);
        v(
            x + 0.03 * b,
            high + 0.05 - (b - over / 6.0).max(0.0) * 0.86,
            front - 0.05 + 0.09 * over + wave,
        )
    };
    s = s
        .drape(
            (6, 5),
            move |a, b| towel(1.0 - a, b),
            move |i, _| cloth(stripes[(i % 2) as usize]),
        )
        .drape((6, 5), towel, move |i, _| {
            cloth(stripes[((i + 1) % 2) as usize])
        });
    // An air bed for the friend.
    for i in 0..4 {
        s = s.soft(
            v(0.0, 0.0, -0.24 + 0.16 * i as f32),
            v(1.24, 0.15, 0.17),
            0.06,
            shiny([p::WALL_SKY, p::CLOUD][i % 2]),
        );
    }
    wall(("ladder bed", 40.0), flush(s))
}

/// Walter's folders about your hedge, all alike, and the hedge itself in small.
pub fn hedge_files() -> Item {
    let (w, h, d) = (1.24, 0.98, 0.36);
    let case = wood(p::WALL_LILAC);
    let green = p::HEDGE.shade(1.12);
    let mut s = Shape::new()
        .slab(
            v(0.0, h * 0.5, -0.15),
            v(w, h, 0.03),
            wood(p::WALL_LILAC.shade(0.6)),
        )
        .soft(
            v(0.0, h - 0.05, 0.0),
            v(w + 0.1, 0.06, d + 0.08),
            0.02,
            case,
        );
    for x in [-1.0, 1.0] {
        s = s.slab(v(x * (w - 0.05) * 0.5, h * 0.5, 0.0), v(0.05, h, d), case);
    }
    for y in [0.05, 0.5] {
        s = s.slab(v(0.0, y, 0.0), v(w - 0.08, 0.05, d - 0.02), case);
        let n = 11;
        let one = (w - 0.12) / n as f32;
        // One block, so that the row still shows from afar.
        s = s.brick(
            v(0.0, y + 0.025, 0.0),
            v(w - 0.12, 0.35, d - 0.08),
            paint(green),
        );
        for i in 0..n {
            let x = (i as f32 + 0.5 - n as f32 * 0.5) * one;
            let z = (d - 0.08) * 0.5;
            s = s
                .face(
                    v(x, y + 0.25, z + 0.006),
                    one * 0.62,
                    0.1,
                    paint(p::EYE_WHITE),
                )
                .face(v(x, y + 0.1, z + 0.006), one * 0.32, 0.036, paint(p::INK));
            if i > 0 {
                let x = x - one * 0.5;
                s = s.face(v(x, y + 0.2, z + 0.004), 0.014, 0.35, paint(p::INK));
            }
        }
    }
    // The hedge, in a tray. What is too much is above the red string.
    let (y, z) = (h + 0.01, 0.0);
    let (long, tall, over) = (0.78, 0.46, 0.12);
    s = s
        .on(
            v(0.08, y, z),
            v(long + 0.12, 0.05, 0.3),
            wood(p::WOOD_LIGHT),
        )
        .soft(
            v(0.08, y + 0.05, z),
            v(long, tall, 0.2),
            0.03,
            leaves(p::HEDGE),
        )
        .slab(
            v(0.08, y + 0.05 + tall, z),
            v(long + 0.05, 0.026, 0.24),
            paint(p::CABLE_RED),
        )
        .soft(
            v(0.08, y + 0.06 + tall, z),
            v(long, over, 0.21),
            0.04,
            leaves(p::GRASS_TIP),
        );
    // A ruler that is taller than the hedge.
    let ruler = 0.8;
    let mut rule = Shape::new().slab(
        v(0.0, ruler * 0.5, 0.0),
        v(0.13, ruler, 0.025),
        paint(p::MONEY),
    );
    for i in 1..12 {
        let long = if i % 3 == 0 { 0.075 } else { 0.045 };
        rule = rule.face(
            v(0.065 - long * 0.5, ruler * i as f32 / 12.0, 0.016),
            long,
            0.014,
            paint(p::INK),
        );
    }
    let rule = rule.tilt(-0.03, 0.0, 0.03);
    s = s.with(&rule.0, v(-0.45, y, z + 0.1), 0.0);
    wall(("hedge files", 45.0), s)
}

/// What is on.
#[derive(Clone, Copy)]
enum Show {
    /// Your washing, in the middle of the quiz.
    Washing,
    Bars,
    Snow,
    Off,
}

/// One television, standing on `y = 0`.
fn set((w, h, d): (f32, f32, f32), case: Rgb, show: Show) -> Shape {
    let (sw, sh) = (w * 0.68, h * 0.72);
    let at = v(-w * 0.1, h * 0.5, d * 0.5 + 0.022);
    let bars = [
        p::EYE_WHITE,
        p::MONEY,
        p::SONAR,
        p::GRASS,
        p::BLOSSOM,
        p::DOOR_RED,
        p::SKY_TOP,
    ];
    let cells = match show {
        Show::Bars => (7, 1),
        Show::Snow => (6, 5),
        _ => (3, 2),
    };
    let mut s = Shape::new()
        .soft(Vec3::ZERO, v(w, h, d), 0.05, wood(case))
        .raised(
            v(at.x, at.y, d * 0.5),
            sw + 0.07,
            sh + 0.07,
            0.02,
            paint(p::INK),
        )
        .drape(
            cells,
            move |a, b| {
                let (x, y) = (2.0 * a - 1.0, 2.0 * b - 1.0);
                let round = 0.02 * (1.0 - x * x) * (1.0 - y * y);
                at + v(x * sw * 0.5, y * sh * 0.5, 0.004 + round)
            },
            move |i, j| match show {
                Show::Washing if j == 0 => glow(p::GRASS_TIP),
                Show::Washing => glow(p::WATER_LIGHT),
                Show::Bars => glow(bars[i as usize]),
                Show::Snow => glow(p::HAIR_GREY.shade(0.35 + 0.9 * noise(6, i as i32, j as i32))),
                Show::Off => shiny(p::SOOT.shade(0.7)),
            },
        );
    for y in [0.72, 0.52] {
        s = dot(s, v(w * 0.38, h * y, d * 0.5 + 0.006), h * 0.07, p::METAL);
    }
    s = s.face(
        v(w * 0.38, h * 0.25, d * 0.5 + 0.006),
        w * 0.13,
        h * 0.2,
        paint(p::INK),
    );
    if matches!(show, Show::Washing) {
        let q = |x: f32, y: f32, z: f32| at + v(x * sw, y * sh, 0.028 + z);
        let rag = |s: Shape, x: [f32; 4], y: [f32; 2], c: Rgb| {
            s.panel(
                [
                    q(x[0], y[0], 0.004),
                    q(x[1], y[0], 0.004),
                    q(x[2], y[1], 0.004),
                    q(x[3], y[1], 0.004),
                ],
                glow(c),
            )
        };
        s = line(s, q(-0.49, 0.36, 0.0), q(0.49, 0.32, 0.0), 0.014, p::INK);
        // A shirt with sleeves, trousers, and pants with dots.
        s = rag(s, [-0.38, -0.2, -0.2, -0.38], [-0.12, 0.35], p::DOOR_RED);
        s = rag(s, [-0.46, -0.39, -0.34, -0.38], [0.08, 0.35], p::DOOR_RED);
        s = rag(s, [-0.19, -0.12, -0.2, -0.24], [0.08, 0.35], p::DOOR_RED);
        s = rag(s, [-0.06, 0.02, 0.05, -0.05], [-0.34, 0.34], p::WALL_NAVY);
        s = rag(s, [0.05, 0.13, 0.12, 0.03], [-0.34, 0.34], p::WALL_NAVY);
        s = rag(s, [0.26, 0.32, 0.44, 0.2], [0.02, 0.33], p::BLOSSOM);
    }
    s
}

/// All the sets that Marcel ever bought. Your washing line is on the largest.
pub fn tv_tower() -> Item {
    let mut s = Shape::new();
    for (size, case, show, at, turn) in [
        (
            (1.12, 0.8, 0.5),
            p::WOOD_LIGHT,
            Show::Washing,
            v(0.0, 0.0, 0.0),
            0.0,
        ),
        (
            (0.58, 0.46, 0.42),
            p::DOOR_RED,
            Show::Bars,
            v(-0.27, 0.8, 0.0),
            0.08,
        ),
        (
            (0.5, 0.42, 0.4),
            p::PAPER,
            Show::Snow,
            v(0.3, 0.8, 0.0),
            -0.12,
        ),
        (
            (0.76, 0.54, 0.42),
            p::WOOD_DARK,
            Show::Bars,
            v(0.02, 1.25, -0.01),
            -0.05,
        ),
        (
            (0.4, 0.32, 0.32),
            p::WALL_BUTTER,
            Show::Off,
            v(-0.06, 1.79, 0.0),
            0.16,
        ),
    ] {
        s = s.with(&set(size, case, show).0, at, turn);
    }
    for x in [-0.3, 0.26] {
        s = s
            .rod(
                v(-0.06, 2.1, 0.0),
                v(x, 2.4, -0.02),
                (0.013, 0.009),
                4,
                shiny(p::METAL),
            )
            .ball(v(x, 2.4, -0.02), 0.025, shiny(p::DOOR_RED));
    }
    wall(("television tower", 90.0), s)
}

/// The one chair in front of it, worn flat, with crisps on its arm. It faces +Z.
pub fn worn_chair() -> Item {
    let c = p::WALL_BUTTER.mix(p::WOOD_DARK, 0.15);
    let mut s = Shape::new()
        .soft(
            v(0.0, 0.06, 0.0),
            v(0.94, 0.16, 0.84),
            0.05,
            cloth(c.shade(0.75)),
        )
        // The hollow in the seat.
        .drape(
            (5, 4),
            |a, b| {
                let (x, y) = (2.0 * a - 1.0, 2.0 * b - 1.0);
                let low = 0.13 * (1.0 - x * x) * (1.0 - y * y);
                v(x * 0.32, 0.35 - low, 0.4 - 0.66 * b)
            },
            move |_, _| cloth(c.shade(1.1)),
        )
        .soft(v(0.0, 0.2, 0.36), v(0.66, 0.15, 0.1), 0.04, cloth(c));
    // The back leans away from him, with a dent for the head.
    let back = Shape::new()
        .soft(Vec3::ZERO, v(0.92, 0.72, 0.18), 0.08, cloth(c))
        .slab(
            v(0.18, 0.36, -0.092),
            v(0.24, 0.22, 0.012),
            cloth(p::DOOR_RED),
        )
        .slab(
            v(-0.2, 0.2, -0.092),
            v(0.18, 0.16, 0.012),
            cloth(p::WALL_TEAL),
        )
        .bend(|q| {
            let dent = 0.13 * (1.0 - (q.x / 0.3).powi(2)).max(0.0);
            v(q.x, q.y - dent * f32::from(q.y > 0.6), q.z)
        })
        .tilt(-0.3, 0.0, 0.05);
    s = s.with(&back.0, v(0.0, 0.2, -0.3), 0.0);
    for (x, turn) in [(-0.43, 0.05), (0.43, -0.08)] {
        let arm = Shape::new()
            .soft(Vec3::ZERO, v(0.2, 0.4, 0.78), 0.08, cloth(c.shade(0.94)))
            .tilt(0.0, 0.0, turn);
        s = s.with(&arm.0, v(x, 0.12, 0.0), 0.0);
    }
    // A spring that got out.
    let coil: Vec<(Vec3, f32)> = (0..13)
        .map(|i| {
            let (z, x) = (i as f32 * 1.05).sin_cos();
            (
                v(0.02 + 0.05 * x, 0.83 + 0.022 * i as f32, -0.47 + 0.05 * z),
                0.009,
            )
        })
        .collect();
    s = s.pipe(&coil, 3, shiny(p::METAL));
    let bowl = v(-0.45, 0.52, 0.1);
    s = s.turned(
        bowl,
        &[(0.09, 0.0), (0.2, 0.15), (0.18, 0.15), (0.0, 0.09)],
        11,
        shiny(p::DOOR_RED),
    );
    for i in 0..9 {
        let (z, x) = (i as f32 * 2.4).sin_cos();
        let r = 0.045 * (i as f32).sqrt();
        let high = 0.2 - r * 0.45;
        s = s.brick(
            bowl + v(x * r, high - 0.05, z * r),
            v(0.075, 0.05, 0.06),
            paint(p::MONEY.shade(0.9 + 0.02 * i as f32)),
        );
    }
    middle(("worn-out chair", 18.0), s)
}

/// A heart with a round front and back.
fn heart(s: Shape, at: Vec3, r: f32, c: Rgb) -> Shape {
    let half = move |k: f32| {
        move |a: f32, b: f32| {
            let t = TAU * a * k;
            let x = t.sin().powi(3);
            let y = (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos()) / 16.0;
            let out = 1.0 - b;
            at + v(
                x * r * out,
                (y + 0.1) * r * out,
                k * 0.3 * r * (1.0 - out * out).sqrt(),
            )
        }
    };
    s.drape((16, 3), move |a, b| half(-1.0)(a, b), move |_, _| shiny(c))
        .drape((16, 3), move |a, b| half(1.0)(a, b), move |_, _| shiny(c))
}

/// The best armchair belongs to Helga. One egg, and best wishes.
pub fn helga_chair() -> Item {
    let mut s = bare_sofa(0.98, p::DOOR_RED);
    let straw = cloth(p::HAY);
    let nest = v(0.0, 0.47, 0.12);
    s = s
        .turned(
            nest,
            &[
                (0.24, 0.0),
                (0.34, 0.1),
                (0.31, 0.19),
                (0.22, 0.17),
                (0.0, 0.07),
            ],
            12,
            straw,
        )
        .turned(
            nest + v(0.0, 0.07, 0.02),
            &[
                (0.09, 0.0),
                (0.155, 0.1),
                (0.14, 0.21),
                (0.08, 0.31),
                (0.0, 0.34),
            ],
            12,
            shiny(p::EYE_WHITE),
        );
    for i in 0..14 {
        let a = i as f32 * 2.4;
        let (z, x) = a.sin_cos();
        let out = v(x, 0.0, z);
        let along = v(-z, 0.3 * (noise(5, i, 1) - 0.3), x);
        let from = nest + out * 0.31 + Vec3::Y * (0.08 + 0.09 * noise(2, i, 7));
        s = s.stick(
            from - along * 0.08,
            from + along * 0.2 + out * 0.07,
            0.018,
            0.6,
            cloth(p::HAY.shade(0.85 + 0.3 * noise(1, i, 4))),
        );
    }
    // A balloon in the shape of a heart, tied to the arm.
    let up = v(0.5, 1.66, 0.02);
    s = heart(s, up, 0.34, p::BLOSSOM).pipe(
        &[
            (v(0.4, 0.62, 0.34), 0.008),
            (v(0.5, 0.95, 0.2), 0.008),
            (up - v(0.0, 0.28, 0.0), 0.008),
        ],
        3,
        paint(p::EYE_WHITE),
    );
    // A sticking plaster on the back of the chair, where the football went next.
    for turn in [0.7, -0.7] {
        let strip = Shape::new()
            .soft(
                v(0.0, -0.13, 0.0),
                v(0.09, 0.26, 0.02),
                0.01,
                cloth(p::ROOT),
            )
            .tilt(-0.2, 0.0, turn);
        s = s.with(&strip.0, v(-0.16, 0.78, -0.045 + 0.008 * turn), 0.0);
    }
    // Your ball. It will not do it again.
    let ball = v(-0.7, 0.075, 0.27);
    s = s.blob(ball, v(0.19, 0.085, 0.19), shiny(p::EYE_WHITE));
    for (x, z) in [(0.0, 0.0), (0.12, 0.08), (-0.11, 0.09), (0.02, -0.13)] {
        s = s.blob(
            ball + v(x, 0.075 - 1.6 * (x * x + z * z), z),
            v(0.045, 0.014, 0.045),
            paint(p::INK),
        );
    }
    wall(("hen's armchair", 32.0), flush(s))
}

/// Your garden as Valentine sees it: a lawn, a pad and a helicopter. Your house is in the bin.
pub fn model_garden() -> Item {
    let (w, d, y) = (1.5, 1.08, 0.74);
    let mut s = Shape::new()
        .legs(w * 0.42, d * 0.4, y, 0.06, shiny(p::METAL_DARK))
        .soft(
            v(0.0, y - 0.03, 0.0),
            v(w, 0.07, d),
            0.025,
            paint(p::EYE_WHITE),
        )
        .on(
            v(0.0, y + 0.04, 0.0),
            v(w - 0.12, 0.04, d - 0.12),
            grit(p::GRASS),
        );
    let lawn = y + 0.08;
    // Hedge, trees and the way to the gate.
    s = s
        .on(
            v(0.0, lawn, -d * 0.5 + 0.12),
            v(w - 0.2, 0.12, 0.08),
            leaves(p::HEDGE),
        )
        .on(
            v(w * 0.5 - 0.12, lawn, 0.02),
            v(0.08, 0.12, d - 0.4),
            leaves(p::HEDGE),
        )
        .panel(
            [
                v(0.02, lawn + 0.006, d * 0.5 - 0.06),
                v(0.16, lawn + 0.006, d * 0.5 - 0.06),
                v(0.16, lawn + 0.006, 0.16),
                v(0.02, lawn + 0.006, 0.16),
            ],
            paint(p::SOIL_SAND),
        );
    for (x, z, r) in [
        (-0.6, -0.28, 0.12),
        (-0.62, 0.02, 0.09),
        (-0.56, 0.34, 0.11),
        (0.5, 0.36, 0.1),
    ] {
        s = s
            .stick(
                v(x, lawn, z),
                v(x, lawn + 0.12, z),
                0.03,
                1.0,
                pole(p::WOOD_DARK),
            )
            .ball(v(x, lawn + 0.1 + r, z), r, leaves(p::HEDGE.shade(1.2)));
    }
    // The pad, where your house stands today.
    let pad = v(0.06, lawn, -0.08);
    s = s.drum(pad, 0.36, 0.05, 18, paint(p::METAL_DARK)).turned(
        pad + Vec3::Y * 0.056,
        &[(0.31, 0.0), (0.27, 0.001)],
        18,
        paint(p::EYE_WHITE),
    );
    for (x, z, w, d) in [
        (-0.1, 0.0, 0.05, 0.3),
        (0.1, 0.0, 0.05, 0.3),
        (0.0, 0.0, 0.16, 0.05),
    ] {
        s = s.slab(pad + v(x, 0.055, z), v(w, 0.008, d), paint(p::EYE_WHITE));
    }
    // The helicopter, seen from the side.
    let red = shiny(p::DOOR_RED);
    let mut heli = Shape::new()
        .blob(v(0.0, 0.2, 0.0), v(0.21, 0.135, 0.13), red)
        .blob(
            v(-0.1, 0.22, 0.0),
            v(0.135, 0.105, 0.115),
            shiny(p::WINDOW_GLASS),
        )
        .rod(
            v(0.12, 0.24, 0.0),
            v(0.56, 0.3, 0.0),
            (0.055, 0.022),
            6,
            red,
        )
        .slab(v(0.56, 0.35, 0.0), v(0.07, 0.2, 0.025), red)
        .slab(v(0.56, 0.34, 0.03), v(0.16, 0.03, 0.012), paint(p::INK))
        .stick(
            v(0.0, 0.32, 0.0),
            v(0.0, 0.42, 0.0),
            0.035,
            1.0,
            shiny(p::METAL),
        );
    for turn in [0.35_f32, 0.35 + FRAC_PI_2] {
        let blade = Shape::new().slab(Vec3::ZERO, v(0.96, 0.02, 0.11), paint(p::INK));
        heli = heli.with(&blade.0, v(0.0, 0.42 + 0.003 * turn, 0.0), turn);
    }
    for z in [-0.11, 0.11] {
        heli = heli.stick(
            v(-0.18, 0.02, z),
            v(0.18, 0.02, z),
            0.026,
            1.0,
            paint(p::INK),
        );
        for x in [-0.09, 0.09] {
            heli = heli.stick(
                v(x, 0.02, z),
                v(x * 0.8, 0.12, z * 0.6),
                0.02,
                1.0,
                paint(p::INK),
            );
        }
    }
    s = s.with(&heli.0, pad + v(-0.02, 0.055, 0.0), -0.25);
    // The bin, with a brick cottage head first in it.
    let bin = v(-0.42, 0.0, d * 0.5 + 0.2);
    s = s.turned(
        bin,
        &[
            (0.15, 0.0),
            (0.21, 0.4),
            (0.19, 0.4),
            (0.15, 0.2),
            (0.0, 0.2),
        ],
        11,
        shiny(p::METAL),
    );
    let (a, b) = (0.17, 0.12);
    let roof = |x: f32| [v(x, 0.2, b + 0.03), v(x, 0.37, 0.0), v(x, 0.2, -b - 0.03)];
    let (l, r) = (roof(-a - 0.03), roof(a + 0.03));
    let mut home = Shape::new()
        .slab(v(0.0, 0.1, 0.0), v(2.0 * a, 0.2, 2.0 * b), paint(p::BRICK))
        .panel([l[0], r[0], r[1], l[1]], paint(p::ROOF_PLUM))
        .panel([r[2], l[2], l[1], r[1]], paint(p::ROOF_PLUM))
        .panel([l[2], l[0], l[1], l[1]], paint(p::TRIM_CREAM))
        .panel([r[0], r[2], r[1], r[1]], paint(p::TRIM_CREAM))
        .slab(v(0.09, 0.33, -0.05), v(0.07, 0.18, 0.07), paint(p::BRICK))
        .face(v(0.0, 0.07, b + 0.004), 0.07, 0.13, paint(p::DOOR_RED));
    for x in [-0.105, 0.105] {
        home = home.face(v(x, 0.11, b + 0.004), 0.06, 0.07, paint(p::WINDOW_GLOW));
    }
    let home = home.tilt(-0.35, 0.0, 0.5);
    s = s.with(&home.0, bin + v(0.03, 0.3, 0.0), 0.2);
    middle(("model garden", 35.0), s)
}

/// The mole that you let go. Ron throws darts at it every evening and has not hit it yet.
pub fn mole_portrait() -> Item {
    let (w, h, y) = (1.24, 0.94, 1.76);
    let fur = p::MOLE_FUR.mix(p::MOLE_FUR_LIGHT, 0.25);
    let pink = p::MOLE_PINK;
    // Flat round shapes, each a little nearer than the last.
    let spot = |s: Shape, x: f32, dy: f32, (rx, ry): (f32, f32), z: f32, c: Rgb| {
        let at = |i: i32| {
            let (sin, cos) = (TAU * i as f32 / 12.0).sin_cos();
            v(x + rx * cos, y + dy + ry * sin, z)
        };
        let middle = v(x, y + dy, z);
        (0..6).fold(s, |s, i| {
            s.panel([middle, at(2 * i), at(2 * i + 1), at(2 * i + 2)], paint(c))
        })
    };
    let mut s = Shape::new()
        .slab(
            v(0.0, y, -0.03),
            v(w + 0.18, h + 0.18, 0.02),
            wood(p::WOOD_DARK),
        )
        .face(v(0.0, y, -0.012), w, h, paint(p::WALL_SKY))
        .border(v(0.0, y, -0.016), (w, h), 0.11, shiny(p::MONEY));
    // His shoulders end at the frame.
    s = s.drape(
        (12, 2),
        move |a, b| {
            let x = (2.0 * a - 1.0) * 0.44;
            let top = 0.42 * (1.0 - (2.0 * a - 1.0).powi(2)).powf(0.6);
            v(x, y - h * 0.5 + b * top, 0.002)
        },
        move |_, _| paint(fur.shade(0.85)),
    );
    s = spot(s, 0.0, 0.06, (0.33, 0.33), 0.004, fur);
    s = spot(
        s,
        0.0,
        -0.13,
        (0.28, 0.2),
        0.018,
        p::MOLE_FUR_LIGHT.mix(p::TRIM_CREAM, 0.3),
    );
    s = spot(s, 0.0, -0.01, (0.2, 0.16), 0.03, pink);
    for x in [-1.0, 1.0] {
        s = spot(s, x * 0.13, 0.2, (0.075, 0.08), 0.018, p::EYE_WHITE);
        s = spot(s, x * 0.11, 0.19, (0.034, 0.04), 0.032, p::INK);
        // Two large hands on the edge of the hole, and he is waving with one.
        let (hx, hy) = if x > 0.0 {
            (0.42, 0.06)
        } else {
            (-0.38, -0.27)
        };
        s = spot(s, hx, hy, (0.18, 0.18), 0.03, pink);
        for i in 0..4 {
            let a = 0.45 * (i as f32 - 1.5) - 0.12 * x;
            let (sin, cos) = a.sin_cos();
            let from = v(hx + 0.15 * sin, y + hy + 0.15 * cos, 0.04);
            let to = v(hx + 0.28 * sin, y + hy + 0.28 * cos, 0.04);
            s = line(s, from, to, 0.06, p::CLAW);
        }
        for i in 0..2 {
            let dy = -0.05 - 0.05 * i as f32;
            s = line(
                s,
                v(x * 0.2, y + dy, 0.034),
                v(x * 0.42, y + dy * 1.6 + 0.03, 0.034),
                0.012,
                p::INK,
            );
        }
    }
    s = line(
        s,
        v(-0.1, y - 0.24, 0.026),
        v(0.11, y - 0.22, 0.026),
        0.02,
        p::INK,
    );
    // Darts: in the frame, in the wall, everywhere but in the mole.
    for (i, (x, dy)) in [
        (-0.42, 0.3),
        (0.08, 0.5),
        (0.68, -0.12),
        (-0.68, -0.05),
        (0.3, -0.52),
        (0.54, 0.34),
    ]
    .into_iter()
    .enumerate()
    {
        let i = i as i32;
        let lean = v(noise(7, i, 1) - 0.5, 0.25 + 0.3 * noise(7, i, 2), 0.0) * 0.16;
        let a = v(x, y + dy, 0.0);
        let b = a + lean + Vec3::Z * 0.32;
        let c = [p::DOOR_RED, p::WALL_TEAL][(i % 2) as usize];
        s = s
            .rod(a, a.lerp(b, 0.7), (0.014, 0.034), 5, shiny(p::METAL_DARK))
            .ball(b, 0.03, paint(c));
        for out in [Vec3::X, Vec3::Y] {
            let o = out * 0.1;
            let back = a.lerp(b, 0.72);
            s = s.sheet([back - o * 0.3, back + o * 0.3, b + o, b - o], paint(c));
        }
    }
    wall(("mole portrait", 9.0), flush(s))
}

/// And where the mole is now: below the rug, which it has come through.
pub fn molehill(c: Rgb) -> Item {
    let mut s = Shape::new()
        .turned(
            Vec3::ZERO,
            &[
                (0.56, 0.0),
                (0.46, 0.13),
                (0.3, 0.3),
                (0.15, 0.4),
                (0.0, 0.42),
            ],
            12,
            grit(p::SOIL_TOPSOIL),
        )
        .bend(|q| {
            let side = (q.x * 9.0).round() - 40.0 * (q.z * 9.0).round();
            let n = noise(6, side as i32, (q.y * 9.0).round() as i32);
            let k = 0.88 + 0.24 * n;
            v(q.x * k, q.y * (0.9 + 0.2 * n), q.z * k)
        });
    for i in 0..9 {
        let (z, x) = (i as f32 * 2.4 + 0.5).sin_cos();
        let r = 0.3 + 0.36 * noise(8, i, 2);
        let high = (0.36 - 0.6 * (r - 0.12)).max(0.03);
        s = s.ball(
            v(x * r, high, z * r),
            0.05 + 0.045 * noise(8, i, 6),
            grit(p::SOIL_MUD.mix(p::SOIL_TOPSOIL, noise(8, i, 9))),
        );
    }
    // The rug is torn and stands up around it.
    for i in 0..7 {
        let (a, b) = (TAU * i as f32 / 7.0, TAU * (i as f32 + 0.86) / 7.0);
        let ring = |a: f32, r: f32, y: f32| v(a.cos() * r, y, a.sin() * r);
        let up = 0.2 + 0.1 * noise(3, i, 3);
        s = s.sheet(
            [
                ring(b, 0.68, 0.035),
                ring(a, 0.68, 0.035),
                ring((a + b) * 0.5 - 0.05, 0.6, up),
                ring((a + b) * 0.5 + 0.05, 0.6, up),
            ],
            cloth(c),
        );
    }
    middle(("molehill", 80.0), s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_things_stay_cheap() {
        for thing in [
            secret_stove(),
            letters(),
            shoe_shelf(),
            dog_basket(),
            indoor_tent(),
            suspect_board(),
            spyglass(),
            ladder_bed(),
            hedge_files(),
            tv_tower(),
            worn_chair(),
            helga_chair(),
            model_garden(),
            mole_portrait(),
            molehill(p::DOOR_RED),
        ] {
            let (name, _) = thing.label;
            let (lo, hi) = thing.mesh.bounds().expect("it has a shape");
            let count = thing.mesh.triangle_count();
            println!("{name:18} {count:5} triangles, {:.2} to {:.2}", lo, hi);
            assert!(count <= 1_200, "{name}: {count}");
        }
    }
}
