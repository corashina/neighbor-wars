//! Tall houses and what stands in the streets of a town. Fronts look along +Z, like in
//! [`super::kit`].

use super::kit::{awning, clocks, crate_, cream, fine, pane, plate, tapered, v, window};
use crate::house::kit::noise;
use crate::mesh::{Grain, Material, Mesh, Surface};
use crate::palette::{self as p, Rgb};
use glam::{Affine3A, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Height of the floor with the shops, and of each floor above it.
const SHOP: f32 = 3.7;
const FLOOR: f32 = 3.0;

/// A house in a closed row. Its neighbours touch it on both sides.
pub struct Tenement {
    pub wide: f32,
    pub floors: u32,
    pub seed: u32,
    /// Share of the windows with light in them.
    pub lit: f32,
}

impl Tenement {
    pub const DEEP: f32 = 11.0;

    pub fn build(&self) -> Mesh {
        let mut m = Mesh::new();
        let n = |i: i32| noise(self.seed, i, 101);
        let of = |i: i32, count: usize| (n(i) * count as f32) as usize % count;
        let walls = [
            (p::BRICK, Material::Bricks),
            (p::WALL_BUTTER, Material::Plaster),
            (p::WALL_ROSE, Material::Plaster),
            (p::WALL_SKY, Material::Plaster),
            (p::WALL_WHITE, Material::Plaster),
            (p::WALL_CORAL, Material::Plaster),
            (p::WALL_MINT, Material::Plaster),
            (p::ROOF_BRICK, Material::Bricks),
        ];
        let accents = [
            p::HEDGE,
            p::DOOR_RED,
            p::WALL_NAVY,
            p::ROOF_PLUM,
            p::ROOF_SEA,
        ];
        let (c, material) = walls[of(1, walls.len())];
        let wall = Surface::new(c, material);
        let accent = accents[of(2, accents.len())];
        let (w, d) = (self.wide, Self::DEEP);
        let top = SHOP + FLOOR * self.floors as f32;
        let front = d * 0.5;
        crate_(&mut m, v(0.0, top * 0.5, 0.0), v(w, top, d), wall);
        // The shop, or a door between two windows.
        let shop = n(3) < 0.7;
        if shop {
            let z = front + 0.04;
            let base = Surface::new(accent, Material::Boards);
            plate(&mut m, v(0.0, SHOP * 0.5, z), w - 0.3, SHOP, base);
            let half = w * 0.5 - 0.7;
            for s in [-1.0f32, 1.0] {
                let wide = half - 0.8;
                let at = v(s * (0.8 + wide * 0.5), 1.6, z + 0.04);
                plate(&mut m, at, wide, 2.1, pane(n(4) < 0.85));
                fine(&mut m, |m| {
                    plate(m, at + Vec3::Z * 0.03, 0.08, 2.1, cream());
                });
            }
            plate(&mut m, v(0.0, 1.3, z + 0.04), 1.2, 2.5, pane(true));
            awning(&mut m, [-half, half], 2.75, z, accent);
            let sign = Surface::paint(p::TRIM_CREAM);
            crate_(&mut m, v(0.0, SHOP + 0.05, z), v(w - 0.8, 0.5, 0.2), sign);
            fine(&mut m, |m| {
                let ink = Surface::paint(accent);
                for i in 0..5 {
                    let x = (i as f32 - 2.0) * 0.55;
                    let long = 0.28 + 0.16 * n(30 + i);
                    plate(m, v(x, SHOP + 0.05, z + 0.12), long, 0.24, ink);
                }
            });
        } else {
            let stone = Surface::new(p::PATH_STONE, Material::Stone);
            plate(&mut m, v(0.0, 0.45, front + 0.03), w, 0.9, stone);
            plate(&mut m, v(0.0, 1.4, front + 0.05), 1.7, 2.8, cream());
            let door = Surface::new(accent, Material::Boards);
            plate(&mut m, v(0.0, 1.3, front + 0.08), 1.3, 2.5, door);
            for s in [-1.0f32, 1.0] {
                let at = v(s * (w * 0.25 + 0.4), 2.0, front);
                window(&mut m, at, (1.5, 1.6), None, n(5) < self.lit);
            }
        }
        let columns = (w / 2.6).round() as i32;
        let shutters = (n(6) < 0.35).then_some(accent);
        let bays = n(7) < 0.4;
        for f in 0..self.floors as i32 {
            for i in 0..columns {
                let x = (i as f32 + 0.5 - columns as f32 * 0.5) * (w - 1.0) / columns as f32;
                let at = v(x, SHOP + FLOOR * (f as f32 + 0.52), front);
                let lit = n(40 + f * 7 + i) < self.lit;
                window(&mut m, at, (1.05, 1.65), shutters, lit);
                // Balconies in the middle.
                if bays && f > 0 && (i == columns / 2) {
                    let floor = at - Vec3::Y * 1.05;
                    let stone = Surface::new(p::CONCRETE, Material::Grit);
                    crate_(&mut m, floor + Vec3::Z * 0.55, v(1.9, 0.14, 1.1), stone);
                    let iron = Surface::paint(p::METAL_DARK);
                    let rail = floor + v(0.0, 0.45, 1.05);
                    plate(&mut m, rail + Vec3::Y * 0.4, 1.9, 0.08, iron);
                    fine(&mut m, |m| {
                        for k in -3..=3 {
                            plate(m, rail + Vec3::X * (k as f32 * 0.29), 0.05, 0.8, iron);
                        }
                    });
                }
            }
            if f == 0 || f + 1 == self.floors as i32 {
                let at = v(0.0, SHOP + FLOOR * f as f32 + 0.12, front + 0.07);
                plate(&mut m, at, w, 0.22, cream());
            }
        }
        self.roof(&mut m, top, of(8, 3));
        m
    }

    fn roof(&self, m: &mut Mesh, top: f32, kind: usize) {
        let (w, d) = (self.wide, Self::DEEP);
        let front = d * 0.5;
        crate_(m, v(0.0, top + 0.15, 0.1), v(w, 0.5, d + 0.7), cream());
        let slate = [p::ROOF_SLATE, p::ROOF_PLUM, p::ROOF_BRICK][kind];
        let tiles = Surface::new(slate, Material::Tiles);
        if kind == 2 {
            // Flat, with a tank for water on it.
            let wood = Surface::wood(p::WOOD_DARK, Grain::Y);
            let at = v(w * 0.2, top + 0.4, -1.0);
            for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
                crate_(m, at + v(x, 0.7, z), v(0.14, 1.4, 0.14), wood);
            }
            m.lathe(at + Vec3::Y * 1.4, &[(1.2, 0.0), (1.2, 2.0)], 8, wood);
            m.lathe(at + Vec3::Y * 3.4, &[(1.35, 0.0), (0.0, 0.9)], 8, tiles);
        } else {
            let high = 2.7;
            tapered(
                m,
                v(0.0, top + 0.4 + high * 0.5, 0.0),
                v(w, high, d),
                0.72,
                tiles,
            );
            // The row stays closed at the front.
            let count = (w / 4.0).round() as i32;
            for i in 0..count {
                let x = (i as f32 + 0.5 - count as f32 * 0.5) * (w * 0.8) / count as f32;
                let at = v(x, top + 1.35, front - 0.8);
                crate_(m, at, v(1.5, 1.8, 1.6), cream());
                let lit = noise(self.seed, 80 + i, 101) < self.lit;
                window(m, at + Vec3::Z * 0.8, (0.8, 1.1), None, lit);
                crate_(m, at + v(0.0, 1.0, 0.1), v(1.8, 0.24, 1.9), tiles);
            }
        }
        let brick = Surface::new(p::BRICK, Material::Bricks);
        crate_(m, v(-w * 0.36, top + 2.4, -1.5), v(0.8, 4.2, 1.5), brick);
    }

    /// Where smoke comes out.
    pub fn smoke_from(&self) -> Vec3 {
        v(
            -self.wide * 0.36,
            SHOP + FLOOR * self.floors as f32 + 4.7,
            -1.5,
        )
    }
}

/// A tall block far away: a box with rows of windows.
pub fn block(size: Vec3, seed: u32, lit: f32) -> Mesh {
    let mut m = Mesh::new();
    let n = |i: i32| noise(seed, i, 102);
    let colors = [
        p::WALL_SKY.mix(p::METAL, 0.4),
        p::BRICK,
        p::PLASTER,
        p::WALL_ROSE.mix(p::CONCRETE, 0.3),
        p::ROOF_SLATE.mix(p::METAL, 0.4),
    ];
    let c = colors[(n(1) * 5.0) as usize % 5];
    let wall = Surface::new(c, Material::Plaster);
    crate_(&mut m, v(0.0, size.y * 0.5, 0.0), size, wall);
    let (columns, rows) = ((size.x / 2.8) as i32, (size.y / 3.3) as i32 - 1);
    for y in 0..rows {
        let up = 3.6 + y as f32 * 3.3;
        for x in 0..columns {
            let across = (x as f32 + 0.5 - columns as f32 * 0.5) * (size.x - 1.0) / columns as f32;
            let at = v(across, up, size.z * 0.5 + 0.06);
            plate(&mut m, at, 1.5, 1.7, pane(n(10 + y * 9 + x) < lit));
        }
        // One long window on the sides.
        for s in [1.0f32, -1.0] {
            let mut side = Mesh::new();
            let at = v(0.0, up, size.x * 0.5 + 0.06);
            plate(&mut side, at, size.z * 0.75, 1.5, pane(false));
            m.append_at(&side, Affine3A::from_rotation_y(s * FRAC_PI_2));
        }
    }
    let top = size.y;
    crate_(
        &mut m,
        v(0.0, top + 0.2, 0.0),
        v(size.x + 0.5, 0.5, size.z + 0.5),
        cream(),
    );
    if n(2) < 0.5 {
        let iron = Surface::paint(p::METAL_DARK);
        crate_(
            &mut m,
            v(size.x * 0.2, top + 2.8, 0.0),
            v(0.2, 5.0, 0.2),
            iron,
        );
    } else {
        let grey = Surface::new(p::CONCRETE, Material::Grit);
        let at = v(-size.x * 0.15, top + 1.3, 0.0);
        crate_(&mut m, at, v(size.x * 0.4, 2.0, size.z * 0.4), grey);
    }
    m
}

/// The town hall, with a clock on a tower over its door.
pub fn town_hall(dark: f32) -> Mesh {
    let mut m = Mesh::new();
    let wall = Surface::new(p::WALL_BUTTER, Material::Plaster);
    let copper = Surface::new(p::ROOF_SEA, Material::Tiles);
    let stone = Surface::new(p::PATH_STONE, Material::Stone);
    let lit = dark > 0.4;
    let (w, h, d) = (24.0, 9.5, 11.0);
    crate_(&mut m, v(0.0, 0.5, 0.0), v(w + 0.6, 1.0, d + 0.6), stone);
    crate_(&mut m, v(0.0, h * 0.5, 0.0), v(w, h, d), wall);
    crate_(
        &mut m,
        v(0.0, h + 0.2, 0.0),
        v(w + 1.0, 0.5, d + 1.0),
        cream(),
    );
    tapered(
        &mut m,
        v(0.0, h + 2.1, 0.0),
        v(w + 0.6, 3.4, d + 0.6),
        0.6,
        copper,
    );
    let front = d * 0.5;
    for i in 0..8 {
        let x = (i as f32 - 3.5) * 2.9;
        // The tower stands before the middle.
        if x.abs() < 3.0 {
            continue;
        }
        window(&mut m, v(x, 3.1, front), (1.3, 2.6), None, lit);
        window(&mut m, v(x, 7.0, front), (1.3, 2.0), None, lit);
        plate(&mut m, v(x - 1.45, 5.0, front + 0.12), 0.4, 8.2, cream());
    }
    let z = front - 0.6;
    crate_(&mut m, v(0.0, 10.0, z), v(5.6, 20.0, 5.6), wall);
    for y in [9.6, 15.6, 20.1] {
        crate_(&mut m, v(0.0, y, z), v(6.2, 0.5, 6.2), cream());
    }
    let mut top = Mesh::new();
    clocks(&mut top, 17.9, 2.85);
    m.append_at(&top, Affine3A::from_translation(v(0.0, 0.0, z)));
    tapered(&mut m, v(0.0, 21.6, z), v(5.8, 2.6, 5.8), 0.6, copper);
    let glow = Surface::new(
        p::WINDOW_GLOW,
        if lit { Material::Glow } else { Material::Shiny },
    );
    crate_(&mut m, v(0.0, 23.7, z), v(2.6, 1.8, 2.6), glow);
    for (x, k) in [(-1.35, -1.35), (1.35, -1.35), (-1.35, 1.35), (1.35, 1.35)] {
        crate_(&mut m, v(x, 23.7, z + k), v(0.35, 1.9, 0.35), cream());
    }
    tapered(&mut m, v(0.0, 26.6, z), v(3.6, 4.0, 3.6), 0.03, copper);
    // The door, with steps and a balcony over it.
    let face = z + 2.8;
    plate(&mut m, v(0.0, 2.6, face + 0.04), 3.0, 4.2, cream());
    let wood = Surface::new(p::DOOR_RED, Material::Boards);
    plate(&mut m, v(0.0, 2.4, face + 0.08), 2.4, 3.8, wood);
    window(&mut m, v(0.0, 7.4, face), (1.6, 2.4), None, true);
    window(&mut m, v(0.0, 12.6, face), (1.4, 2.4), None, lit);
    crate_(&mut m, v(0.0, 5.4, face + 0.7), v(4.2, 0.3, 1.5), cream());
    for (i, long) in [(0, 2.4), (1, 1.6), (2, 0.8)] {
        let y = 0.17 + 0.33 * i as f32;
        crate_(
            &mut m,
            v(0.0, y, face + long * 0.5),
            v(6.0 - i as f32 * 0.6, 0.34, long),
            stone,
        );
    }
    m
}

/// A tram of two wagons that drives along +Z.
pub fn tram(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let paint = Surface::paint(c);
    for i in 0..2 {
        let z = -(i as f32) * 7.6;
        crate_(
            &mut m,
            v(0.0, 0.45, z),
            v(1.9, 0.6, 6.4),
            Surface::paint(p::CABLE_BLACK),
        );
        crate_(&mut m, v(0.0, 1.15, z), v(2.2, 1.1, 7.2), paint);
        crate_(&mut m, v(0.0, 2.2, z), v(2.1, 1.1, 7.0), cream());
        crate_(&mut m, v(0.0, 2.9, z), v(2.3, 0.3, 7.2), paint);
        for s in [1.0f32, -1.0] {
            let mut side = Mesh::new();
            for k in 0..4 {
                let at = v((k as f32 - 1.5) * 1.7, 2.2, 1.07);
                plate(&mut side, at, 1.35, 0.85, pane(true));
            }
            m.append_at(
                &side,
                Affine3A::from_rotation_translation(
                    glam::Quat::from_rotation_y(s * FRAC_PI_2),
                    v(0.0, 0.0, z),
                ),
            );
        }
    }
    plate(&mut m, v(0.0, 2.2, 3.52), 1.7, 0.9, pane(true));
    let light = Surface::new(p::WINDOW_GLOW, Material::Glow);
    for x in [-0.7, 0.7] {
        plate(&mut m, v(x, 0.95, 3.62), 0.3, 0.3, light);
    }
    m
}

/// A round pillar for posters.
pub fn poster_pillar(seed: u32) -> Mesh {
    let mut m = Mesh::new();
    let green = Surface::paint(p::HEDGE);
    m.lathe(
        Vec3::ZERO,
        &[(0.75, 0.0), (0.75, 0.4), (0.62, 0.5), (0.62, 2.6)],
        8,
        Surface::paint(p::TRIM_CREAM),
    );
    m.lathe(
        v(0.0, 2.6, 0.0),
        &[(0.85, 0.0), (0.7, 0.35), (0.0, 1.0)],
        8,
        green,
    );
    let colors = [
        p::DOOR_RED,
        p::MONEY,
        p::WALL_TEAL,
        p::WALL_NAVY,
        p::BLOSSOM,
    ];
    for i in 0..5u32 {
        let mut one = Mesh::new();
        let look = Surface::paint(colors[(seed + i) as usize % 5]);
        plate(&mut one, v(0.0, 1.5, 0.64), 0.55, 1.2, look);
        m.append_at(&one, Affine3A::from_rotation_y(i as f32 / 5.0 * TAU));
    }
    m
}

/// A round fountain with two basins.
pub fn fountain() -> Mesh {
    let mut m = Mesh::new();
    let stone = Surface::new(p::PATH_STONE.mix(p::CONCRETE, 0.4), Material::Stone);
    let water = Surface::new(p::WATER_LIGHT, Material::Shiny);
    let rim = [(3.4, 0.0), (3.4, 0.8), (3.0, 0.8), (3.0, 0.5)];
    m.lathe(Vec3::ZERO, &rim, 14, stone);
    m.lathe(v(0.0, 0.6, 0.0), &[(3.0, 0.0), (0.0, 0.01)], 14, water);
    m.lathe(
        Vec3::ZERO,
        &[
            (0.6, 0.5),
            (0.35, 1.0),
            (0.35, 1.9),
            (1.3, 2.3),
            (1.3, 2.45),
            (0.0, 2.45),
        ],
        10,
        stone,
    );
    m.lathe(v(0.0, 2.5, 0.0), &[(1.15, 0.0), (0.0, 0.01)], 10, water);
    m.lathe(
        v(0.0, 2.45, 0.0),
        &[(0.25, 0.0), (0.12, 0.9), (0.0, 1.6)],
        6,
        water,
    );
    m
}

/// Traffic lights on a post.
pub fn traffic_light() -> Mesh {
    let mut m = Mesh::new();
    let iron = Surface::paint(p::METAL_DARK.shade(0.8));
    crate_(&mut m, v(0.0, 1.7, 0.0), v(0.16, 3.4, 0.16), iron);
    crate_(&mut m, v(0.0, 3.2, 0.1), v(0.5, 1.35, 0.4), iron);
    for (i, c) in [p::ALERT, p::MONEY, p::GRASS_TIP].into_iter().enumerate() {
        let look = if i == 2 {
            Surface::new(c, Material::Glow)
        } else {
            Surface::paint(c.shade(0.5))
        };
        plate(
            &mut m,
            v(0.0, 3.62 - 0.42 * i as f32, 0.31),
            0.28,
            0.28,
            look,
        );
    }
    m
}
