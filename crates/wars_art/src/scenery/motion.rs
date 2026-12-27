//! Slow movement far away: a windmill, a car now and then, a train, boats, birds and smoke.

use crate::effects::{Shape, Sprite};
use crate::palette as p;
use glam::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// How a part of the scenery moves. All of it repeats, and depends on nothing but the time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Turns around its own Z axis, after a turn to the side.
    Spin { at: Vec3, yaw: f32, seconds: f32 },
    /// Drives along a line once in each round, and is out of sight for the rest of it.
    Drive {
        from: Vec3,
        to: Vec3,
        seconds: f32,
        round: f32,
        late: f32,
    },
    /// Flies in a circle and flaps its wings. The model is a flat bird whose wings point up.
    Fly {
        middle: Vec3,
        radius: f32,
        seconds: f32,
        late: f32,
    },
    /// Goes around on the water and rocks a little.
    Float {
        middle: Vec3,
        /// Half the way across, along x and z.
        size: Vec2,
        seconds: f32,
        late: f32,
    },
}

impl Motion {
    /// Where it is after so many seconds.
    pub fn at(&self, time: f32) -> Mat4 {
        match *self {
            Self::Spin { at, yaw, seconds } => {
                let turn =
                    Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-time / seconds * TAU);
                Mat4::from_rotation_translation(turn, at)
            }
            Self::Drive {
                from,
                to,
                seconds,
                round,
                late,
            } => {
                let share = (time + late).rem_euclid(round) / seconds;
                if share > 1.0 {
                    return Mat4::from_scale(Vec3::ZERO);
                }
                let way = to - from;
                let turn = Quat::from_rotation_y(way.x.atan2(way.z));
                Mat4::from_rotation_translation(turn, from + way * share)
            }
            Self::Fly {
                middle,
                radius,
                seconds,
                late,
            } => {
                let a = (time + late) / seconds * TAU;
                let out = Vec3::new(a.cos(), 0.0, a.sin()) * Vec3::new(1.0, 0.0, 0.6);
                let bob = 1.2 * (a * 3.0 + late).sin();
                // They glide for a while between two bouts of flapping.
                let much = (0.5 + 1.5 * (time * 0.5 + late * 3.0).sin()).clamp(0.0, 1.0);
                let flap = 0.35 + 0.9 * much * (time * 7.0 + late * 5.0).sin();
                Mat4::from_scale_rotation_translation(
                    Vec3::new(1.0, flap, 1.0),
                    Quat::from_rotation_y(-a) * Quat::from_rotation_y(PI),
                    middle + out * radius + Vec3::Y * bob,
                )
            }
            Self::Float {
                middle,
                size,
                seconds,
                late,
            } => {
                let (s, c) = ((time + late) / seconds * TAU).sin_cos();
                let rock = 0.05 * (time * 0.9 + late).sin();
                let turn = Quat::from_rotation_y((-s * size.x).atan2(c * size.y));
                Mat4::from_rotation_translation(
                    turn * Quat::from_rotation_z(rock),
                    middle + Vec3::new(c * size.x, 0.03 * (time * 1.3 + late).sin(), s * size.y),
                )
            }
        }
    }
}

/// Puffs over each chimney, seconds until one is gone, and how high it gets.
const PUFFS: usize = 7;
const PUFF: (f32, f32) = (14.0, 7.0);

/// Smoke that rises from chimneys, those far away from the eye first.
pub fn smoke(chimneys: &[Vec3], time: f32, eye: Vec3, dark: f32) -> Vec<Sprite> {
    let grey = p::CLOUD.mix(p::HAIR_GREY, 0.35).shade(1.0 - 0.6 * dark);
    let mut all = chimneys.to_vec();
    all.sort_by(|a, b| b.distance(eye).total_cmp(&a.distance(eye)));
    let puffs = all.iter().flat_map(|at| {
        (0..PUFFS).map(|i| {
            let late = i as f32 / PUFFS as f32;
            let t = (time / PUFF.0 + late + at.x).rem_euclid(1.0);
            let drift = Vec3::new(1.0, 0.0, 0.35) * (3.4 * t * t);
            let p = *at + Vec3::Y * (PUFF.1 * t) + drift;
            let shown = 0.55 * (t * 8.0).min(1.0) * (1.0 - t);
            Sprite {
                center: [p.x, p.y, p.z, 0.5 + 1.9 * t],
                color: [grey.0, grey.1, grey.2, (shown * 255.0) as u8],
                look: [f32::from(Shape::Dust as u8), late * TAU + t, late],
            }
        })
    });
    puffs.collect()
}
