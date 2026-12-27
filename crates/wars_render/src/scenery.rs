//! Everything beyond the fence, see [`wars_art::scenery`].

use std::f32::consts::TAU;
use std::ops::Range;

use glam::{Mat4, Vec3};
use wars_art::mesh::Mesh;
use wars_art::scenery::{Built, Motion};
use wars_art::shader::MAX_JOINTS;

use crate::gl::{Model, Program, Shade, ball_seen, floats};
use crate::runs::{Need, joined};

/// Slices around the middle. A picture holds about a third of them.
const SLICES: f32 = 30.0;
/// A call costs more than this many triangles, which are all far away.
const SPARE: u32 = 700;

/// The triangles of a slice and a ball around them.
struct Slice {
    triangles: Range<u32>,
    middle: Vec3,
    radius: f32,
}

pub struct Scenery {
    model: Model,
    shade: Shade,
    /// What always shows, and what only fast PCs draw.
    still: Vec<Slice>,
    small: Vec<Slice>,
    moving: Range<u32>,
    motions: Vec<Motion>,
    /// Where smoke comes out.
    pub chimneys: Vec<Vec3>,
}

impl Scenery {
    pub fn new(gl: &glow::Context, built: Built) -> Result<Self, String> {
        let Built {
            mut mesh,
            parts: [small, moving],
            motions,
            chimneys,
            shade,
        } = built;
        let still = slice(&mut mesh, 0..small);
        let small = slice(&mut mesh, small..moving);
        Ok(Self {
            shade: Shade::new(gl, &shade)?,
            moving: moving..mesh.triangle_count() as u32,
            model: Model::new(gl, &mesh)?,
            still,
            small,
            motions,
            chimneys,
        })
    }

    pub fn free(self, gl: &glow::Context) {
        self.model.free(gl);
        self.shade.free(gl);
    }

    /// `program` has its light already. Small things show only if it is `fine`. Returns calls and
    /// triangles.
    pub fn draw(
        &self,
        gl: &glow::Context,
        program: &Program,
        camera: &Mat4,
        (time, fine): (f32, bool),
    ) -> (u32, u32) {
        self.shade.bind(gl);
        let mut joints = [Mat4::IDENTITY; MAX_JOINTS];
        for (joint, motion) in joints[1..].iter_mut().zip(&self.motions) {
            *joint = motion.at(time);
        }
        program.set(gl, "u_joints", floats(&joints));
        program.set(gl, "u_time", &[time, 0.0, 0.0]);
        let mut stats = (0, 0);
        let mut draw = |range: Range<u32>| {
            stats.0 += 1;
            stats.1 += range.len() as u32;
            self.model.draw_range(gl, range);
        };
        seen(&self.still, camera).into_iter().for_each(&mut draw);
        if !self.moving.is_empty() {
            draw(self.moving.clone());
        }
        if fine {
            seen(&self.small, camera).into_iter().for_each(&mut draw);
        }
        stats
    }
}

fn seen(slices: &[Slice], camera: &Mat4) -> Vec<Range<u32>> {
    let parts = slices.iter().map(|s| {
        let need = if ball_seen(camera, s.middle, s.radius) {
            Need::Draw
        } else {
            Need::Harmless
        };
        (s.triangles.clone(), need)
    });
    joined(parts, SPARE)
}

/// Puts the triangles of each slice next to each other, those near the middle first, because they
/// hide others.
fn slice(mesh: &mut Mesh, triangles: Range<u32>) -> Vec<Slice> {
    let mut start = triangles.start;
    let part = triangles.start as usize * 3..triangles.end as usize * 3;
    let at = |i: u32| mesh.vertices[i as usize].position();
    let place = |t: &[u32; 3]| {
        let middle = (at(t[0]) + at(t[1]) + at(t[2])) / 3.0;
        let turn = middle.z.atan2(middle.x).rem_euclid(TAU) / TAU;
        ((turn * SLICES) as u32, middle.length_squared() as u32)
    };
    let mut all: Vec<[u32; 3]> = mesh.indices[part.clone()]
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]])
        .collect();
    all.sort_by_cached_key(place);
    let slices = all
        .chunk_by(|a, b| place(a).0 == place(b).0)
        .map(|own| {
            let corners = || own.iter().flatten().map(|&i| at(i));
            let low = corners().fold(Vec3::MAX, Vec3::min);
            let high = corners().fold(Vec3::MIN, Vec3::max);
            let from = start;
            start += own.len() as u32;
            Slice {
                triangles: from..start,
                middle: (low + high) * 0.5,
                radius: low.distance(high) * 0.5,
            }
        })
        .collect();
    mesh.indices[part].copy_from_slice(all.as_flattened());
    slices
}
