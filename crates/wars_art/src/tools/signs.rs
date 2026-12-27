//! What stands only in the pictures for the menus: the name of the game, boards that become buttons,
//! and what Grandpa sells from. The front is +Z, where the camera is.

use super::{nail, v, wood};
use crate::house::kit::noise;
use crate::mesh::{Grain, Mesh};
use crate::palette::{self, Rgb};
use glam::{Affine3A, Quat, Vec3};

pub const RED: Rgb = Rgb::hex(0xD8452C);
pub const CREAM: Rgb = Rgb::hex(0xE6D6B2);
pub const DARK: Rgb = Rgb::hex(0x7A4A2C);
const TABLE: Rgb = Rgb::hex(0xC98B4E);

/// A plank from one point to the other, on a square of side 1 with y up.
type Stroke = [f32; 4];

/// The planks of a letter, and how wide it is for its height.
fn strokes(letter: char) -> (&'static [Stroke], f32) {
    const LEFT: Stroke = [0.0, 0.0, 0.0, 1.0];
    const RIGHT: Stroke = [1.0, 0.0, 1.0, 1.0];
    const TOP: Stroke = [0.0, 1.0, 1.0, 1.0];
    const BOTTOM: Stroke = [0.0, 0.0, 1.0, 0.0];
    match letter {
        'N' => (&[LEFT, RIGHT, [0.0, 1.0, 1.0, 0.0]], 0.95),
        'E' => (&[LEFT, TOP, [0.0, 0.5, 0.85, 0.5], BOTTOM], 0.78),
        'I' => (&[[0.5, 0.0, 0.5, 1.0]], 0.1),
        'G' => (
            &[
                LEFT,
                TOP,
                BOTTOM,
                [1.0, 0.0, 1.0, 0.5],
                [0.5, 0.5, 1.0, 0.5],
            ],
            0.9,
        ),
        'H' => (&[LEFT, RIGHT, [0.0, 0.5, 1.0, 0.5]], 0.9),
        'B' => (
            &[
                LEFT,
                [0.0, 1.0, 0.9, 1.0],
                [0.0, 0.52, 0.95, 0.52],
                BOTTOM,
                [0.88, 0.52, 0.88, 1.0],
                [1.0, 0.0, 1.0, 0.52],
            ],
            0.85,
        ),
        'O' => (&[LEFT, RIGHT, TOP, BOTTOM], 0.92),
        'R' => (
            &[
                LEFT,
                [0.0, 1.0, 0.95, 1.0],
                [0.0, 0.48, 0.95, 0.48],
                [0.95, 0.48, 0.95, 1.0],
                [0.35, 0.48, 1.0, 0.0],
            ],
            0.88,
        ),
        'W' => (
            &[
                [0.0, 1.0, 0.24, 0.0],
                [0.24, 0.0, 0.5, 0.75],
                [0.5, 0.75, 0.76, 0.0],
                [0.76, 0.0, 1.0, 1.0],
            ],
            1.35,
        ),
        'A' => (
            &[
                [0.0, 0.0, 0.5, 1.0],
                [0.5, 1.0, 1.0, 0.0],
                [0.2, 0.36, 0.8, 0.36],
            ],
            1.05,
        ),
        'S' => (
            &[
                TOP,
                [0.0, 0.52, 0.0, 1.0],
                [0.0, 0.52, 1.0, 0.52],
                [1.0, 0.0, 1.0, 0.52],
                BOTTOM,
            ],
            0.82,
        ),
        _ => (&[], 0.5),
    }
}

/// A word whose letters are `tall` metres high, on y = 0. Somebody without a ruler made it.
fn word(text: &str, tall: f32, colors: [Rgb; 3], seed: u32) -> Mesh {
    let mut m = Mesh::new();
    let (wide, deep, gap) = (tall * 0.25, tall * 0.13, tall * 0.42);
    let width = |letter| strokes(letter).1 * tall * 0.72;
    let all = text.chars().map(|letter| width(letter) + gap).sum::<f32>() - gap;
    let mut x = -all * 0.5;
    for (n, letter) in (0..).zip(text.chars()) {
        let (planks, w) = (strokes(letter).0, width(letter));
        let start = m.vertices.len();
        for (i, &[ax, ay, bx, by]) in (0..).zip(planks) {
            let chance = |k| noise(seed, n * 7 + i, k) - 0.5;
            let place = |x: f32, y: f32| v(x * w, y * (tall - wide) + wide * 0.5, 0.0);
            let (a, b) = (place(ax, ay), place(bx, by));
            let along = b - a;
            let length = along.length() + wide * (0.92 + 0.22 * chance(1));
            let color = colors[(n * 3 + i) as usize % colors.len()].shade(0.94 + 0.16 * chance(2));
            let mut plank = Mesh::new();
            let size = v(length, wide * (1.0 + 0.1 * chance(3)), deep);
            plank.block(Vec3::ZERO, size, tall * 0.022, wood(color, Grain::X));
            for end in [-1.0, 1.0] {
                for side in [-0.22, 0.22] {
                    let at = v(end * (length * 0.5 - wide * 0.45), side * wide, deep * 0.5);
                    big_nail(&mut plank, at, tall * 1.5);
                }
            }
            let turn = Quat::from_rotation_z(along.y.atan2(along.x) + 0.05 * chance(4));
            // Every other plank lies on top.
            let up = if i % 2 == 0 { 0.0 } else { deep * 0.55 };
            let middle = (a + b) * 0.5 + Vec3::Z * up;
            m.append_at(&plank, Affine3A::from_rotation_translation(turn, middle));
        }
        let lean = Quat::from_rotation_z(0.1 * (noise(seed + 1, n, 0) - 0.5));
        let up = tall * 0.1 * (noise(seed + 1, n, 1) - 0.5);
        m.transform_from(
            start,
            Affine3A::from_rotation_translation(lean, v(x, up, 0.0)),
        );
        x += w + gap;
    }
    m
}

fn big_nail(m: &mut Mesh, at: Vec3, size: f32) {
    let mut one = Mesh::new();
    nail(&mut one, Vec3::ZERO, Vec3::Z);
    m.append_at(
        &one,
        Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, at),
    );
}

/// "NEIGHBOR" in white over "WARS" in red.
pub fn name() -> Mesh {
    let white = [
        palette::WALL_WHITE,
        palette::TRIM_CREAM,
        palette::WALL_WHITE,
    ];
    let red = [RED, Rgb::hex(0xC93A26), Rgb::hex(0xE0523A)];
    let mut m = word("WARS", 1.26, red, 91);
    m.append_at(
        &word("NEIGHBOR", 0.78, white, 91),
        Affine3A::from_translation(v(0.0, 1.62, -0.2)),
    );
    m
}

/// A painted board with a nail in each corner.
pub fn board(color: Rgb) -> Mesh {
    let mut m = Mesh::new();
    m.block(Vec3::ZERO, v(3.6, 0.8, 0.16), 0.035, wood(color, Grain::X));
    for x in [-1.67, 1.67] {
        for y in [-0.26, 0.26] {
            big_nail(&mut m, v(x, y, 0.08), 2.2);
        }
    }
    m
}

/// A thick board seen from the front, with its top a little in sight.
pub fn shelf() -> Mesh {
    let mut m = Mesh::new();
    for (i, z) in [-0.3, 0.0].into_iter().enumerate() {
        let color = TABLE.shade(1.02 - 0.08 * i as f32);
        m.block(
            v(0.0, 0.0, z),
            v(16.0, 0.16, 0.29),
            0.02,
            wood(color, Grain::X),
        );
    }
    m
}
