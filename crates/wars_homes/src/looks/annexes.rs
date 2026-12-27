//! Garages, sheds, barns and patios beside a house. Each house chooses the colours, and what stands
//! in them.

use wars_art::house::kit::blossom;
use wars_levels::RoofShape;

use super::*;

impl Site<'_> {
    /// Whether the house has this block. Your own house gets its annexes one by one.
    pub fn has(&self, id: &str) -> bool {
        self.house.blocks.iter().any(|b| b.id == id)
    }

    /// Paint, roof and corners of an annex. The roof hangs over its walls by `over`.
    pub fn annex(&mut self, id: &str, over: f32, coat: Coat) {
        self.coat(id, coat);
        let w = self.wing(id);
        let (wall, roof) = (
            Surface::new(coat.wall.0, coat.wall.1),
            Surface::new(coat.roof.0, coat.roof.1),
        );
        match w.block.roof.shape {
            RoofShape::Gable => {
                self.fit(w.eaves(over, roof, coat.trim));
                if !w.block.open && w.block.walls != "glass" {
                    self.fit(w.gable(1.0, wall));
                    self.fit(w.gable(-1.0, wall));
                }
            }
            RoofShape::Flat => self.fit(w.parapet(0.12, over, paint(coat.trim))),
        }
        if !w.block.open && w.block.joins.is_none() && w.block.walls == "wood" {
            self.fit(w.corners(0.13, paint(coat.trim), false));
        }
    }
}

/// Ribbed leaves on both sides of the small door in the front of a garage, so that all of it reads
/// as one gate. `half` is half its width.
pub fn gate(w: &Wing, half: f32, leaf: Rgb, trim: Rgb) -> Vec<Fitting> {
    let mut all = Vec::new();
    let front = w.block.at[1] + w.block.size[1] * 0.5;
    let x = w.doors()[0].at.x;
    let wide = half - 0.62;
    for side in [-1.0f32, 1.0] {
        let x = x + side * (0.62 + wide * 0.5);
        let mut s = Shape::new();
        for i in 0..6 {
            let (tone, out) = if i % 2 == 0 {
                (1.0, 0.08)
            } else {
                (0.88, 0.05)
            };
            let at = v(x, 0.4 + 0.34 * i as f32, front);
            s = s.slab(at, v(wide, 0.33, out * 2.0), paint(leaf.shade(tone)));
        }
        all.push(fitting(s.done(), v(x, 1.3, front - 0.05)));
        let post = Shape::new().slab(
            v(x + side * (wide * 0.5 + 0.06), 1.2, front + 0.02),
            v(0.13, 2.0, 0.18),
            paint(trim),
        );
        all.push(fitting(post.done(), v(x, 1.2, front - 0.05)));
    }
    let beam = Shape::new().slab(
        v(x, 2.33, front + 0.02),
        v(half * 2.0 + 0.26, 0.17, 0.2),
        paint(trim),
    );
    all.push(fitting(beam.done(), v(x, 2.35, front - 0.05)));
    all
}

/// Leaves and flowers along the front of a patio roof.
pub fn vine(w: &Wing, green: Rgb, flowers: &[Rgb]) -> Vec<Fitting> {
    let [x, z] = w.block.at;
    let [wide, deep] = w.block.size;
    let front = z + deep * 0.5;
    let y = w.top + w.block.roof.height;
    let n = (wide / 0.55) as i32;
    (0..n)
        .map(|i| {
            let k = (i as f32 + 0.5) / n as f32;
            let at = v(
                x + (k - 0.5) * wide,
                y - 0.08 * (i % 3) as f32,
                front + 0.12,
            );
            let size = v(0.4, 0.2 + 0.05 * (i % 2) as f32, 0.26);
            let mut s =
                Shape::new().blob(at, size, leaves(green.shade(0.9 + 0.07 * (i % 3) as f32)));
            if !flowers.is_empty() {
                blossom(
                    &mut s.0,
                    at + v(0.06, 0.06, 0.25),
                    Vec3::Z,
                    0.13,
                    cloth(flowers[i as usize % flowers.len()]),
                    paint(p::MONEY),
                );
            }
            fitting(s.done(), v(at.x, y - 0.05, front - 0.3))
        })
        .collect()
}

/// Bulbs on a cord below the front of a patio roof.
pub fn bulbs(w: &Wing, colors: &[Rgb]) -> Vec<Fitting> {
    let [x, z] = w.block.at;
    let [wide, deep] = w.block.size;
    let front = z + deep * 0.5 - 0.05;
    let n = (wide / 1.2).round().max(1.0) as i32;
    (0..n)
        .map(|i| {
            let long = wide / n as f32;
            let at = |t: f32| {
                let dip = 0.22 * (1.0 - (2.0 * t - 1.0).powi(2));
                v(
                    x - wide * 0.5 + (i as f32 + t) * long,
                    w.top - 0.05 - dip,
                    front,
                )
            };
            let mut s = Shape::new();
            for k in 0..3 {
                let t = k as f32 / 3.0;
                s = s.stick(at(t), at(t + 1.0 / 3.0), 0.025, 1.0, paint(p::CABLE_BLACK));
                let c = colors[(i * 3 + k) as usize % colors.len()];
                s = s.ball(at(t + 0.17) - Vec3::Y * 0.08, 0.075, glow(c));
            }
            fitting(s.done(), at(0.5).with_y(w.top + 0.05))
        })
        .collect()
}

/// Crossed boards on a leaf of a barn door that stands open beside it, in the front.
pub fn barn_leaves(w: &Wing, red: Rgb, white: Rgb) -> Vec<Fitting> {
    let front = w.block.at[1] + w.block.size[1] * 0.5;
    let door = w.doors()[0].at.x;
    [-1.0f32, 1.0]
        .map(|side| {
            let at = v(door + side * 1.22, 1.35, front + 0.06);
            let q = |x: f32, y: f32| at + v(x * 0.52, y * 1.05, 0.05);
            let mut s = Shape::new().slab(at, v(1.12, 2.2, 0.07), boards(red.shade(0.88)));
            for (a, b) in [
                (q(-1.0, -1.0), q(1.0, 1.0)),
                (q(1.0, -1.0), q(-1.0, 1.0)),
                (q(-1.05, -1.0), q(1.05, -1.0)),
                (q(-1.05, 1.0), q(1.05, 1.0)),
                (q(-1.0, -1.0), q(-1.0, 1.0)),
                (q(1.0, -1.0), q(1.0, 1.0)),
            ] {
                s = s.stick(a, b, 0.11, 1.0, paint(white));
            }
            fitting(s.done(), at - Vec3::Z * 0.12)
        })
        .into()
}
