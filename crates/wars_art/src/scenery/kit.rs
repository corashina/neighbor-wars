//! Buildings, cars and other things that people made, for a look from afar. Fronts look along +Z,
//! and each thing stands on the origin.

use crate::house::kit::noise;
use crate::mesh::{Grain, Material, Mesh, Surface};
use crate::palette::{self as p, Rgb};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

pub const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn cream() -> Surface {
    Surface::paint(p::TRIM_CREAM)
}

/// Marks what `add` adds as so small that only fast PCs draw it, see [`super::Set::put`].
pub fn fine(m: &mut Mesh, add: impl FnOnce(&mut Mesh)) {
    let first = m.vertices.len();
    add(m);
    for v in &mut m.vertices[first..] {
        v.info[3] = FINE;
    }
}

/// The mark of [`fine`]. It is the second joint of a vertex, which nothing in the scenery has.
pub const FINE: u8 = 1;

/// A sharp box without a bottom.
pub fn crate_(m: &mut Mesh, center: Vec3, size: Vec3, s: Surface) {
    tapered(m, center, size, 1.0, s);
}

/// The same with another width and depth at the top.
pub fn tapered(m: &mut Mesh, center: Vec3, size: Vec3, top: f32, s: Surface) {
    let h = size * 0.5;
    let ring = |y: f32, k: f32| {
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .map(|(x, z)| center + v(x * h.x * k, y, z * h.z * k))
    };
    let (low, high) = (ring(-h.y, 1.0), ring(h.y, top));
    for i in 0..4 {
        let j = (i + 1) % 4;
        m.panel([low[j], low[i], high[i], high[j]], s);
    }
    m.panel([high[0], high[3], high[2], high[1]], s);
}

/// A flat plate that one sees from the front. `at` is its middle.
pub fn plate(m: &mut Mesh, at: Vec3, w: f32, h: f32, s: Surface) {
    let q = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    m.panel(q.map(|(x, y)| at + v(x * w, y * h, 0.0)), s);
}

/// Lights that people leave on.
pub fn pane(lit: bool) -> Surface {
    if lit {
        Surface::new(p::WINDOW_GLOW, Material::Glow)
    } else {
        Surface::new(p::WINDOW_GLASS.shade(0.8), Material::Shiny)
    }
}

/// A window on a wall that looks along +Z.
pub fn window(m: &mut Mesh, at: Vec3, size: (f32, f32), shutters: Option<Rgb>, lit: bool) {
    let (w, h) = size;
    plate(m, at + Vec3::Z * 0.05, w + 0.24, h + 0.24, cream());
    plate(m, at + Vec3::Z * 0.08, w, h, pane(lit));
    fine(m, |m| {
        plate(m, at + Vec3::Z * 0.10, 0.06, h, cream());
        plate(m, at + Vec3::Z * 0.10, w, 0.06, cream());
        let sill = at + v(0.0, -h * 0.5 - 0.12, 0.12);
        plate(m, sill + Vec3::Z * 0.1, w + 0.4, 0.12, cream());
        let (x, y) = (w * 0.5 + 0.2, 0.06);
        m.panel(
            [v(-x, y, 0.1), v(x, y, 0.1), v(x, y, -0.1), v(-x, y, -0.1)].map(|q| q + sill),
            cream(),
        );
    });
    if let Some(c) = shutters {
        for s in [-1.0, 1.0] {
            plate(
                m,
                at + v(s * (w * 0.5 + 0.36), 0.0, 0.07),
                0.42,
                h + 0.16,
                Surface::paint(c),
            );
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roof {
    /// The ridge runs along the front.
    Long,
    /// The front has the gable.
    Gable,
    /// Slopes to all four sides.
    Hip,
    Flat,
}

/// A house beyond the fence.
#[derive(Clone, Copy, Debug)]
pub struct House {
    pub wide: f32,
    pub deep: f32,
    pub floors: u32,
    pub roof: Roof,
    pub wall: (Rgb, Material),
    pub tiles: Rgb,
    pub door: Rgb,
    pub shutters: Option<Rgb>,
    /// A roof on posts in front of the door.
    pub porch: bool,
    /// A garage on the left (-1) or on the right (1), or none.
    pub garage: f32,
    pub dormers: u32,
    pub chimney: bool,
    /// Share of the windows with light in them.
    pub lit: f32,
    pub seed: u32,
}

const FLOOR: f32 = 2.75;

impl House {
    /// Another house for each seed. `tall` is 1 in a village and more in a town.
    pub fn any(seed: u32, tall: f32, dark: f32) -> Self {
        let n = |i: i32| noise(seed, i, 71);
        let of = |i: i32, count: usize| (n(i) * count as f32) as usize % count;
        let walls = [
            (p::WALL_BUTTER, Material::Boards),
            (p::WALL_CORAL, Material::Plaster),
            (p::WALL_LILAC, Material::Boards),
            (p::WALL_MINT, Material::Boards),
            (p::WALL_WHITE, Material::Plaster),
            (p::WALL_SKY, Material::Boards),
            (p::BRICK, Material::Bricks),
            (p::WALL_HONEY, Material::Plaster),
            (p::WALL_ROSE, Material::Bricks),
            (p::WALL_TEAL, Material::Boards),
        ];
        let tiles = [
            p::ROOF_PLUM,
            p::ROOF_BRICK,
            p::ROOF_SLATE,
            p::ROOF_MOSS,
            p::ROOF_SEA,
        ];
        let doors = [p::DOOR_RED, p::WALL_NAVY, p::HEDGE, p::WALL_BUTTER];
        let shutters = [
            Some(p::HEDGE),
            Some(p::WALL_NAVY),
            Some(p::ROOF_PLUM),
            None,
            None,
        ];
        let floors = 1
            + u32::from(n(1) > 0.35)
            + u32::from(tall > 1.5)
            + u32::from(tall > 1.5 && n(2) > 0.5);
        let roof = [Roof::Long, Roof::Gable, Roof::Hip, Roof::Long][of(3, 4)];
        Self {
            wide: 6.4 + 3.2 * n(4) * if roof == Roof::Gable { 0.4 } else { 1.0 },
            deep: 5.6 + 1.6 * n(5),
            floors,
            roof,
            wall: walls[of(6, walls.len())],
            tiles: tiles[of(7, tiles.len())],
            door: doors[of(8, doors.len())],
            shutters: shutters[of(9, shutters.len())],
            porch: n(10) > 0.45,
            garage: if tall > 1.5 || n(11) < 0.5 {
                0.0
            } else {
                (n(12) - 0.5).signum()
            },
            dormers: if roof == Roof::Long && n(13) > 0.4 {
                1 + of(14, 2) as u32
            } else {
                0
            },
            chimney: n(15) > 0.2,
            lit: 0.12 + 0.55 * dark,
            seed,
        }
    }

    fn eaves(&self) -> f32 {
        0.35 + FLOOR * self.floors as f32
    }

    fn rise(&self) -> f32 {
        let k = 0.8 + 0.4 * noise(self.seed, 20, 71);
        match self.roof {
            Roof::Long => self.deep * 0.46 * k,
            Roof::Gable => self.wide * 0.50 * k,
            Roof::Hip => self.deep * 0.40 * k,
            Roof::Flat => 0.0,
        }
    }

    /// Where the chimney ends, for smoke.
    pub fn smoke_from(&self) -> Vec3 {
        v(self.wide * 0.27, self.eaves() + self.rise() + 1.35, -0.3)
    }

    fn lights(&self, i: i32) -> bool {
        noise(self.seed, i, 72) < self.lit
    }

    /// `near` adds what one only sees up to about 40 m away.
    pub fn build(&self, near: bool) -> Mesh {
        let mut m = Mesh::new();
        let (w, d, h) = (self.wide * 0.5, self.deep * 0.5, self.eaves());
        let wall = Surface::new(self.wall.0, self.wall.1);
        let stone = Surface::new(p::PATH_STONE.shade(0.8), Material::Stone);
        // Walls lean out a little, like on the houses of the fight.
        crate_(
            &mut m,
            v(0.0, 0.1, 0.0),
            v(self.wide + 0.2, 0.7, self.deep + 0.2),
            stone,
        );
        tapered(
            &mut m,
            v(0.0, h * 0.5, 0.0),
            v(self.wide, h, self.deep),
            1.045,
            wall,
        );
        self.roof(&mut m, wall, near);
        self.front(&mut m, near);
        if near {
            self.sides(&mut m);
        }
        if self.garage != 0.0 {
            self.garage(&mut m);
        }
        // Crooked, like all houses here.
        let lean = (noise(self.seed, 21, 71) - 0.5) * 0.07;
        m.bend_from(0, |q| {
            q + v(
                q.y * lean,
                0.03 * q.x * lean.signum() * (q.y / h).min(1.0),
                0.0,
            )
        });
        debug_assert!(w > 0.0 && d > 0.0);
        m
    }

    fn roof(&self, m: &mut Mesh, wall: Surface, near: bool) {
        let (w, d, h, up) = (
            self.wide * 0.52,
            self.deep * 0.52,
            self.eaves(),
            self.rise(),
        );
        let tiles = Surface::new(self.tiles, Material::Tiles);
        let edge = cream();
        let (over, thick) = (0.55, 0.26);
        // A plate that is seen from above, with its lower edge first.
        let plate = |m: &mut Mesh, q: [Vec3; 4]| {
            m.panel(q, tiles);
            let low = q.map(|a| a - Vec3::Y * thick);
            m.panel([low[0], low[1], q[1], q[0]], edge);
            fine(m, |m| {
                for i in [1usize, 3] {
                    let j = (i + 1) % 4;
                    m.panel([low[i], low[j], q[j], q[i]], edge);
                }
                m.panel([low[1], low[0], low[3], low[2]], edge);
            });
        };
        let gable = |m: &mut Mesh, q: [Vec3; 3]| {
            let n = (q[1] - q[0]).cross(q[2] - q[0]);
            let ids = q.map(|a| m.vertex(a, n, wall));
            m.tri(ids[0], ids[1], ids[2]);
        };
        let sag = up * over / d.max(0.1);
        match self.roof {
            Roof::Long => {
                for s in [1.0f32, -1.0] {
                    let q = |x: f32, y: f32, z: f32| v(x * s, y, z * s);
                    plate(
                        m,
                        [
                            q(-w - over, h - sag, d + over),
                            q(w + over, h - sag, d + over),
                            q(w + over * 0.6, h + up, 0.0),
                            q(-w - over * 0.6, h + up, 0.0),
                        ],
                    );
                    gable(
                        m,
                        [
                            q(w, h - 0.05, d),
                            q(w, h - 0.05, -d),
                            q(w, h + up - 0.1, 0.0),
                        ],
                    );
                }
            }
            Roof::Gable => {
                let sag = up * over / w;
                for s in [1.0f32, -1.0] {
                    let q = |x: f32, y: f32, z: f32| v(x * s, y, -z * s);
                    plate(
                        m,
                        [
                            q(w + over, h - sag, d + over),
                            q(w + over, h - sag, -d - over),
                            q(0.0, h + up, -d - over * 0.7),
                            q(0.0, h + up, d + over * 0.7),
                        ]
                        .map(|a| v(a.x, a.y, -a.z)),
                    );
                    let q = |x: f32, y: f32| v(x * s, y, d * s);
                    gable(m, [q(-w, h - 0.05), q(w, h - 0.05), q(0.0, h + up - 0.1)]);
                }
                window(
                    m,
                    v(0.0, h + up * 0.34, d),
                    (0.7, 0.8),
                    None,
                    self.lights(40),
                );
            }
            Roof::Hip => {
                let top = (w - d * 0.8).max(0.3);
                for s in [1.0f32, -1.0] {
                    let q = |x: f32, y: f32, z: f32| v(x * s, y, z * s);
                    let low = h - sag;
                    plate(
                        m,
                        [
                            q(-w - over, low, d + over),
                            q(w + over, low, d + over),
                            q(top, h + up, 0.0),
                            q(-top, h + up, 0.0),
                        ],
                    );
                    plate(
                        m,
                        [
                            q(w + over, low, d + over),
                            q(w + over, low, -d - over),
                            q(top, h + up, 0.0),
                            q(top, h + up, 0.0),
                        ],
                    );
                }
            }
            Roof::Flat => {
                crate_(
                    m,
                    v(0.0, h + 0.15, 0.0),
                    v(2.0 * w + 0.5, 0.45, 2.0 * d + 0.5),
                    edge,
                );
                let top = [v(-w, 0.0, d), v(w, 0.0, d), v(w, 0.0, -d), v(-w, 0.0, -d)];
                m.panel(top.map(|q| q + Vec3::Y * (h + 0.39)), tiles);
            }
        }
        let brick = Surface::new(p::BRICK.shade(0.92), Material::Bricks);
        if self.chimney && self.roof != Roof::Flat {
            let at = self.smoke_from();
            crate_(m, at - Vec3::Y * 1.25, v(0.75, 2.3, 0.75), brick);
            fine(m, |m| {
                crate_(m, at - Vec3::Y * 0.1, v(0.95, 0.2, 0.95), cream())
            });
        }
        for i in 0..if near { self.dormers } else { 0 } {
            let x = (i as f32 + 0.5 - self.dormers as f32 * 0.5) * w * 0.9 - w * 0.12;
            let (z, y) = (d * 0.62, h + up * 0.36);
            crate_(m, v(x, y, z - 0.6), v(1.35, 1.5, 1.5), wall);
            window(
                m,
                v(x, y + 0.05, z + 0.15),
                (0.7, 0.8),
                None,
                self.lights(50 + i as i32),
            );
            for s in [1.0f32, -1.0] {
                let q = [
                    v(x + s * 0.95, y + 0.55, z + 0.35),
                    v(x + s * 0.95, y + 0.55, z - 1.5),
                    v(x, y + 1.35, z - 1.9),
                    v(x, y + 1.35, z + 0.35),
                ];
                m.panel(if s > 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, tiles);
            }
            let q = [
                v(x - 0.67, y + 0.72, z + 0.15),
                v(x + 0.67, y + 0.72, z + 0.15),
                v(x, y + 1.3, z + 0.15),
            ];
            gable(m, q);
        }
    }

    fn front(&self, m: &mut Mesh, near: bool) {
        let (w, d) = (self.wide * 0.5, self.deep * 0.5);
        let across = if self.wide > 7.6 { 4 } else { 3 };
        let door = (noise(self.seed, 22, 71) * across as f32) as i32;
        for floor in 0..self.floors as i32 {
            let y = 0.35 + FLOOR * (floor as f32 + 0.55);
            // The front leans out with the wall.
            let z = d * (1.0 + 0.045 * y / self.eaves());
            for i in 0..across {
                let x = ((i as f32 + 0.5) / across as f32 - 0.5) * 2.0 * w * 0.94;
                if floor == 0 && i == door {
                    self.door(m, v(x, 0.35, z), near);
                } else if near || i % 2 == 0 || floor > 0 {
                    let lit = self.lights(floor * 10 + i);
                    window(m, v(x, y, z), (0.95, 1.25), self.shutters, lit);
                }
            }
        }
    }

    fn door(&self, m: &mut Mesh, at: Vec3, near: bool) {
        plate(m, at + v(0.0, 1.1, 0.05), 1.35, 2.3, cream());
        plate(
            m,
            at + v(0.0, 1.05, 0.09),
            1.05,
            2.1,
            Surface::paint(self.door),
        );
        plate(m, at + v(0.0, 1.62, 0.11), 0.6, 0.5, pane(self.lights(60)));
        let stone = Surface::new(p::PATH_STONE, Material::Grit);
        let tiles = Surface::new(self.tiles, Material::Tiles);
        if !self.porch {
            crate_(m, at + v(0.0, -0.15, 0.5), v(1.7, 0.3, 1.0), stone);
            let q = [
                v(-0.95, 2.45, 0.85),
                v(0.95, 2.45, 0.85),
                v(0.95, 2.85, 0.0),
                v(-0.95, 2.85, 0.0),
            ];
            m.panel(q.map(|a| at + a), tiles);
            plate(m, at + v(0.0, 2.39, 0.85), 1.9, 0.14, cream());
            return;
        }
        let half = 1.7;
        crate_(
            m,
            at + v(0.0, -0.15, 0.95),
            v(2.0 * half, 0.32, 1.9),
            Surface::new(p::WOOD_LIGHT, Material::Boards),
        );
        for x in [-half + 0.12, half - 0.12] {
            crate_(m, at + v(x, 1.3, 1.75), v(0.17, 2.6, 0.17), cream());
        }
        let q = [
            v(-half - 0.2, 2.5, 2.1),
            v(half + 0.2, 2.5, 2.1),
            v(half + 0.2, 3.1, 0.0),
            v(-half - 0.2, 3.1, 0.0),
        ];
        m.panel(q.map(|a| at + a), tiles);
        plate(m, at + v(0.0, 2.42, 2.1), 2.0 * half + 0.4, 0.17, cream());
        if near {
            fine(m, |m| {
                for (s, y) in [(-1.0, 0.75), (1.0, 0.75), (-1.0, 0.4), (1.0, 0.4)] {
                    let rail = at + v(s * (half * 0.5 + 0.3), y, 1.76);
                    plate(m, rail, half - 0.75, 0.1, cream());
                }
            });
        }
    }

    /// Two windows on each narrow side and floor.
    fn sides(&self, m: &mut Mesh) {
        for s in [1.0f32, -1.0] {
            let mut side = Mesh::new();
            for floor in 0..self.floors as i32 {
                let y = 0.35 + FLOOR * (floor as f32 + 0.55);
                let out = self.wide * 0.5 * (1.0 + 0.045 * y / self.eaves());
                for x in [-0.24, 0.24] {
                    let lit = self.lights(70 + floor * 4 + (x * 4.0) as i32 + s as i32);
                    window(&mut side, v(x * self.deep, y, out), (0.85, 1.15), None, lit);
                }
            }
            m.append_at(&side, Affine3A::from_rotation_y(FRAC_PI_2 * s));
        }
    }

    fn garage(&self, m: &mut Mesh) {
        let x = self.garage * (self.wide * 0.5 + 1.75);
        let wall = Surface::new(self.wall.0.shade(0.94), self.wall.1);
        crate_(m, v(x, 1.35, 0.4), v(3.5, 2.7, self.deep * 0.8), wall);
        let z = 0.4 + self.deep * 0.4;
        plate(m, v(x, 1.15, z + 0.03), 2.8, 2.3, cream());
        plate(
            m,
            v(x, 1.1, z + 0.06),
            2.5,
            2.15,
            Surface::new(self.door.mix(p::TRIM_CREAM, 0.35), Material::Boards),
        );
        let (a, b) = (x - 1.95, x + 1.95);
        let tiles = Surface::new(self.tiles, Material::Tiles);
        let back = 0.4 - self.deep * 0.4;
        m.panel(
            [
                v(a, 2.65, z + 0.45),
                v(b, 2.65, z + 0.45),
                v(b, 3.15, back),
                v(a, 3.15, back),
            ],
            tiles,
        );
        plate(m, v(x, 2.6, z + 0.45), 3.9, 0.2, cream());
    }
}

/// A striped awning over a shop, from `from` to `to` along X. It comes out of the wall at `z`.
pub fn awning(m: &mut Mesh, [from, to]: [f32; 2], y: f32, z: f32, c: Rgb) {
    let count = ((to - from) / 0.925).round().max(1.0);
    let at = |i: f32| from + (to - from) * i / count;
    for i in 0..count as usize {
        let (a, b) = (at(i as f32), at(i as f32 + 1.0));
        let look = Surface::new([c, p::TRIM_CREAM][i % 2], Material::Cloth);
        for (low, high, back) in [(0.0, 0.65, z), (-0.25, 0.0, z + 1.5)] {
            let q = [
                v(a, y + low, z + 1.5),
                v(b, y + low, z + 1.5),
                v(b, y + high, back),
                v(a, y + high, back),
            ];
            m.panel(q, look);
        }
    }
}

/// A shop with an awning, a large window and a sign.
pub fn shop(seed: u32, dark: f32) -> Mesh {
    let mut h = House::any(seed, 1.0, dark);
    (h.floors, h.garage, h.porch, h.wide) = (2, 0.0, false, 8.2);
    h.wall = (
        [p::WALL_NAVY, p::WALL_TEAL, p::WALL_BARN, p::WALL_WHITE][seed as usize % 4],
        Material::Boards,
    );
    let mut m = h.build(true);
    let z = h.deep * 0.5 + 0.15;
    plate(&mut m, v(0.0, 1.5, z), 7.4, 2.7, cream());
    plate(&mut m, v(-1.3, 1.55, z + 0.03), 4.2, 2.0, pane(true));
    plate(
        &mut m,
        v(2.3, 1.35, z + 0.03),
        1.3,
        2.4,
        Surface::paint(h.door),
    );
    plate(&mut m, v(2.3, 1.75, z + 0.05), 0.8, 1.1, pane(true));
    awning(&mut m, [-3.7, 3.7], 2.55, z, h.door);
    crate_(
        &mut m,
        v(0.0, 3.6, z),
        v(4.6, 0.7, 0.2),
        Surface::paint(h.door),
    );
    plate(
        &mut m,
        v(0.0, 3.6, z + 0.12),
        4.2,
        0.42,
        Surface::paint(p::MONEY),
    );
    m
}

/// A village church. The tower stands at its front.
pub fn church(dark: f32) -> Mesh {
    let mut m = Mesh::new();
    let wall = Surface::new(p::WALL_WHITE, Material::Plaster);
    let slate = Surface::new(p::ROOF_SLATE, Material::Tiles);
    crate_(&mut m, v(0.0, 2.8, -7.0), v(7.0, 5.6, 12.0), wall);
    for s in [1.0f32, -1.0] {
        let q = [
            v(s * 4.1, 5.2, -0.8),
            v(s * 4.1, 5.2, -13.4),
            v(0.0, 9.4, -13.4),
            v(0.0, 9.4, -0.8),
        ];
        m.panel(if s > 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, slate);
        let glass = pane(dark > 0.4);
        for z in [-3.5, -7.0, -10.5] {
            let x = s * 3.53;
            let q = [
                v(x, 1.7, z + 0.5 * s),
                v(x, 1.7, z - 0.5 * s),
                v(x, 4.3, z - 0.5 * s),
                v(x, 4.3, z + 0.5 * s),
            ];
            m.panel(q, glass);
        }
    }
    crate_(&mut m, v(0.0, 6.5, 0.0), v(4.2, 13.0, 4.2), wall);
    crate_(&mut m, v(0.0, 13.1, 0.0), v(4.8, 0.4, 4.8), cream());
    tapered(&mut m, v(0.0, 17.2, 0.0), v(4.4, 7.8, 4.4), 0.02, slate);
    clocks(&mut m, 10.6, 2.13);
    for i in 0..4 {
        let mut face = Mesh::new();
        plate(&mut face, v(0.0, 7.8, 2.12), 0.8, 1.8, pane(dark > 0.4));
        m.append_at(&face, Affine3A::from_rotation_y(i as f32 * FRAC_PI_2));
    }
    plate(
        &mut m,
        v(0.0, 1.5, 2.13),
        1.9,
        3.0,
        Surface::new(p::WOOD_DARK, Material::Boards),
    );
    m
}

/// A clock on each side of a tower, at the height `y` and `out` metres from its middle.
pub fn clocks(m: &mut Mesh, y: f32, out: f32) {
    for i in 0..4 {
        let mut face = Mesh::new();
        let look = Surface::paint(p::TRIM_CREAM);
        face.lathe(Vec3::ZERO, &[(1.05, 0.0), (0.0, 0.03)], 10, look);
        let turn = Quat::from_rotation_x(FRAC_PI_2);
        let place = Affine3A::from_rotation_translation(turn, v(0.0, y, out));
        face.transform_from(0, place);
        let hand = Surface::paint(p::INK);
        let z = out + 0.07;
        plate(&mut face, v(0.0, y + 0.35, z), 0.12, 0.8, hand);
        plate(&mut face, v(0.25, y, z), 0.6, 0.12, hand);
        m.append_at(&face, Affine3A::from_rotation_y(i as f32 * FRAC_PI_2));
    }
}

/// A large barn with a rounded roof, and a silo beside it if `silo`.
pub fn barn(c: Rgb, silo: bool) -> Mesh {
    let mut m = Mesh::new();
    let wall = Surface::new(c, Material::Boards);
    let roof = Surface::new(p::ROOF_SLATE, Material::Tiles);
    let (w, d, h) = (4.6, 6.5, 4.2);
    crate_(&mut m, v(0.0, h * 0.5, 0.0), v(w * 2.0, h, d * 2.0), wall);
    let line = [(w + 0.5, h - 0.4), (w * 0.62, h + 2.6), (0.0, h + 3.9)];
    for s in [1.0f32, -1.0] {
        for k in 0..2 {
            let ((x0, y0), (x1, y1)) = (line[k], line[k + 1]);
            let q = [
                v(s * x0, y0, d + 0.4),
                v(s * x0, y0, -d - 0.4),
                v(s * x1, y1, -d - 0.4),
                v(s * x1, y1, d + 0.4),
            ];
            m.panel(if s > 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, roof);
        }
        let z = d * s;
        let q = [
            v(-w * s, h, z),
            v(w * s, h, z),
            v(w * 0.62 * s, h + 2.5, z),
            v(-w * 0.62 * s, h + 2.5, z),
        ];
        m.panel(q, wall);
        let ids = [q[3], q[2], v(0.0, h + 3.7, z)].map(|a| m.vertex(a, Vec3::Z * s, wall));
        m.tri(ids[0], ids[1], ids[2]);
    }
    plate(&mut m, v(0.0, 1.8, d + 0.04), 4.0, 3.6, cream());
    for s in [-1.0f32, 1.0] {
        plate(
            &mut m,
            v(s * 0.93, 1.75, d + 0.07),
            1.7,
            3.3,
            Surface::new(c.shade(0.85), Material::Boards),
        );
        for turn in [0.95f32, -0.95] {
            let along = v(turn.sin() * 0.5, turn.cos(), 0.0) * 1.75;
            let wide = v(along.y, -along.x, 0.0).normalize() * 0.1;
            let o = v(s * 0.93, 1.75, d + 0.10);
            m.panel(
                [
                    o - along + wide,
                    o + along + wide,
                    o + along - wide,
                    o - along - wide,
                ]
                .map(|a| v(a.x, a.y, a.z)),
                cream(),
            );
            m.panel(
                [
                    o - along - wide,
                    o + along - wide,
                    o + along + wide,
                    o - along + wide,
                ],
                cream(),
            );
        }
    }
    window(&mut m, v(0.0, h + 1.5, d), (1.2, 1.2), None, false);
    if silo {
        let metal = Surface::new(p::METAL, Material::Shiny);
        let at = v(w + 2.6, 0.0, -2.0);
        m.lathe(at, &[(1.8, 0.0), (1.8, 9.0)], 10, metal);
        m.lathe(
            at,
            &[(1.95, 9.0), (1.5, 10.3), (0.0, 11.0)],
            10,
            Surface::paint(p::DOOR_RED),
        );
    }
    m
}

/// A windmill without its sails, and where they turn. The sails are [`sails`].
pub const HUB: Vec3 = v(0.0, 10.2, 2.35);

pub fn windmill() -> Mesh {
    let mut m = Mesh::new();
    let wall = Surface::new(p::WALL_WHITE, Material::Plaster);
    m.lathe(
        Vec3::ZERO,
        &[(3.4, 0.0), (2.75, 4.0), (2.05, 9.0)],
        10,
        wall,
    );
    m.lathe(
        Vec3::ZERO,
        &[(3.55, 0.0), (3.3, 1.0), (0.0, 1.0)],
        10,
        Surface::new(p::PATH_STONE, Material::Stone),
    );
    m.lathe(
        v(0.0, 9.0, 0.0),
        &[(2.5, -0.1), (2.2, 1.4), (1.1, 2.6), (0.0, 3.0)],
        10,
        Surface::new(p::ROOF_PLUM, Material::Tiles),
    );
    plate(
        &mut m,
        v(0.0, 1.5, 3.3),
        1.4,
        2.6,
        Surface::new(p::DOOR_RED, Material::Boards),
    );
    window(&mut m, v(0.0, 5.0, 2.62), (0.8, 1.0), None, true);
    window(&mut m, v(0.0, 7.6, 2.24), (0.7, 0.8), None, false);
    m.beam(
        v(0.0, 10.2, 0.5),
        HUB,
        (0.5, 0.5),
        1.0,
        0.05,
        Surface::wood(p::WOOD_DARK, Grain::Z),
    );
    m
}

pub fn sails() -> Mesh {
    let mut m = Mesh::new();
    let (wood, cloth) = (
        Surface::wood(p::WOOD_DARK, Grain::Y),
        Surface::new(p::TRIM_CREAM, Material::Cloth),
    );
    for i in 0..4 {
        let mut one = Mesh::new();
        plate(&mut one, v(0.0, 3.4, 0.12), 0.24, 6.8, wood);
        plate(&mut one, v(0.72, 4.1, 0.06), 1.2, 5.0, cloth);
        for y in [1.7, 2.9, 4.1, 5.3, 6.5] {
            plate(&mut one, v(0.7, y, 0.1), 1.3, 0.12, wood);
        }
        // One sees them from behind too.
        let mut back = one.clone();
        back.transform_from(0, Affine3A::from_scale(v(1.0, 1.0, -1.0)));
        one.append(&back);
        m.append_at(&one, Affine3A::from_rotation_z(i as f32 * FRAC_PI_2));
    }
    crate_(&mut m, v(0.0, 0.0, 0.1), v(0.7, 0.7, 0.4), wood);
    m
}

/// A parked or moving car that looks along +Z.
pub fn car(seed: u32, dark: f32) -> Mesh {
    let mut m = Mesh::new();
    let c = [
        p::DOOR_RED,
        p::WALL_TEAL,
        p::WALL_BUTTER,
        p::WALL_SKY,
        p::WALL_WHITE,
        p::ROOF_PLUM,
        p::WALL_MINT,
    ][seed as usize % 7];
    let paint = Surface::new(c, Material::Shiny);
    let van = seed.is_multiple_of(4);
    let (long, high) = if van { (4.6, 1.15) } else { (4.0, 0.72) };
    m.hexa(
        crate::mesh::box_corners(v(-0.88, 0.34, -long * 0.5), v(0.88, 0.98, long * 0.5)),
        0.16,
        paint,
    );
    let (z0, z1) = if van { (-2.15, 1.2) } else { (-1.35, 0.75) };
    let slope = if van { 0.35 } else { 0.55 };
    let mut cabin = crate::mesh::box_corners(v(-0.8, 0.9, z0), v(0.8, 0.95 + high, z1));
    for (i, q) in cabin.iter_mut().enumerate() {
        if i & 2 != 0 {
            q.x *= 0.86;
            q.z += if i & 4 != 0 {
                -slope
            } else {
                slope * if van { 0.2 } else { 0.7 }
            };
        }
    }
    m.hexa(
        cabin,
        0.1,
        if van {
            paint
        } else {
            paint.color(c.mix(p::TRIM_CREAM, 0.5))
        },
    );
    let glass = Surface::new(p::WINDOW_GLASS.shade(0.55), Material::Shiny);
    // A pane lies a little outside of the four corners of its side of the cabin.
    let mut side = |[a, b, d, e]: [usize; 4], out: Vec3| {
        let q = [a, b, d, e].map(|i| cabin[i]);
        let middle = (q[0] + q[1] + q[2] + q[3]) / 4.0;
        m.panel(
            q.map(|a| middle + (a - middle) * v(0.82, 0.72, 0.82) + out * 0.03),
            glass,
        );
    };
    side([4, 5, 7, 6], Vec3::Z);
    side([1, 0, 2, 3], -Vec3::Z);
    side([5, 1, 3, 7], Vec3::X);
    side([0, 4, 6, 2], -Vec3::X);
    let light = if dark > 0.4 {
        Material::Glow
    } else {
        Material::Shiny
    };
    for x in [-0.58, 0.58] {
        plate(
            &mut m,
            v(x, 0.7, long * 0.5 + 0.015),
            0.34,
            0.24,
            Surface::new(p::WINDOW_GLOW, light),
        );
        let q = [(-0.16, -0.1), (-0.16, 0.1), (0.16, 0.1), (0.16, -0.1)];
        m.panel(
            q.map(|(a, b)| v(x + a, 0.72 + b, -long * 0.5 - 0.015)),
            Surface::new(p::DOOR_RED, light),
        );
    }
    let tyre = Surface::paint(p::CABLE_BLACK);
    for (x, z) in [(1.0f32, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let mut wheel = Mesh::new();
        wheel.lathe(
            Vec3::ZERO,
            &[(0.36, -0.2), (0.36, 0.0), (0.0, 0.02)],
            6,
            tyre,
        );
        let metal = Surface::new(p::METAL, Material::Shiny);
        fine(&mut wheel, |wheel| {
            wheel.lathe(Vec3::Y * 0.02, &[(0.2, 0.0), (0.0, 0.04)], 7, metal);
        });
        let turn = Quat::from_rotation_z(-FRAC_PI_2 * x);
        m.append_at(
            &wheel,
            Affine3A::from_rotation_translation(turn, v(0.92 * x, 0.36, z * long * 0.31)),
        );
    }
    m
}

/// A small train of an engine and `wagons` wagons that drives along +Z.
pub fn train(wagons: u32) -> Mesh {
    let mut m = Mesh::new();
    let colors = [p::DOOR_RED, p::WALL_BUTTER, p::WALL_TEAL, p::WALL_NAVY];
    for i in 0..=wagons {
        let z = -(i as f32) * 8.4;
        let paint = Surface::paint(if i == 0 {
            p::DOOR_RED
        } else {
            colors[1 + (i as usize - 1) % 3]
        });
        crate_(&mut m, v(0.0, 1.9, z), v(2.5, 2.4, 7.8), paint);
        crate_(
            &mut m,
            v(0.0, 3.2, z),
            v(2.7, 0.25, 8.0),
            Surface::paint(p::METAL_DARK),
        );
        crate_(
            &mut m,
            v(0.0, 0.6, z),
            v(2.0, 0.6, 6.6),
            Surface::paint(p::CABLE_BLACK),
        );
        for s in [1.0f32, -1.0] {
            for k in 0..4 {
                let (x, z) = (1.27 * s, z + (k as f32 - 1.5) * 1.8);
                let q = [
                    v(x, 1.7, z + 0.6 * s),
                    v(x, 1.7, z - 0.6 * s),
                    v(x, 2.7, z - 0.6 * s),
                    v(x, 2.7, z + 0.6 * s),
                ];
                m.panel(q, pane(true));
            }
        }
    }
    m
}

/// A street lamp, lit at night. Its arm points along +Z.
pub fn lamp(dark: f32) -> Mesh {
    let mut m = Mesh::new();
    let iron = Surface::paint(p::METAL_DARK.shade(0.8));
    fine(&mut m, |m| {
        tapered(m, v(0.0, 0.35, 0.0), v(0.4, 0.7, 0.4), 0.6, iron);
    });
    tapered(&mut m, v(0.0, 2.35, 0.0), v(0.16, 4.7, 0.16), 0.7, iron);
    crate_(&mut m, v(0.0, 4.65, 0.4), v(0.1, 0.1, 0.9), iron);
    let glow = Surface::new(
        p::WINDOW_GLOW,
        if dark > 0.4 {
            Material::Glow
        } else {
            Material::Shiny
        },
    );
    tapered(&mut m, v(0.0, 4.2, 0.8), v(0.3, 0.5, 0.3), 1.5, glow);
    tapered(&mut m, v(0.0, 4.6, 0.8), v(0.62, 0.3, 0.62), 0.3, iron);
    m
}

/// A stretch of fence along X. With `pickets` it is a picket fence, else it has two rails.
pub fn fence(long: f32, pickets: bool, c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    let look = Surface::wood(c, Grain::Y);
    let posts = (long / if pickets { 0.34 } else { 3.2 }).round().max(1.0) as i32;
    for i in 0..=posts {
        let x = long * (i as f32 / posts as f32 - 0.5);
        if pickets {
            let h = 0.95 + 0.06 * noise(5, i, 3);
            let picket = |m: &mut Mesh, s: f32| {
                let q = [(-0.09, 0.0), (0.09, 0.0), (0.09, h), (-0.09, h)];
                m.panel(q.map(|(a, y)| v(x + a * s, y, 0.03 * s)), look);
            };
            // Slow PCs draw every other one, and only its front.
            if i % 2 == 0 {
                picket(&mut m, 1.0);
            } else {
                fine(&mut m, |m| picket(m, 1.0));
            }
            fine(&mut m, |m| picket(m, -1.0));
        } else {
            crate_(&mut m, v(x, 0.55, 0.0), v(0.16, 1.2, 0.16), look);
        }
    }
    let rail = Surface::wood(c.shade(0.92), Grain::X);
    for y in if pickets { [0.3, 0.75] } else { [0.45, 0.9] } {
        for s in [1.0f32, -1.0] {
            let (x, z) = (long * 0.5 * s, 0.06 * s);
            m.panel(
                [
                    v(-x, y - 0.06, z),
                    v(x, y - 0.06, z),
                    v(x, y + 0.06, z),
                    v(-x, y + 0.06, z),
                ],
                rail,
            );
        }
    }
    m
}

/// A bale of hay that lies on its side.
pub fn bale() -> Mesh {
    let mut m = Mesh::new();
    let hay = Surface::new(p::HAY, Material::Fur);
    m.lathe(
        Vec3::ZERO,
        &[
            (0.0, -0.66),
            (0.72, -0.62),
            (0.8, -0.5),
            (0.8, 0.5),
            (0.72, 0.62),
            (0.0, 0.66),
        ],
        8,
        hay,
    );
    m.transform_from(
        0,
        Affine3A::from_rotation_translation(Quat::from_rotation_z(FRAC_PI_2), Vec3::Y * 0.76),
    );
    m
}

/// A letter box at the pavement.
pub fn letter_box(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    crate_(
        &mut m,
        v(0.0, 0.5, 0.0),
        v(0.12, 1.0, 0.12),
        Surface::wood(p::WOOD_LIGHT, Grain::Y),
    );
    crate_(
        &mut m,
        v(0.0, 1.15, 0.05),
        v(0.34, 0.34, 0.62),
        Surface::paint(c),
    );
    m
}

/// A dustbin with a lid.
pub fn bin(c: Rgb) -> Mesh {
    let mut m = Mesh::new();
    tapered(
        &mut m,
        v(0.0, 0.5, 0.0),
        v(0.52, 1.0, 0.56),
        1.18,
        Surface::paint(c),
    );
    crate_(
        &mut m,
        v(0.0, 1.05, 0.02),
        v(0.68, 0.12, 0.74),
        Surface::paint(c.shade(0.7)),
    );
    m
}

/// Logs on a heap, with their ends to the front.
pub fn logs() -> Mesh {
    let mut m = Mesh::new();
    let bark = Surface::wood(p::WOOD_DARK, Grain::Z);
    for (x, y) in [
        (-0.62, 0.3),
        (0.0, 0.3),
        (0.62, 0.3),
        (-0.31, 0.83),
        (0.31, 0.83),
        (0.0, 1.35),
    ] {
        let mut log = Mesh::new();
        log.lathe(Vec3::ZERO, &[(0.3, -1.6), (0.3, 1.6)], 7, bark);
        log.lathe(
            v(0.0, 1.6, 0.0),
            &[(0.3, 0.0), (0.0, 0.01)],
            7,
            Surface::wood(p::WOOD_LIGHT, Grain::Z),
        );
        m.append_at(
            &log,
            Affine3A::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), v(x, y, 0.0)),
        );
    }
    m
}

/// A signpost with arrows.
pub fn signpost() -> Mesh {
    let mut m = Mesh::new();
    crate_(
        &mut m,
        v(0.0, 1.2, 0.0),
        v(0.16, 2.4, 0.16),
        Surface::wood(p::WOOD_DARK, Grain::Y),
    );
    for (y, x, c) in [(2.05, 0.35, p::WALL_BUTTER), (1.6, -0.35, p::WALL_CORAL)] {
        crate_(
            &mut m,
            v(x, y, 0.06),
            v(1.2, 0.34, 0.1),
            Surface::wood(c, Grain::X),
        );
    }
    m
}

/// A garden swing for children.
pub fn swing() -> Mesh {
    let mut m = Mesh::new();
    let wood = Surface::wood(p::DOOR_RED, Grain::Y);
    for x in [-1.6, 1.6] {
        for z in [-0.8, 0.8] {
            m.beam(v(x, 0.0, z), v(x, 2.5, 0.0), (0.14, 0.14), 1.0, 0.02, wood);
        }
    }
    crate_(&mut m, v(0.0, 2.5, 0.0), v(3.4, 0.16, 0.16), wood);
    for x in [-0.7, 0.7] {
        for k in [-0.24, 0.24] {
            crate_(
                &mut m,
                v(x + k, 1.5, 0.0),
                v(0.04, 2.0, 0.04),
                Surface::paint(p::METAL_DARK),
            );
        }
        crate_(
            &mut m,
            v(x, 0.5, 0.0),
            v(0.6, 0.08, 0.3),
            Surface::paint(p::WALL_BUTTER),
        );
    }
    m
}
