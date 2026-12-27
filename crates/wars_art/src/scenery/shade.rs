//! Shadows of the scenery on its own ground, worked out once at load. The shadow map holds only the
//! plot, and without these houses and trees far away seem to float.

use glam::{Vec2, Vec3};

/// Texels along each side.
pub const SIZE: usize = 512;
/// Metres from the middle to each side. Nothing farther away throws a shadow that shows.
pub const REACH: f32 = 72.0;
const TEXELS_PER_METRE: f32 = SIZE as f32 / (2.0 * REACH);

pub struct Shade {
    texels: Vec<u8>,
    /// How far a shadow goes along x and z for each metre of height.
    slant: Vec2,
}

impl Shade {
    pub fn new(sun: Vec3) -> Self {
        let slant = Vec2::new(-sun.x, -sun.z) / sun.y.max(0.3);
        Self {
            texels: vec![0; SIZE * SIZE],
            slant,
        }
    }

    /// Darkens the ground at the height `floor` where the triangle keeps the sun off it.
    pub fn cast(&mut self, corners: [Vec3; 3], floor: f32) {
        let on_map = |p: Vec3| {
            let ground = Vec2::new(p.x, p.z) + self.slant * (p.y - floor).max(0.0);
            (ground + REACH) * TEXELS_PER_METRE
        };
        let [a, b, c] = corners.map(on_map);
        let area = (b - a).perp_dot(c - a);
        if area.abs() < 0.02 {
            return;
        }
        let last = SIZE as f32 - 1.0;
        let low = a.min(b).min(c).floor().clamp(Vec2::ZERO, Vec2::splat(last));
        let high = a.max(b).max(c).ceil().clamp(Vec2::ZERO, Vec2::splat(last));
        // Half a texel more on each side, so that thin things leave a mark too.
        let edge = |p: Vec2, q: Vec2| {
            let d = (q - p) * area.signum();
            (p, d, -0.35 * d.length())
        };
        let edges = [edge(a, b), edge(b, c), edge(c, a)];
        for y in low.y as usize..=high.y as usize {
            for x in low.x as usize..=high.x as usize {
                let p = Vec2::new(x as f32, y as f32) + 0.5;
                if edges
                    .iter()
                    .all(|(from, d, least)| d.perp_dot(p - *from) >= *least)
                {
                    self.texels[y * SIZE + x] = 255;
                }
            }
        }
    }

    /// Softens the edges.
    pub fn finish(self) -> Vec<u8> {
        let mut out = vec![0; SIZE * SIZE];
        for y in 1..SIZE - 1 {
            let row = |dy: usize| &self.texels[(y + dy - 1) * SIZE..][..SIZE];
            let rows = [row(0), row(1), row(2)];
            for x in 1..SIZE - 1 {
                let sum: u32 = rows
                    .iter()
                    .flat_map(|r| &r[x - 1..=x + 1])
                    .map(|t| u32::from(*t))
                    .sum();
                out[y * SIZE + x] = (sum / 9) as u8;
            }
        }
        out
    }
}
