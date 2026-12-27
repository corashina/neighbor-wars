//! A lake on one side of the plot and a park on the other one, with gravel paths between them.

use super::ground::{EDGE, Ground, ease, waves};
use super::kit::{self, House, Roof};
use super::nature::{self, greens};
use super::plain::birds;
use super::shore;
use super::street::smoke;
use super::water::Water;
use super::{Motion, Set, facing, on};
use crate::garden::Trees;
use crate::mesh::{Material, Mesh, Surface};
use crate::palette as p;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The path beside the plot, in metres from the middle, and how wide it is.
const PATH: (f32, f32) = (16.0, 5.4);
/// Nothing stands closer to the middle than this, so that trucks and cranes have room.
const FREE: f32 = 21.5;

pub fn build(set: &mut Set) {
    let seed = (set.rng.unit() * 9000.0) as u32;
    // The lake is on this side.
    let s = if set.chance(0.5) { 1.0 } else { -1.0 };
    let middle = Vec2::new(s * 54.0, set.rng.range(-20.0, -8.0));
    let ground = Ground {
        slope: [62.0, 98.0],
        rise: 10.0,
        bumps: 0.5,
        water: Some(Water::lake(middle, Vec2::new(27.0, 40.0), seed)),
        ..Ground::flat(&set.around)
    };
    let Some(water) = &ground.water else { return };
    let mud = p::SOIL_SAND.mix(set.around.land.near, 0.5);
    ground.lay(&mut set.still, &|at, c| {
        c.mix(mud, 0.45 * ease(-10.0, -5.0, water.depth(at)))
    });
    let bank = p::SOIL_SAND
        .mix(p::PATH_STONE, 0.5)
        .mix(set.around.land.near, 0.25);
    water.lay(&mut set.still, &ground, bank, false);
    paths(set, &ground, s);
    let taken = park(set, &ground, s, seed);
    banks(set, &ground, water, s, seed);
    swimmers(set, middle, s);
    trees(set, &ground, water, &taken, seed);
    let a = if s > 0.0 { 5.6 } else { 3.8 };
    birds(set, a, nature::CROW);
}

fn gravel() -> Surface {
    Surface::new(p::PATH_STONE.mix(p::SOIL_SAND, 0.35), Material::Grit)
}

fn paths(set: &mut Set, ground: &Ground, s: f32) {
    let half = set.around.half;
    let m = &mut set.still;
    let v = Vec2::new;
    for side in [-1.0f32, 1.0] {
        let way: Vec<Vec2> = (-13..=13)
            .map(|i| {
                let z = i as f32 / 13.0 * EDGE * 0.85;
                let out = ((z.abs() - 42.0).max(0.0) / 20.0).min(1.0);
                // It turns away from the lake.
                v(side * PATH.0 - s * out * 5.0 * (z * 0.05).sin().abs(), z)
            })
            .collect();
        ground.strip(m, &way, PATH.1, 0.03, gravel());
        let z = side * (half.y + 5.0);
        let look = (3.6, 0.035, gravel());
        ground.straight(m, v(-13.0, z), v(13.0, z), 6.0, look);
    }
    // A round walk through the park.
    let middle = garden(s);
    let ring: Vec<Vec2> = (0..=28)
        .map(|i| middle + Vec2::from_angle(i as f32 / 28.0 * TAU) * v(14.0, 22.0))
        .collect();
    ground.strip(m, &ring, 2.2, 0.05, gravel());
    let look = (2.2, 0.045, gravel());
    let across = v(s * 4.0, 0.0);
    ground.straight(m, v(-s * 19.0, middle.y), middle + across, 5.0, look);
}

/// The middle of the park.
fn garden(s: f32) -> Vec2 {
    Vec2::new(-s * 41.0, -12.0)
}

/// Everything in the park but its trees. Returns places that they keep away from, with a radius.
fn park(set: &mut Set, ground: &Ground, s: f32, seed: u32) -> Vec<(Vec2, f32)> {
    let middle = garden(s);
    let v = Vec2::new;
    let stand = |at: Vec2| on(at, ground.height(at));
    let to_plot = facing(middle, v(0.0, middle.y));
    set.put(
        &shore::bandstand(),
        stand(middle),
        to_plot - FRAC_PI_2 * 0.12,
        1.15,
    );
    let mut taken = vec![(middle, 9.0)];
    let tones = greens(set.around.trees, seed);
    for (i, (x, z)) in [(17.5, -9.0), (17.5, 9.0), (8.0, -14.0), (8.0, 14.0)]
        .into_iter()
        .enumerate()
    {
        let at = middle + v(s * x, z);
        let r = if i < 2 { 1.8 } else { 1.4 };
        let bed = nature::flowers(r, seed + i as u32, tones);
        set.put(&bed, stand(at), 0.0, 1.0);
        taken.push((at, 4.0));
    }
    let lamp = kit::lamp(set.around.dark);
    for i in 0..6 {
        let z = -46.0 + i as f32 * 15.0;
        for side in [-1.0f32, 1.0] {
            let at = v(side * (PATH.0 + PATH.1 * 0.5 + 2.2), z);
            set.put(&lamp, stand(at), facing(at, v(0.0, z)), 0.9);
        }
        let side = if i % 2 == 0 { s } else { -s };
        let at = v(side * (FREE + 0.2), z + 5.5);
        // Those at the lake look at the water.
        let to = if side == s {
            v(side * 90.0, at.y)
        } else {
            v(0.0, at.y)
        };
        set.put(&shore::bench(), stand(at), facing(at, to), 1.0);
    }
    for a in [0.6f32, 2.0, 3.6, 5.2] {
        let at = middle + Vec2::from_angle(a) * v(11.8, 19.6);
        set.put(&shore::bench(), stand(at), facing(middle, at), 1.0);
    }
    // Children play at the end of the park.
    let swing = middle + v(s * 9.0, 32.0);
    set.put(&kit::swing(), stand(swing), to_plot + 0.4, 1.1);
    taken.push((swing, 5.0));
    // Clipped hedges line the way to the bandstand.
    let hedge = nature::hedge(5.0, 0.8, 0.8, tones);
    for z in [-2.2, 2.2] {
        let at = middle + v(s * 15.2, z);
        set.put(&hedge, stand(at), 0.0, 1.0);
        taken.push((at, 4.0));
    }
    taken
}

/// Reeds, boats and houses at the lake.
fn banks(set: &mut Set, ground: &Ground, water: &Water, s: f32, seed: u32) {
    let paints = [p::DOOR_RED, p::WALL_TEAL, p::WALL_BUTTER, p::WALL_NAVY];
    let stand = |at: Vec2| on(at, water.beach(ground, at) - 0.05);
    // The share of the shore that is closest to the plot.
    let near = if s > 0.0 { 0.5 } else { 0.0 };
    let place = |share: f32| water.shore((near + share).rem_euclid(1.0));
    let (at, sea) = place(-0.045 * s);
    set.put(
        &shore::jetty(9.0),
        on(at - sea * 2.5, 0.0),
        facing(at, at + sea),
        1.0,
    );
    for i in 0..3 {
        // Two boats at the jetty, and one on the sand.
        let along = sea.perp() * [1.9, -1.9, 7.0][i];
        let way = sea * [4.5, 2.6, -2.6][i];
        let y = [-0.12, -0.12, 0.25][i];
        let spot = at + along + way;
        let boat = shore::row_boat(paints[(seed as usize + i) % 4]);
        set.put(
            &boat,
            on(spot, y),
            facing(at, at + sea) + 0.2 * i as f32,
            1.1,
        );
    }
    let (at, sea) = place(0.085 * s);
    let house = at - sea * 5.2;
    let wall = paints[(seed as usize + 1) % 3];
    set.put(
        &shore::boat_house(wall),
        stand(house),
        facing(at, at + sea) + 0.25,
        1.0,
    );
    set.put(
        &shore::jetty(6.0),
        on(at - sea * 1.5, 0.0),
        facing(at, at + sea),
        1.0,
    );
    // A cabin on the far shore, with a light in its window.
    let (at, sea) = place(0.5 - 0.11 * s);
    let foot = at - sea * 7.5;
    let cabin = House {
        wide: 7.4,
        deep: 6.4,
        floors: 1,
        roof: Roof::Gable,
        wall: (p::WOOD_LIGHT, Material::Boards),
        tiles: p::ROOF_BRICK,
        door: p::HEDGE,
        shutters: Some(p::WALL_WHITE),
        porch: true,
        garage: 0.0,
        dormers: 0,
        chimney: true,
        lit: 0.9,
        seed,
    };
    let (y, yaw) = (ground.height(foot), facing(foot, at));
    set.put(&cabin.build(false), on(foot, y), yaw, 1.25);
    smoke(set, cabin.smoke_from() * 1.25 + Vec3::Y * y, foot, yaw);
    for i in 0..26u32 {
        let share = set.rng.range(-0.5, 0.5);
        if (share + 0.045 * s).abs() < 0.03 || (share - 0.085 * s).abs() < 0.03 {
            continue;
        }
        let (at, sea) = place(share);
        let reeds = nature::reeds(set.rng.range(1.6, 3.4), seed + i);
        set.put(&reeds, on(at + sea * 0.8, -0.2), share * 9.0, 1.0);
    }
    let green = Surface::new(p::HEDGE.mix(p::GRASS_TIP, 0.35), Material::Leaves);
    for i in 0..34u32 {
        let (at, sea) = place(set.rng.range(-0.16, 0.16));
        let q = at + sea * set.rng.range(2.2, 5.5);
        let mut pad = Mesh::new();
        pad.lathe(Vec3::ZERO, &[(0.42, 0.0), (0.0, 0.03)], 7, green);
        if i % 4 == 0 {
            let pink = Surface::new(p::BLOSSOM, Material::Soft);
            pad.lathe(
                Vec3::Y * 0.03,
                &[(0.1, 0.0), (0.2, 0.18), (0.0, 0.1)],
                6,
                pink,
            );
        }
        let size = set.rng.range(0.8, 1.5);
        set.put_small(&pad, on(q, -0.17), 0.0, size);
    }
}

/// Swans and boats on the lake.
fn swimmers(set: &mut Set, middle: Vec2, s: f32) {
    for i in 0..4 {
        let k = i as f32;
        let motion = Motion::Float {
            middle: Vec3::new(middle.x - s * 19.0, -0.22, middle.y + 9.0 + (k % 2.0) * 1.3),
            size: Vec2::new(4.6 + 0.8 * k, 11.0),
            seconds: 95.0,
            late: 2.6 * k,
        };
        set.put_moving(&shore::swan(), motion);
    }
    for (i, (x, z)) in [(2.0, -14.0), (6.0, 14.0)].into_iter().enumerate() {
        let sail = [p::DOOR_RED, p::WALL_BUTTER][i];
        let motion = Motion::Float {
            middle: on(middle + Vec2::new(s * x, z), -0.15),
            size: Vec2::new(8.0, 7.0),
            seconds: 120.0 + 25.0 * i as f32,
            late: set.rng.range(0.0, 100.0),
        };
        set.put_moving(&shore::sail_boat(sail), motion);
    }
}

fn trees(set: &mut Set, ground: &Ground, water: &Water, taken: &[(Vec2, f32)], seed: u32) {
    let half = set.around.half;
    let leafy = set.around.trees;
    let lake = water.shore(0.0).0.x.signum();
    // An avenue along the path, on the side of the park.
    for i in 0..9u32 {
        let at = Vec2::new(-lake * (FREE + 2.4), i as f32 * 11.5 - 62.0);
        if taken.iter().any(|(q, r)| q.distance(at) < *r) || (at.y + 12.0).abs() < 4.0 {
            continue;
        }
        let h = set.rng.range(7.0, 8.6);
        let tree = nature::round(h, seed + 300 + i, greens(leafy, seed + i), 4);
        set.put(&tree, on(at, ground.height(at) - 0.1), i as f32, 1.0);
    }
    let count = 290;
    let shift = set.rng.range(0.0, 400.0);
    for i in 0..count {
        let share = (i as f32 + set.rng.unit()) / count as f32;
        let a = i as f32 * 2.399_963 + set.rng.range(-0.3, 0.3);
        let at = Vec2::from_angle(a) * (24.0 + 68.0 * share.powf(0.75));
        let n = seed + i as u32;
        let on_path = (at.x.abs() - PATH.0).abs() < if at.y.abs() < 45.0 { 7.6 } else { 9.0 };
        let close = taken.iter().any(|(q, r)| q.distance(at) < *r);
        // They stand in groups, with meadows between them.
        let meadow = waves(at + shift, 15.0) < 0.5;
        if meadow || on_path || close || ground.outside(at) < 6.0 || water.depth(at) > -6.0 {
            continue;
        }
        // Few trees between the plot and the lake.
        if at.x.signum() == lake && at.x.abs() < 40.0 && at.y.abs() < 30.0 {
            continue;
        }
        let away = (at.abs() - half).max(Vec2::ZERO).length();
        let h = 4.6 + 7.4 * set.rng.unit().powf(0.7);
        let detail = if away < 22.0 { 4 } else { 2 };
        let tree = if n.is_multiple_of(5) && !matches!(leafy, Trees::Autumn) {
            nature::fir(h * 1.2, n, greens(Trees::Pines, n), 3 + detail / 4, 6)
        } else if matches!(leafy, Trees::Palms) && n.is_multiple_of(3) && away < 45.0 {
            nature::palm(h, n, greens(leafy, n))
        } else {
            nature::round(h, n, greens(leafy, n), detail)
        };
        set.put(&tree, on(at, ground.height(at) - 0.2), a, 1.0);
        if i % 3 == 0 {
            let at = at + Vec2::from_angle(a * 3.0) * 2.4;
            let bush = nature::bush(Vec3::new(1.2, 0.8, 1.0), n, greens(leafy, n));
            set.put_small(&bush, on(at, ground.height(at)), a, 1.0);
        }
    }
}
