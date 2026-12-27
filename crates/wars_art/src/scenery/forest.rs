//! A clearing in a forest. The ground climbs all around, up to mountains with snow.

use super::ground::{EDGE, Ground, ease};
use super::kit::{self, House, Roof};
use super::nature::{self, greens};
use super::plain::birds;
use super::street::smoke;
use super::{Set, facing, on};
use crate::garden::Trees;
use crate::mesh::{Material, Surface};
use crate::palette as p;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::TAU;

/// The track beside the plot, in metres from the middle, and how wide it is.
const TRACK: (f32, f32) = (15.6, 5.4);
/// Trees keep this far from the middle, so that trucks and cranes have room.
const FREE: f32 = 22.0;

pub fn build(set: &mut Set) {
    let half = set.around.half;
    let ground = Ground {
        slope: [27.0, 90.0],
        rise: 15.0,
        bumps: 1.3,
        ..Ground::flat(&set.around)
    };
    let needles = p::SOIL_TOPSOIL.mix(set.around.land.far, 0.45);
    // Little grass grows below the trees.
    ground.lay(&mut set.still, &|at, c| {
        let deep = ease(
            FREE - 1.0,
            FREE + 9.0,
            at.x.abs().max(at.y.abs() - half.y + 14.0),
        );
        c.mix(needles, 0.55 * deep)
    });
    let earth = Surface::new(p::SOIL_TOPSOIL.mix(p::PATH_STONE, 0.45), Material::Grit);
    let sway = set.rng.range(0.0, TAU);
    for s in [-1.0f32, 1.0] {
        for side in [-1.0f32, 1.0] {
            let way: Vec<Vec2> = (-13..=13)
                .map(|i| {
                    let z = i as f32 / 13.0 * EDGE;
                    let out = ((z.abs() - 38.0).max(0.0) / 14.0).min(1.0);
                    let x =
                        s * (TRACK.0 + side * TRACK.1 * 0.26) + out * 4.0 * (z * 0.07 + sway).sin();
                    Vec2::new(x, z)
                })
                .collect();
            ground.strip(&mut set.still, &way, TRACK.1 * 0.34, 0.03, earth);
        }
    }
    let seed = (set.rng.unit() * 9000.0) as u32;
    mountains(set, &ground, seed);
    let hut = hut(set, &ground, seed);
    clearing(set, &ground, seed);
    trees(set, &ground, hut, seed);
    let a = set.rng.range(3.4, 6.0);
    birds(set, a, nature::CROW);
}

fn mountains(set: &mut Set, ground: &Ground, seed: u32) {
    let blue = set.around.land.far.mix(p::ROOF_SLATE, 0.65);
    let stone = blue.mix(p::METAL, 0.35);
    let first = set.rng.range(0.0, TAU);
    for i in 0..9u32 {
        let a = first + (i as f32 + set.rng.range(-0.2, 0.2)) / 9.0 * TAU;
        let r = set.rng.range(82.0, 90.0);
        let at = Vec2::new(a.cos(), a.sin()) * r;
        // The highest ones stand behind the neighbour, where the player looks most.
        let k = 1.0 + 0.35 * (-a.sin()).max(0.0);
        let h = set.rng.range(24.0, 36.0) * k;
        let mountain = nature::peak(
            h,
            set.rng.range(19.0, 26.0),
            seed + i,
            stone,
            blue.mix(p::HEDGE, 0.35),
        );
        let y = ground.height(at) - 6.0;
        // They throw no shadow, because the ground around them is far away.
        let place = Affine3A::from_translation(on(at, y));
        set.still.append_at(&mountain, place);
    }
}

/// A hut with smoke among the trees. Returns where it stands.
fn hut(set: &mut Set, ground: &Ground, seed: u32) -> Vec2 {
    let s = if set.chance(0.5) { 1.0 } else { -1.0 };
    let at = Vec2::new(s * set.rng.range(33.0, 38.0), set.rng.range(-26.0, 4.0));
    let house = House {
        wide: 6.6,
        deep: 6.0,
        floors: 1,
        roof: Roof::Gable,
        wall: (p::WOOD_LIGHT.shade(0.85), Material::Boards),
        tiles: p::ROOF_MOSS,
        door: p::DOOR_RED,
        shutters: Some(p::HEDGE),
        porch: true,
        garage: 0.0,
        dormers: 0,
        chimney: true,
        lit: 0.9,
        seed,
    };
    let yaw = facing(at, Vec2::new(0.0, at.y + 8.0));
    let y = ground.height(at);
    set.put(&house.build(true), on(at, y), yaw, 1.0);
    smoke(set, house.smoke_from() + Vec3::Y * y, at, yaw);
    let logs = at + Vec2::new(-s * 4.0, 5.5);
    set.put(&kit::logs(), on(logs, ground.height(logs)), yaw, 1.0);
    at
}

/// What lies between the track and the first trees.
fn clearing(set: &mut Set, ground: &Ground, seed: u32) {
    let grey = p::CONCRETE.mix(p::METAL_DARK, 0.3);
    for i in 0..22u32 {
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = Vec2::new(s * set.rng.range(FREE, 29.0), set.rng.range(-42.0, 40.0));
        let r = set.rng.range(0.5, 1.7);
        let rock = nature::rock(r, seed + i, grey);
        set.put(&rock, on(at, ground.height(at) - 0.15), i as f32, 1.0);
    }
    for s in [-1.0f32, 1.0] {
        let at = Vec2::new(s * (FREE - 1.6), set.rng.range(-14.0, 14.0));
        set.put(
            &kit::signpost(),
            on(at, ground.height(at)),
            facing(at, Vec2::ZERO),
            1.0,
        );
        let at = Vec2::new(s * 24.0, set.rng.range(-18.0, 18.0));
        let yaw = set.rng.range(0.9, 2.2);
        set.put(&kit::logs(), on(at, ground.height(at)), yaw, 1.0);
    }
    let tones = greens(Trees::Leafy, seed);
    for i in 0..60u32 {
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = Vec2::new(
            s * set.rng.range(FREE - 1.0, 34.0),
            set.rng.range(-45.0, 42.0),
        );
        let k = set.rng.range(0.4, 0.9);
        let fern = nature::bush(Vec3::new(1.0, 0.6, 1.0) * k, seed + i, tones);
        set.put_small(&fern, on(at, ground.height(at)), 0.0, 1.0);
    }
}

fn trees(set: &mut Set, ground: &Ground, hut: Vec2, seed: u32) {
    let half = set.around.half;
    let leafy = set.around.trees;
    let count = 240;
    for i in 0..count {
        // Closer together near the plot, where one looks between them.
        let share = (i as f32 + set.rng.unit()) / count as f32;
        let a = i as f32 * 2.399_963 + set.rng.range(-0.2, 0.2);
        let r = 23.0 + 57.0 * share.powf(0.85);
        let mut at = Vec2::new(a.cos(), a.sin()) * r;
        // Behind the gardens the forest begins right behind the fence.
        let beside = at.x.abs() < FREE;
        if beside {
            at.y += at.y.signum() * (half.y - 14.0) * (1.0 - share);
        }
        let on_track = (at.x.abs() - TRACK.0).abs() < 7.2;
        if ground.outside(at) < 3.0 || on_track || at.distance(hut) < 7.5 {
            continue;
        }
        let away = (at.abs() - half).max(Vec2::ZERO).length();
        let h = set.rng.range(8.0, 14.5);
        let y = ground.height(at) - 0.2;
        let n = seed + i as u32;
        let leaf = !matches!(leafy, Trees::Pines) && set.chance(0.22);
        let tree = if leaf {
            nature::round(
                h * 0.68,
                n,
                greens(leafy, n),
                if away < 18.0 { 4 } else { 2 },
            )
        } else {
            let (skirts, sides) = match away {
                0.0..15.0 => (5, 8),
                15.0..35.0 => (4, 6),
                _ => (3, 5),
            };
            nature::fir(h, n, greens(Trees::Pines, n), skirts, sides)
        };
        set.put(&tree, on(at, y), a, 1.0);
    }
}
