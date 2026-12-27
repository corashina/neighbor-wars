//! The land itself, with roads, tracks and fields on it.

use super::Around;
use super::water::Water;
use crate::house::kit::noise;
use crate::mesh::{Material, Mesh, Surface};
use crate::palette::Rgb;
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Metres from the middle to the edge of the land.
pub const EDGE: f32 = 108.0;
/// Slices beside and behind the plot, so that each corner of the plot is a corner of the land.
const SLICES: [u32; 2] = [18, 10];
/// Shares of the way from the fence to the edge.
const RINGS: [f32; 12] = [
    0.0, 0.05, 0.11, 0.18, 0.26, 0.35, 0.45, 0.56, 0.68, 0.80, 0.91, 1.0,
];

pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Waves of about `size` metres between 0 and 1, without a visible repeat.
pub fn waves(p: Vec2, size: f32) -> f32 {
    let q = p / size * TAU * 0.5;
    let a = (q.x + 1.7 * (q.y * 0.6 + 0.4).sin()).sin();
    let b = (q.y * 1.1 + 1.3 * (q.x * 0.7 + 2.1).sin()).sin();
    0.5 + 0.25 * (a + b)
}

/// Heights and colours of the land.
pub struct Ground {
    pub half: Vec2,
    pub near: Rgb,
    pub far: Rgb,
    /// The land stays level up to the first distance from the middle, and is `rise` metres higher
    /// at the second one.
    pub slope: [f32; 2],
    pub rise: f32,
    /// Height of small waves.
    pub bumps: f32,
    /// The land sinks below it.
    pub water: Option<Water>,
}

impl Ground {
    pub fn flat(around: &Around) -> Self {
        Self {
            half: around.half,
            near: around.land.near,
            far: around.land.far,
            slope: [60.0, 95.0],
            rise: 0.0,
            bumps: 0.0,
            water: None,
        }
    }

    /// Metres outside of the fence.
    pub fn outside(&self, at: Vec2) -> f32 {
        (at.abs() - self.half).max(Vec2::ZERO).length()
    }

    /// Height of the land as it is drawn.
    pub fn height(&self, at: Vec2) -> f32 {
        let first = self.slice(at);
        let row = |r: usize| [0, 1].map(|i| self.corner(first + i, RINGS[r]));
        // The first row that lies farther away.
        let r = (1..RINGS.len() - 1)
            .find(|&r| {
                let [a, b] = row(r);
                (b - a).perp_dot(at - a) > 0.0
            })
            .unwrap_or(RINGS.len() - 1);
        let ([a, b], [d, c]) = (row(r - 1), row(r));
        // The same two triangles as in [`Self::lay`].
        let other = if (c - a).perp_dot(at - a) > 0.0 { b } else { d };
        let area = (other - a).perp_dot(c - a);
        let to_c = (other - a).perp_dot(at - a) / area;
        let to_other = (at - a).perp_dot(c - a) / area;
        let low = self.wave(a);
        low + (self.wave(c) - low) * to_c + (self.wave(other) - low) * to_other
    }

    /// The angle of a corner of the plot.
    fn turn(&self) -> f32 {
        self.half.y.atan2(self.half.x)
    }

    /// The slice that a place is in.
    fn slice(&self, at: Vec2) -> u32 {
        let corner = self.turn();
        let turn = (at.y.atan2(at.x) + corner).rem_euclid(TAU);
        let half = turn % PI;
        let [beside, behind] = SLICES;
        let place = if half < corner * 2.0 {
            half / (corner * 2.0) * beside as f32
        } else {
            beside as f32 + (half - corner * 2.0) / (PI - corner * 2.0) * behind as f32
        };
        let before = if turn < PI { 0 } else { beside + behind };
        before + place as u32
    }

    /// The corner of the land at the start of a slice, at a share of the way to the edge.
    fn corner(&self, slice: u32, share: f32) -> Vec2 {
        let corner = self.turn();
        let [beside, behind] = SLICES;
        let (round, i) = (slice / (beside + behind), slice % (beside + behind));
        let a = if i < beside {
            corner * (2.0 * i as f32 / beside as f32 - 1.0)
        } else {
            corner + (PI - corner * 2.0) * (i - beside) as f32 / behind as f32
        };
        let way = Vec2::from_angle(a + PI * round as f32);
        let fence = (self.half / way.abs().max(Vec2::splat(1e-4))).min_element();
        way * (fence + (EDGE - fence) * share)
    }

    /// Height of the land before it is cut into triangles.
    fn wave(&self, at: Vec2) -> f32 {
        let r = at.length();
        let uneven = waves(at + 31.0, 46.0);
        let hills = self.rise * (0.45 + 0.75 * uneven) * ease(self.slope[0], self.slope[1], r);
        let bumps = self.bumps * (waves(at, 17.0) - 0.4) * ease(9.0, 22.0, self.outside(at));
        // The edge of the world hides behind the last hills.
        let land = hills * (1.0 - 1.5 * ease(EDGE * 0.92, EDGE, r)) + bumps;
        self.water
            .as_ref()
            .map_or(land, |water| water.sink(at, land))
    }

    pub fn normal(&self, at: Vec2) -> Vec3 {
        let h = |x: f32, z: f32| self.wave(at + Vec2::new(x, z));
        Vec3::new(h(-0.5, 0.0) - h(0.5, 0.0), 1.0, h(0.0, -0.5) - h(0.0, 0.5))
    }

    pub fn color(&self, at: Vec2) -> Rgb {
        let away = ease(6.0, 80.0, self.outside(at));
        let field = waves(at + 90.0, 23.0);
        self.near
            .mix(self.far, 0.10 + 0.45 * away)
            .shade(0.90 + 0.2 * field)
    }

    pub fn surface(&self, c: Rgb) -> Surface {
        let green = self.near.1 > self.near.0;
        Surface::new(
            c,
            if green {
                Material::Grass
            } else {
                Material::Soft
            },
        )
    }

    /// Everything from the fence to the edge. `paint` may change the colour of a place.
    pub fn lay(&self, m: &mut Mesh, paint: &dyn Fn(Vec2, Rgb) -> Rgb) {
        let (base, first) = (m.vertices.len() as u32, m.indices.len());
        for t in RINGS {
            // The soil of the plot ends a little before the fence line, so the land begins below it.
            let (inside, down) = if t == 0.0 { (0.3, 0.05) } else { (0.0, 0.0) };
            for i in 0..=2 * (SLICES[0] + SLICES[1]) {
                let p = self.corner(i, t);
                let color = paint(p, self.color(p));
                let p = p - p.signum() * inside;
                m.vertex(
                    Vec3::new(p.x, self.wave(p) - down, p.y),
                    Vec3::Y,
                    self.surface(color),
                );
            }
        }
        let w = 2 * (SLICES[0] + SLICES[1]) + 1;
        for r in 0..RINGS.len() as u32 - 1 {
            for i in 0..w - 1 {
                let a = base + r * w + i;
                m.quad(a, a + 1, a + w + 1, a + w);
            }
        }
        // The light suits the triangles, which are large where the land is steep.
        let count = m.vertices.len() - base as usize;
        let mut sums = vec![Vec3::ZERO; count];
        for t in m.indices[first..].chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize].position());
            let face = (b - a).cross(c - a).normalize_or(Vec3::Y);
            for i in t {
                sums[(i - base) as usize] += face;
            }
        }
        let w = w as usize;
        for (i, v) in m.vertices[base as usize..].iter_mut().enumerate() {
            // Each row ends where it began.
            let other = match i % w {
                0 => sums[i + w - 1],
                k if k == w - 1 => sums[i + 1 - w],
                _ => Vec3::ZERO,
            };
            v.set_normal(sums[i] + other);
        }
    }

    /// A place a little above the land. Far away it is more, because corners lie far apart there.
    pub fn above(&self, at: Vec2, lift: f32) -> Vec3 {
        let r = at.length();
        let more = 0.18 * ease(24.0, 45.0, r) + 0.30 * ease(55.0, 90.0, r);
        Vec3::new(at.x, self.height(at) + lift + more, at.y)
    }

    /// A strip along a line, `wide` metres, `lift` metres above the ground.
    pub fn strip(&self, m: &mut Mesh, way: &[Vec2], wide: f32, lift: f32, s: Surface) {
        let base = m.vertices.len() as u32;
        for (i, p) in way.iter().enumerate() {
            let next = way[(i + 1).min(way.len() - 1)];
            let along = (next - way[i.saturating_sub(1)]).normalize_or(Vec2::Y);
            for k in [-0.5, 0.5] {
                let q = *p + along.perp() * (wide * k);
                m.vertex(self.above(q, lift), self.normal(q), s);
            }
        }
        for i in 0..way.len() as u32 - 1 {
            let a = base + i * 2;
            m.quad(a, a + 1, a + 3, a + 2);
        }
    }

    /// The same along a straight line, with a corner about every `step` metres.
    pub fn straight(
        &self,
        m: &mut Mesh,
        from: Vec2,
        to: Vec2,
        step: f32,
        look: (f32, f32, Surface),
    ) {
        let n = (from.distance(to) / step).ceil().max(1.0) as usize;
        let way: Vec<Vec2> = (0..=n)
            .map(|i| from.lerp(to, i as f32 / n as f32))
            .collect();
        self.strip(m, &way, look.0, look.1, look.2);
    }

    /// A field with four corners, as a net of `cells` cells. Each row along the first side has a
    /// tone of its own.
    pub fn field(&self, m: &mut Mesh, corners: [Vec2; 4], cells: [u32; 2], lift: f32, c: [Rgb; 2]) {
        let [across, along] = cells;
        let turned = (corners[1] - corners[0]).perp_dot(corners[3] - corners[0]) > 0.0;
        for i in 0..across {
            let tone = c[i as usize % 2].shade(0.95 + 0.1 * noise(41, i as i32, across as i32));
            let base = m.vertices.len() as u32;
            for k in 0..=along {
                for side in 0..2 {
                    let (s, t) = ((i + side) as f32 / across as f32, k as f32 / along as f32);
                    let [a, b] = [
                        corners[0].lerp(corners[1], s),
                        corners[3].lerp(corners[2], s),
                    ];
                    let p = a.lerp(b, t);
                    let look = Surface::new(tone, Material::Soft);
                    m.vertex(self.above(p, lift), self.normal(p), look);
                }
            }
            for k in 0..along {
                let a = base + k * 2;
                if turned {
                    m.quad(a, a + 2, a + 3, a + 1);
                } else {
                    m.quad(a, a + 1, a + 3, a + 2);
                }
            }
        }
    }
}
