//! The sea or a lake, with a beach along it. The land sinks below the water, so that only the shore
//! shows where they meet.

use super::ground::{Ground, ease};
use crate::house::kit::noise;
use crate::mesh::{Material, Mesh, Surface};
use crate::palette::{self as p, Rgb};
use glam::{Vec2, Vec3};

/// The surface of all water. The shader draws ripples on what shines and lies lower than the lawn.
const LEVEL: f32 = -0.2;
/// Where the open sea ends, in metres from the middle.
const HORIZON: f32 = 165.0;
/// Rows of the beach: metres into the water, and the height there.
const BEACH: [(f32, f32); 5] = [
    (-11.0, 0.08),
    (-6.5, 0.08),
    (-3.0, 0.04),
    (0.0, LEVEL),
    (2.5, -0.7),
];

pub struct Water {
    line: Vec<Vec2>,
    /// 1 if the water lies to the left of the line, as [`Vec2::perp`] points, and -1 if not.
    side: f32,
    /// The middle of a lake. The sea has none.
    middle: Option<Vec2>,
    /// Width of the beach. The sea has 1.
    wide: f32,
}

impl Water {
    /// The sea beside a coast that goes smoothly through these points.
    pub fn sea(points: &[Vec2], side: f32) -> Self {
        const STEPS: usize = 6;
        let last = points.len() - 1;
        let at = |i: usize| points[i.min(last)];
        let mut line = Vec::new();
        for i in 0..last {
            let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
            for k in 0..STEPS {
                let t = k as f32 / STEPS as f32;
                line.push(
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                        + (3.0 * b - a - 3.0 * c + d) * t * t * t),
                );
            }
        }
        line.push(points[last]);
        Self {
            line,
            side,
            middle: None,
            wide: 1.0,
        }
    }

    /// A lake with bays, `size` as half its width and depth.
    pub fn lake(middle: Vec2, size: Vec2, seed: u32) -> Self {
        const STEPS: u32 = 44;
        let start = noise(seed, 1, 91) * 6.0;
        let line = (0..=STEPS)
            .map(|i| {
                let a = (i % STEPS) as f32 / STEPS as f32 * std::f32::consts::TAU;
                let bay = 1.0 + 0.07 * (2.0 * a + start).sin() + 0.05 * (3.0 * a - start).cos();
                middle + Vec2::from_angle(a) * size * bay
            })
            .collect();
        Self {
            line,
            side: 1.0,
            middle: Some(middle),
            wide: 0.55,
        }
    }

    /// Metres from the shore. It is negative on land.
    pub fn depth(&self, at: Vec2) -> f32 {
        let mut best = (f32::MAX, 0.0);
        for (i, ends) in self.line.windows(2).enumerate() {
            let way = ends[1] - ends[0];
            let share = ((at - ends[0]).dot(way) / way.length_squared()).clamp(0.0, 1.0);
            let from = at - ends[0] - way * share;
            if from.length_squared() < best.0 {
                // At a corner both lines are as close, and one of them may have it on the wrong side.
                let out = match share {
                    0.0 => self.out(i),
                    1.0 => self.out(i + 1),
                    _ => way.perp() * self.side,
                };
                best = (from.length_squared(), out.dot(from));
            }
        }
        best.0.sqrt().copysign(best.1)
    }

    /// The point of the shore at a share of its length, and the way from there into the water.
    pub fn shore(&self, share: f32) -> (Vec2, Vec2) {
        let i = (share * (self.line.len() - 1) as f32) as usize;
        (self.line[i.min(self.line.len() - 1)], self.out(i))
    }

    fn out(&self, i: usize) -> Vec2 {
        let last = self.line.len() - 1;
        let i = i.min(last);
        // The line of a lake ends where it starts.
        let before = if i == 0 && self.middle.is_some() {
            last - 1
        } else {
            i.saturating_sub(1)
        };
        let after = if i == last && self.middle.is_some() {
            1
        } else {
            (i + 1).min(last)
        };
        (self.line[after] - self.line[before])
            .normalize_or(Vec2::X)
            .perp()
            * self.side
    }

    /// Lets the land sink below the water.
    pub fn sink(&self, at: Vec2, height: f32) -> f32 {
        let depth = self.depth(at);
        height * (1.0 - ease(-26.0, -8.0, depth)) - 1.9 * ease(-6.5, 1.5, depth / self.wide)
    }

    /// Height of the beach, or of the land where that is higher.
    pub fn beach(&self, ground: &Ground, at: Vec2) -> f32 {
        let depth = self.depth(at) / self.wide;
        let row = BEACH
            .windows(2)
            .find(|rows| depth >= rows[0].0 && depth < rows[1].0);
        let land = ground.height(at);
        row.map_or(land, |rows| {
            let share = (depth - rows[0].0) / (rows[1].0 - rows[0].0);
            land.max(rows[0].1 + (rows[1].1 - rows[0].1) * share)
        })
    }

    /// The beach in one colour, a line of `foam` along it, and the water.
    pub fn lay(&self, m: &mut Mesh, ground: &Ground, sand: Rgb, foam: bool) {
        let dry = Surface::new(sand, Material::Grit);
        let rows = BEACH.map(|(depth, height)| {
            let look = dry.color(sand.shade(1.0 - 0.28 * ease(-3.2, -0.2, depth)));
            let place = move |i: usize| {
                let q = self.line[i] + self.out(i) * depth * self.wide;
                // The edge towards the land is uneven.
                let q = if depth < -10.0 {
                    q - self.out(i) * 3.0 * noise(3, (i % (self.line.len() - 1)) as i32, 92)
                } else {
                    q
                };
                let y = if depth < -5.0 {
                    ground.above(q, height).y
                } else {
                    height
                };
                Vec3::new(q.x, y, q.y)
            };
            (place, look)
        });
        for pair in rows.windows(2) {
            self.join(m, &pair[0].0, &pair[1].0, [pair[0].1, pair[1].1]);
        }
        let shallow = p::WATER_LIGHT.mix(p::ROOF_SEA, 0.35);
        let deep = p::PIPE_WATER.mix(p::ROOF_SEA, 0.45).shade(0.72);
        let wet = |t: f32| Surface::new(shallow.mix(deep, t), Material::Shiny);
        let steps: &[(f32, f32)] = if self.middle.is_some() {
            // Shares of the way to the middle.
            &[(0.0, 0.1), (0.1, 0.5), (0.35, 1.0)]
        } else {
            &[
                (0.0, 0.0),
                (4.0, 0.3),
                (13.0, 0.75),
                (40.0, 1.0),
                (HORIZON, 1.0),
            ]
        };
        let place = |k: f32| {
            move |i: usize| {
                let from = self.line[i];
                let q = match self.middle {
                    Some(middle) => from.lerp(middle, k),
                    None => {
                        let q = from + self.out(i) * k;
                        q * (HORIZON / q.length()).min(1.0)
                    }
                };
                Vec3::new(q.x, LEVEL, q.y)
            }
        };
        for pair in steps.windows(2) {
            let looks = [wet(pair[0].1), wet(pair[1].1)];
            self.join(m, &place(pair[0].0), &place(pair[1].0), looks);
        }
        if let Some(middle) = self.middle {
            let rim = place(0.35);
            for i in 0..self.line.len() - 1 {
                let q = [rim(i), rim(i + 1), Vec3::new(middle.x, LEVEL, middle.y)];
                flat(m, q, [wet(1.0); 3]);
            }
        }
        if foam {
            let white = Surface::new(p::CLOUD, Material::Soft);
            for (from, wide, seed) in [(-0.5, 0.75, 1), (2.2, 0.35, 2)] {
                let edge = |side: f32| {
                    move |i: usize| {
                        let wave = 1.3 * noise(seed, i as i32, 93);
                        let thin = 0.4 + 0.6 * noise(seed, i as i32, 94);
                        let q = self.line[i] + self.out(i) * (from + wave + side * wide * thin);
                        Vec3::new(q.x, LEVEL + 0.12, q.y)
                    }
                };
                self.join(m, &edge(0.0), &edge(1.0), [white; 2]);
            }
        }
    }

    /// A strip between two rows of points along the shore.
    fn join(
        &self,
        m: &mut Mesh,
        a: &dyn Fn(usize) -> Vec3,
        b: &dyn Fn(usize) -> Vec3,
        [s, t]: [Surface; 2],
    ) {
        for i in 0..self.line.len() - 1 {
            flat(m, [a(i), a(i + 1), b(i + 1)], [s, s, t]);
            flat(m, [a(i), b(i + 1), b(i)], [s, t, t]);
        }
    }
}

/// A triangle that one sees from above.
fn flat(m: &mut Mesh, q: [Vec3; 3], looks: [Surface; 3]) {
    let up = (q[1] - q[0]).cross(q[2] - q[0]);
    if up.length_squared() < 1e-6 {
        return;
    }
    let way = up * up.y.signum();
    let ids = [0, 1, 2].map(|i| m.vertex(q[i], way, looks[i]));
    if up.y > 0.0 {
        m.tri(ids[0], ids[1], ids[2]);
    } else {
        m.tri(ids[0], ids[2], ids[1]);
    }
}
