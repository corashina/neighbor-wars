//! The middle of a town. Tall houses with shops stand in closed rows, and behind the neighbour
//! there is a square with the town hall.

use super::city::{self, Tenement};
use super::ground::{EDGE, Ground};
use super::nature::{self, greens};
use super::plain::birds;
use super::shore::bench;
use super::street::{BACK, KERB, PASSING, PAVEMENT, lamps, parked, passing, roads, smoke};
use super::{Set, facing, on};
use crate::mesh::{Material, Surface};
use crate::palette as p;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// How deep the square behind the neighbour is, from the kerb to the town hall.
const SQUARE: f32 = 25.0;

pub fn build(set: &mut Set) {
    let paving = p::CONCRETE.mix(p::PATH_STONE, 0.35);
    let ground = Ground {
        near: paving,
        far: paving.mix(set.around.land.far, 0.5),
        slope: [70.0, 100.0],
        rise: 5.0,
        ..Ground::flat(&set.around)
    };
    ground.lay(&mut set.still, &|_, c| c);
    roads(set, &ground, [-EDGE, EDGE]);
    let seed = (set.rng.unit() * 9000.0) as u32;
    rows(set, seed);
    square(set, &ground, seed);
    skyline(set, &ground, seed);
    street(set, seed);
    lamps(set, &[-1.0, 1.0]);
    parked(set);
    // The tram has rails on one side, and cars use the other one.
    let s = if set.chance(0.5) { 1.0 } else { -1.0 };
    let steel = Surface::new(p::METAL_DARK.shade(0.7), Material::Shiny);
    for x in [PASSING - 0.7, PASSING + 0.7] {
        let end = |z: f32| Vec2::new(s * x, z);
        let look = (0.14, 0.045, steel);
        ground.straight(&mut set.still, end(-EDGE), end(EDGE), 12.0, look);
    }
    let c = set.pick(&[p::DOOR_RED, p::WALL_TEAL, p::WALL_NAVY]);
    passing(set, s, Some(city::tram(c)));
    passing(set, -s, None);
    let a = set.rng.range(4.0, 5.4);
    birds(set, a, p::HAIR_GREY);
}

/// Closed rows of houses along both roads, and behind your own garden.
fn rows(set: &mut Set, seed: u32) {
    let back = set.around.half.y + BACK;
    let line = KERB + PAVEMENT + 0.2 + Tenement::DEEP * 0.5;
    let mut number = 0;
    let mut row = |set: &mut Set, from: f32, to: f32, place: &dyn Fn(f32) -> (Vec2, f32)| {
        let mut at = from;
        while at < to {
            number += 1;
            let house = Tenement {
                wide: set.rng.range(8.6, 12.4),
                floors: 2 + (set.rng.unit() * 2.7) as u32,
                seed: seed + number,
                lit: 0.10 + 0.5 * set.around.dark,
            };
            let (foot, yaw) = place(at + house.wide * 0.5);
            set.put(&house.build(), on(foot, 0.0), yaw, 1.0);
            if number % 6 == 2 {
                smoke(set, house.smoke_from(), foot, yaw);
            }
            // Here and there is a gap with a tree.
            at += house.wide + if number % 5 == 3 { 4.5 } else { 0.0 };
        }
    };
    for s in [-1.0f32, 1.0] {
        let place = move |z: f32| (Vec2::new(s * line, z), -s * FRAC_PI_2);
        row(set, -68.0, 48.0, &place);
    }
    let far = back + PAVEMENT + 0.2 + Tenement::DEEP * 0.5;
    row(set, -17.0, 9.0, &|x| (Vec2::new(x, far), FRAC_PI_2 * 2.0));
}

fn square(set: &mut Set, ground: &Ground, seed: u32) {
    let kerb = -(set.around.half.y + BACK + PAVEMENT);
    let hall = Vec2::new(set.rng.range(-3.0, 3.0), kerb - SQUARE - 5.5);
    set.put(&city::town_hall(set.around.dark), on(hall, 0.0), 0.0, 1.0);
    // Stones in another colour lead to its door.
    let light = Surface::new(p::PATH_STONE.mix(p::TRIM_CREAM, 0.4), Material::Grit);
    let door = Vec2::new(hall.x, kerb - SQUARE + 1.0);
    let look = (5.0, 0.04, light);
    ground.straight(&mut set.still, Vec2::new(hall.x, kerb), door, 6.0, look);
    let middle = Vec2::new(hall.x, kerb - 11.0);
    set.put(&city::fountain(), on(middle, 0.0), 0.0, 1.0);
    for i in 0..8u32 {
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = Vec2::new(hall.x + s * 8.0, kerb - 2.5 - 5.6 * (i / 2) as f32);
        if at.x.abs() > 11.5 {
            continue;
        }
        let tones = greens(set.around.trees, seed + i);
        let h = set.rng.range(5.2, 6.4);
        let tree = nature::round(h, seed + i, tones, 4);
        set.put(&tree, on(at, 0.0), i as f32, 1.0);
        let seat = at + Vec2::new(-s * 1.9, 0.0);
        set.put_small(&bench(), on(seat, 0.0), -s * FRAC_PI_2, 1.0);
    }
    for s in [-1.0f32, 1.0] {
        let bed = nature::flowers(1.5, seed + 3, greens(set.around.trees, seed));
        set.put(&bed, on(middle + Vec2::new(s * 5.0, 5.0), 0.0), 0.0, 1.0);
    }
}

/// High blocks behind the first rows.
fn skyline(set: &mut Set, ground: &Ground, seed: u32) {
    for i in 0..30u32 {
        let a = (i as f32 + set.rng.range(-0.25, 0.25)) / 30.0 * TAU;
        let r = [56.0, 74.0, 90.0][i as usize % 3] + set.rng.range(-3.0, 3.0);
        let at = Vec2::from_angle(a) * r * Vec2::new(0.92, 1.12);
        // The roads go on, and the town hall stands free.
        if (at.x.abs() - 17.4).abs() < 13.0 || at.y < 0.0 && at.y > -80.0 && at.x.abs() < 25.0 {
            continue;
        }
        let high = set.rng.range(15.0, 23.0) + 0.16 * (r - 50.0) * set.rng.range(0.6, 1.8);
        let size = Vec3::new(set.rng.range(10.0, 14.0), high, set.rng.range(9.0, 12.0));
        let block = city::block(size, seed + i, 0.06 + 0.5 * set.around.dark);
        // The sides of all blocks are parallel to the roads.
        let to = -at;
        let yaw = if to.x.abs() > to.y.abs() {
            FRAC_PI_2 * to.x.signum()
        } else if to.y > 0.0 {
            0.0
        } else {
            FRAC_PI_2 * 2.0
        };
        set.put(&block, on(at, ground.height(at) - 0.3), yaw, 1.0);
    }
}

/// Trees, pillars and lights on the pavement.
fn street(set: &mut Set, seed: u32) {
    let back = set.around.half.y + BACK;
    for s in [-1.0f32, 1.0] {
        for i in -3..=3 {
            let at = Vec2::new(
                s * (KERB + 0.75),
                i as f32 * 15.6 + set.rng.range(-1.0, 1.0),
            );
            let n = seed + (i + 9) as u32 * 2 + u32::from(s > 0.0);
            let h = set.rng.range(4.6, 5.8);
            let tree = nature::round(h, n, greens(set.around.trees, n), 4);
            set.put(&tree, on(at, 0.1), n as f32, 1.0);
            let seat = at + Vec2::new(s * 0.3, 2.6);
            set.put_small(&bench(), on(seat, 0.1), -s * FRAC_PI_2, 1.0);
        }
        let at = Vec2::new(s * (KERB + 0.95), set.rng.range(-12.0, -9.5));
        set.put(&city::poster_pillar(seed), on(at, 0.1), s, 1.0);
        for z in [-1.0f32, 1.0] {
            let at = Vec2::new(s * (KERB + 0.4), z * (back - 0.4));
            let yaw = facing(at, Vec2::new(0.0, at.y));
            set.put(&city::traffic_light(), on(at, 0.1), yaw, 1.0);
        }
    }
}
