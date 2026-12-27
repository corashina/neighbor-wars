//! Fields to the horizon, with a windmill, a farm and a train far away.

use super::ground::{EDGE, Ground, waves};
use super::kit::{self, House};
use super::nature::{self, greens};
use super::street::smoke;
use super::{Motion, Set, facing, on};
use crate::garden::Trees;
use crate::mesh::{Material, Surface};
use crate::palette::{self as p, Rgb};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// The track beside the plot, in metres from the middle, and how wide it is.
const TRACK: (f32, f32) = (15.6, 5.6);
/// Fields begin here, so that trucks and cranes have room.
const FIELDS: f32 = 22.5;

pub fn build(set: &mut Set) {
    let half = set.around.half;
    let ground = Ground {
        slope: [74.0, 100.0],
        rise: 6.5,
        bumps: 0.9,
        ..Ground::flat(&set.around)
    };
    // Far away the land is a patchwork.
    let quilt = |at: Vec2, c: Rgb| {
        if at.length() < 60.0 {
            return c;
        }
        let k = waves(at + 200.0, 31.0);
        c.mix(p::HAY, 0.5 * k * k)
    };
    ground.lay(&mut set.still, &quilt);
    let earth = Surface::new(p::SOIL_SAND.mix(p::PATH_STONE, 0.5), Material::Grit);
    let v = Vec2::new;
    let bend = set.rng.range(-5.0, 5.0);
    for s in [-1.0f32, 1.0] {
        // Two ruts, with grass between them.
        for side in [-1.0f32, 1.0] {
            let way: Vec<Vec2> = (-12..=12)
                .map(|i| {
                    let z = i as f32 / 12.0 * EDGE;
                    let away = (z.abs() - 40.0).max(0.0) / 60.0;
                    v(
                        s * (TRACK.0 + side * TRACK.1 * 0.26) + bend * away * away,
                        z,
                    )
                })
                .collect();
            ground.strip(&mut set.still, &way, TRACK.1 * 0.34, 0.03, earth);
        }
    }
    let seed = (set.rng.unit() * 9000.0) as u32;
    let fields = fields(set, &ground, half.y + 4.0, seed);
    let mut places = [0.9f32, 2.3, 3.9, 5.4].map(|a| a + set.rng.range(-0.25, 0.25));
    set.mix(&mut places);
    mill(set, &ground, places[0]);
    farm(set, &ground, places[1], seed);
    train(set);
    trees(set, &ground, &fields, seed);
    birds(set, places[2], nature::CROW);
}

/// A field, by its middle and half its size.
type Field = (Vec2, Vec2);

fn fields(set: &mut Set, ground: &Ground, back: f32, seed: u32) -> Vec<Field> {
    let mut all: Vec<Field> = Vec::new();
    for s in [-1.0f32, 1.0] {
        // Beside the plot, on both sides of it, and behind both gardens.
        for z in [-33.0f32, -3.0, 27.0] {
            all.push((
                Vec2::new(s * (FIELDS + 14.0), z + set.rng.range(-1.0, 1.0)),
                Vec2::new(13.0, 13.2),
            ));
        }
        // Behind those, up to the hills.
        for z in [-30.0f32, 0.0, 31.0] {
            let at = Vec2::new(s * 65.0, z + set.rng.range(-2.0, 2.0));
            all.push((at, Vec2::new(12.0, 13.5)));
        }
        all.push((Vec2::new(0.0, s * (back + 13.0)), Vec2::new(11.0, 11.0)));
        all.push((Vec2::new(s * 38.0, s * 58.0), Vec2::new(15.0, 11.0)));
    }
    let crops = [
        // Ripe corn, young greens, ploughed earth, rape, and lavender.
        [p::HAY, p::HAY.shade(0.86)],
        [p::GRASS, p::HEDGE.mix(p::GRASS, 0.55)],
        [p::SOIL_TOPSOIL, p::SOIL_TOPSOIL.shade(0.8)],
        [p::MONEY, p::WALL_BUTTER.mix(p::GRASS, 0.4)],
        [p::WALL_LILAC, p::HEDGE.mix(p::WALL_LILAC, 0.45)],
    ];
    let mut meadow = false;
    for (number, (at, size)) in all.iter().enumerate() {
        let kind = set.rng.unit() * 7.0;
        let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let corners = q.map(|(x, z)| *at + *size * Vec2::new(x, z));
        if kind >= 5.0 || (number == 1 && !meadow) {
            meadow = true;
            pasture(set, ground, (*at, *size), seed + number as u32);
            continue;
        }
        let mut crop = crops[kind as usize];
        if set.around.land.near.2 > set.around.land.near.0 {
            // Cool land has cool crops.
            crop = crop.map(|c| c.mix(set.around.land.near, 0.35));
        }
        // Rows run away from the plot, which leads the eye to the horizon.
        let corners = if at.x == 0.0 {
            corners
        } else {
            [corners[1], corners[2], corners[3], corners[0]]
        };
        let cells = if at.length() > 55.0 { [8, 3] } else { [14, 4] };
        ground.field(&mut set.still, corners, cells, 0.10, crop);
        if kind < 1.0 {
            for i in 0..5 {
                let spot =
                    *at + *size * Vec2::new(set.rng.range(-0.8, 0.8), set.rng.range(-0.8, 0.8));
                let y = ground.height(spot) + 0.1;
                set.put(&kit::bale(), on(spot, y), i as f32 * 1.3, 1.25);
            }
        }
    }
    all
}

/// Grass with animals behind a fence.
fn pasture(set: &mut Set, ground: &Ground, (at, size): Field, seed: u32) {
    let sheep = set.chance(0.5);
    let near = at.length() < 55.0;
    for i in 0..if near { 5 } else { 3 } {
        let spot = at + size * Vec2::new(set.rng.range(-0.8, 0.8), set.rng.range(-0.8, 0.8));
        let one = nature::grazer(sheep, seed + i);
        let yaw = set.rng.range(0.0, TAU);
        set.put(&one, on(spot, ground.height(spot)), yaw, 1.15);
    }
    if !near {
        return;
    }
    let long = 6.4;
    let fence = kit::fence(long, false, p::WOOD_LIGHT.shade(0.9));
    let half = size * 2.0 / long;
    for (along, out, n) in [(Vec2::X, Vec2::Y, half.x), (Vec2::Y, Vec2::X, half.y)] {
        let n = n.round() as i32;
        for s in [-1.0f32, 1.0] {
            for i in 0..n {
                let spot = at + out * size * s + along * (i as f32 + 0.5 - n as f32 * 0.5) * long;
                let yaw = if along.x > 0.0 { 0.0 } else { TAU / 4.0 };
                set.put(&fence, on(spot, ground.height(spot)), yaw, 1.0);
            }
        }
    }
}

/// A place at an angle around the plot, `r` metres from the middle. It is never on the track.
fn spot(a: f32, r: f32) -> Vec2 {
    let at = Vec2::new(a.cos(), a.sin()) * r;
    let x = at.x.abs();
    if x < 27.0 {
        let to = if x < 9.0 { 5.0f32.min(x) } else { 27.0 };
        return Vec2::new(to * at.x.signum(), at.y);
    }
    at
}

fn mill(set: &mut Set, ground: &Ground, a: f32) {
    let at = spot(a, 53.0);
    let hill = ground.height(at) - 0.2;
    let yaw = facing(at, Vec2::ZERO) + 0.45;
    set.put(&kit::windmill(), on(at, hill), yaw, 1.25);
    let hub = on(at, hill) + Quat::from_rotation_y(yaw) * (kit::HUB * 1.25);
    let mut sails = kit::sails();
    sails.transform_from(0, Affine3A::from_scale(Vec3::splat(1.25)));
    let motion = Motion::Spin {
        at: hub,
        yaw,
        seconds: 14.0,
    };
    set.put_moving(&sails, motion);
}

fn farm(set: &mut Set, ground: &Ground, a: f32, seed: u32) {
    let at = spot(a, 60.0);
    let yaw = facing(at, Vec2::ZERO);
    let turn = Quat::from_rotation_y(yaw);
    let beside = |x: f32, z: f32| {
        let d = turn * Vec3::new(x, 0.0, z);
        let q = at + Vec2::new(d.x, d.z);
        on(q, ground.height(q) - 0.1)
    };
    set.put(
        &kit::barn(p::WALL_BARN, true),
        beside(6.5, 0.0),
        yaw - 0.4,
        1.0,
    );
    let house = House {
        chimney: true,
        garage: 0.0,
        wall: (p::WALL_WHITE, Material::Boards),
        ..House::any(seed, 1.0, set.around.dark)
    };
    let foot = beside(-8.5, 2.0);
    set.put(&house.build(false), foot, yaw + 0.3, 1.0);
    smoke(
        set,
        house.smoke_from() + Vec3::Y * foot.y,
        Vec2::new(foot.x, foot.z),
        yaw + 0.3,
    );
    let tones = greens(set.around.trees, seed);
    for (i, (x, z)) in [(-15.0, -3.0), (-1.5, -8.0), (16.5, -7.0)]
        .into_iter()
        .enumerate()
    {
        let tree = nature::round(9.0 + i as f32, seed + i as u32, tones, 4);
        set.put(&tree, beside(x, z), 0.0, 1.0);
    }
}

/// A railway far behind the neighbour.
fn train(set: &mut Set) {
    let z = -86.0;
    let y = 1.6;
    let bank = Surface::new(set.around.land.near.mix(p::CONCRETE, 0.5), Material::Soft);
    let half = 64.0;
    let q = [
        (-half, z + 3.0, -1.0),
        (half, z + 3.0, -1.0),
        (half, z + 1.4, y),
        (-half, z + 1.4, y),
    ];
    set.still.panel(q.map(|(x, z, y)| Vec3::new(x, y, z)), bank);
    let end = |s: f32| Vec3::new(s * half, y, z);
    let motion = Motion::Drive {
        from: end(-1.0),
        to: end(1.0),
        seconds: 17.0,
        round: 75.0,
        late: set.rng.range(0.0, 60.0),
    };
    set.put_moving(&kit::train(4), motion);
}

/// Rows of poplars along the tracks, lone trees between the fields and woods on the last hills.
fn trees(set: &mut Set, ground: &Ground, fields: &[Field], seed: u32) {
    let tones = |i: u32| greens(set.around.trees, seed + i);
    let all: Vec<_> = (0..24).map(tones).collect();
    let row = if set.chance(0.5) { 1.0 } else { -1.0 };
    let tall = !matches!(set.around.trees, Trees::Autumn);
    for i in 0..9 {
        let z = i as f32 * 8.5 - 30.0;
        let at = Vec2::new(row * 21.6, z + set.rng.range(-0.6, 0.6));
        let h = set.rng.range(8.0, 11.0);
        let tree = if tall {
            nature::poplar(h, seed + i, all[i as usize % 3])
        } else {
            nature::round(h * 0.75, seed + i, all[i as usize % 3], 4)
        };
        set.put(&tree, on(at, ground.height(at)), 0.0, 1.0);
    }
    for (i, (at, size)) in fields.iter().enumerate() {
        // At a corner of a field.
        let s = Vec2::new(at.x.signum(), if i % 2 == 0 { 1.0 } else { -1.0 });
        let at = *at + (*size + 0.9) * s;
        let h = set.rng.range(5.5, 8.5);
        let tree = nature::round(
            h,
            seed + i as u32,
            all[i % 24],
            if at.length() < 40.0 { 4 } else { 3 },
        );
        set.put(&tree, on(at, ground.height(at)), i as f32, 1.0);
        for k in 0..4 {
            let at = at - s * Vec2::new(4.0 + k as f32 * 3.0, 0.0);
            let k = set.rng.range(0.7, 1.4);
            let bush = nature::bush(Vec3::new(1.5, 0.9, 0.8) * k, seed + i as u32, all[i % 24]);
            set.put(&bush, on(at, ground.height(at)), 0.0, 1.0);
        }
    }
    for i in 0..64 {
        // In groups.
        let a = (i / 8) as f32 / 8.0 * TAU + 0.35 + (i % 8) as f32 * 0.055;
        let r = set.rng.range(88.0, 97.0);
        let at = Vec2::new(a.cos(), a.sin()) * r;
        if at.y < -76.0 && at.x.abs() < 66.0 && i % 2 == 0 {
            continue;
        }
        let h = set.rng.range(6.0, 9.5);
        let tree = nature::round(h, seed + i, all[i as usize % 24], 2);
        set.put(&tree, on(at, ground.height(at) - 0.3), a, 1.0);
    }
}

/// A small flock that circles far away.
pub fn birds(set: &mut Set, a: f32, c: Rgb) {
    let middle = Vec2::new(a.cos(), a.sin()) * 58.0;
    for i in 0..5 {
        let motion = Motion::Fly {
            middle: on(middle, 21.0 + 0.8 * (i % 3) as f32),
            radius: 13.0 + 1.6 * i as f32,
            seconds: 34.0,
            late: i as f32 * 0.8 + 3.0,
        };
        set.put_moving(&nature::bird(0.85, c), motion);
    }
}
