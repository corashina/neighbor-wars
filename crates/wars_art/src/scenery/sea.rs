//! A small place at the sea. A beach lies on one side of the plot and bends around behind the
//! neighbour. Houses climb a hill on the other side.

use super::ground::{EDGE, Ground, ease};
use super::kit::{self, House};
use super::nature::{self, greens};
use super::plain::birds;
use super::shore;
use super::street::{BACK, KERB, Lot, PAVEMENT, lamps, lot, parked, passing, roads, smoke};
use super::water::Water;
use super::{Motion, Set, facing, on};
use crate::garden::Trees;
use crate::palette as p;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

/// The road at the beach ends here, before it gets to the water.
const ROAD_END: f32 = -62.0;

pub fn build(set: &mut Set) {
    // The sea is on this side.
    let s = if set.chance(0.5) { 1.0 } else { -1.0 };
    let bay = set.rng.range(-2.0, 2.0);
    let coast = [
        (40.0, 118.0),
        (38.0 + bay, 62.0),
        (37.0 - bay, 24.0),
        (36.0 + bay, -14.0),
        (35.0, -46.0),
        (27.0, -67.0),
        (8.0, -78.0),
        (-12.0, -86.0 + bay),
        (-34.0, -98.0),
        (-60.0, -118.0),
    ]
    .map(|(x, z)| Vec2::new(s * x, z));
    let ground = Ground {
        slope: [44.0, 92.0],
        rise: 13.0,
        water: Some(Water::sea(&coast, s)),
        ..Ground::flat(&set.around)
    };
    let sand = p::SOIL_SAND.mix(p::PATH_STONE, 0.35);
    let Some(water) = &ground.water else { return };
    // Grass gets thin near the beach.
    ground.lay(&mut set.still, &|at, c| {
        c.mix(sand, 0.85 * ease(-24.0, -12.0, water.depth(at)))
    });
    water.lay(&mut set.still, &ground, sand, true);
    roads(set, &ground, [ROAD_END, EDGE]);
    lamps(set, &[-1.0, 1.0]);
    parked(set);
    passing(set, -s, None);
    let seed = (set.rng.unit() * 9000.0) as u32;
    village(set, &ground, s, seed);
    beach(set, &ground, water, s, seed);
    landmarks(set, s, seed);
    boats(set, s);
    birds(set, FRAC_PI_2 - s * 2.4, p::EYE_WHITE);
}

/// Houses along the road away from the sea, and more of them up the hill.
fn village(set: &mut Set, ground: &Ground, s: f32, seed: u32) {
    let back = set.around.half.y + BACK;
    let row = KERB + PAVEMENT;
    let shop = (set.rng.unit() * 3.0) as usize + 1;
    let mut lots: Vec<(Vec2, Vec2)> = (0..5)
        .map(|i| {
            let z = (i as f32 - 2.0) * 15.6;
            (Vec2::new(-s * row, z), Vec2::new(-s, 0.0))
        })
        .collect();
    lots.extend([-1.0f32, 0.0, 1.0].map(|i| (Vec2::new(i * 15.0, back + PAVEMENT), Vec2::Y)));
    for (i, (at, away)) in lots.into_iter().enumerate() {
        let place = Lot {
            at,
            away,
            near: i < 5,
        };
        let seed = seed + i as u32;
        if i == shop {
            let front = place.at(0.0, 4.0);
            let shop = kit::shop(seed, set.around.dark);
            set.put(&shop, on(front, 0.0), place.yaw(), 1.0);
            continue;
        }
        let (house, foot) = lot(set, &place, seed);
        if i == shop + 1 && house.chimney {
            smoke(set, house.smoke_from(), foot, place.yaw());
        }
    }
    // White houses with a view of the sea.
    for i in 0..17u32 {
        let ring = i % 2;
        let z = (i as f32 - 8.0) * 9.4 + set.rng.range(-1.5, 1.5);
        let x = 47.0 + 17.0 * ring as f32 + set.rng.range(-2.0, 2.0) - 0.05 * z.abs();
        let at = Vec2::new(-s * x, z);
        let house = House {
            wall: (
                [p::WALL_WHITE, p::TRIM_CREAM, p::WALL_WHITE, p::WALL_BUTTER][i as usize % 4],
                crate::mesh::Material::Plaster,
            ),
            tiles: [p::ROOF_BRICK, p::PIPE_COPPER, p::ROOF_SEA][i as usize % 3],
            garage: 0.0,
            ..House::any(seed + 60 + i, 1.0, set.around.dark)
        };
        let y = ground.height(at) - 0.2;
        let yaw = facing(at, Vec2::new(0.0, z - 6.0));
        set.put(&house.build(false), on(at, y), yaw, 1.1);
        let at = at + Vec2::new(s * 6.0, 4.5);
        let h = set.rng.range(5.0, 8.0);
        let tree = nature::round(h, seed + i, greens(Trees::Leafy, seed + i), 2);
        set.put(&tree, on(at, ground.height(at) - 0.2), 0.0, 1.0);
    }
}

/// Parasols, huts and palms on the sand.
fn beach(set: &mut Set, ground: &Ground, water: &Water, s: f32, seed: u32) {
    let paints = [
        p::DOOR_RED,
        p::WALL_TEAL,
        p::WALL_BUTTER,
        p::WALL_SKY,
        p::WALL_CORAL,
    ];
    let stand = |at: Vec2| on(at, water.beach(ground, at) - 0.03);
    let to_sea = s * FRAC_PI_2;
    // Huts stand in a row with their backs to the road.
    let first = set.rng.range(-30.0, -18.0);
    for i in 0..5 {
        let at = Vec2::new(s * 26.4, first + i as f32 * 2.9);
        let c = paints[(seed as usize + i) % 5];
        set.put(&shore::beach_hut(c), stand(at), to_sea, 1.0);
    }
    for i in 0..16 {
        let z = -48.0 + i as f32 * 5.6 + set.rng.range(-1.4, 1.4);
        let hut = (z - first - 5.8).abs() < 8.5;
        let x = set.rng.range(if hut { 30.0 } else { 26.5 }, 32.5);
        // The pier and the wheel need their place.
        if (z - PIER).abs() < 3.5 || z < WHEEL_AT + 9.0 {
            continue;
        }
        let parasol = shore::parasol(paints[(seed as usize + i * 3) % 5]);
        let yaw = to_sea + set.rng.range(-0.5, 0.5);
        set.put(&parasol, stand(Vec2::new(s * x, z)), yaw, 1.0);
    }
    for i in 0..18u32 {
        // Along the road, and on the lawn behind the neighbour.
        let at = if i < 9 {
            Vec2::new(s * 24.7, i as f32 * 11.7 - 52.0)
        } else {
            let x = (i as f32 - 13.0) * 7.6 + set.rng.range(-2.0, 2.0);
            Vec2::new(-s * x, -set.rng.range(38.0, 66.0))
        };
        if (at.x.abs() - 17.4).abs() < 7.0 {
            continue;
        }
        let h = set.rng.range(7.5, 11.0);
        let palm = nature::palm(h, seed + i, greens(Trees::Palms, seed + i));
        set.put(&palm, stand(at), i as f32, 1.0);
    }
    let grass = [p::HEDGE.mix(p::HAY, 0.5), p::GRASS.mix(p::HAY, 0.5)];
    for i in 0..40u32 {
        let (at, sea) = water.shore(set.rng.range(0.2, 0.85));
        let at = at - sea * set.rng.range(8.0, 15.0);
        if at.x.abs() < KERB + 3.0 && at.y > ROAD_END - 3.0 {
            continue;
        }
        let k = set.rng.range(0.5, 1.0);
        let tuft = nature::bush(Vec3::new(0.9, 0.5, 0.7) * k, seed + i, grass);
        set.put_small(&tuft, stand(at), i as f32, 1.0);
    }
    for i in 0..3 {
        let (at, sea) = water.shore(0.3 + 0.09 * i as f32 + set.rng.range(0.0, 0.03));
        let boat = shore::row_boat(paints[(seed as usize + i) % 5]);
        let yaw = facing(at, at + sea) + 0.4;
        set.put(&boat, stand(at - sea * 3.0) + Vec3::Y * 0.3, yaw, 1.15);
    }
}

/// Where the pier and the big wheel are, along z.
const PIER: f32 = 5.0;
const WHEEL_AT: f32 = -42.0;

fn landmarks(set: &mut Set, s: f32, seed: u32) {
    let pier = Vec2::new(s * 31.0, PIER);
    set.put(&shore::pier(26.0), on(pier, -0.2), s * FRAC_PI_2, 1.0);
    // The wheel shows its face to the plot.
    let foot = on(Vec2::new(s * 29.5, WHEEL_AT), 0.0);
    let yaw = facing(Vec2::new(foot.x, foot.z), Vec2::new(0.0, 14.0)) + s * 0.35;
    set.put(&shore::wheel_stand(), foot, yaw, 1.0);
    let motion = Motion::Spin {
        at: foot + shore::AXLE,
        yaw,
        seconds: 80.0,
    };
    set.put_moving(&shore::wheel(set.around.dark), motion);
    let tower = Vec2::new(s * 47.0, -84.0);
    set.put(
        &shore::lighthouse(),
        on(tower, 1.2),
        facing(tower, Vec2::ZERO),
        1.35,
    );
    for i in 0..9u32 {
        let a = i as f32 * 2.4;
        let at = tower + Vec2::from_angle(a) * (1.0 + 0.62 * i as f32);
        let r = 3.6 - 0.24 * i as f32;
        let rock = nature::rock(r, seed + i, p::SOIL_GRAVEL.mix(p::METAL_DARK, 0.25));
        set.put(&rock, on(at, -0.9), a, 1.0);
    }
    // Islands in the haze. They throw no shadow.
    for (i, a) in [0.15f32, 0.75, 1.15].into_iter().enumerate() {
        let a = a + set.rng.range(-0.12, 0.12);
        let at = Vec2::new(s * a.cos(), -a.sin()) * 142.0;
        let green = set.around.land.far.mix(p::ROOF_SLATE, 0.45);
        let island = shore::island(set.rng.range(13.0, 24.0), seed + i as u32, green);
        let turn = facing(at, Vec2::ZERO);
        let place =
            Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(turn), on(at, -0.5));
        set.still.append_at(&island, place);
    }
}

fn boats(set: &mut Set, s: f32) {
    let sails = [p::DOOR_RED, p::WALL_BUTTER, p::WALL_TEAL, p::WALL_NAVY];
    for (i, (x, z, r)) in [
        (68.0, -34.0, 9.0),
        (80.0, 8.0, 12.0),
        (66.0, 34.0, 8.0),
        (40.0, -112.0, 11.0),
    ]
    .into_iter()
    .enumerate()
    {
        let motion = Motion::Float {
            middle: Vec3::new(s * x, -0.15, z),
            size: Vec2::new(r * 0.6, r),
            seconds: 150.0 + 20.0 * i as f32,
            late: set.rng.range(0.0, 150.0),
        };
        set.put_moving(&shore::sail_boat(sails[i]), motion);
    }
}
