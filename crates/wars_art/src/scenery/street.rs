//! A village street. Roads run around the whole plot, and houses with gardens stand on the other
//! side of them.

use super::ground::{EDGE, Ground};
use super::kit::{self, House};
use super::nature::{self, greens};
use super::{Motion, Set, facing, on};
use crate::mesh::{Material, Mesh, Surface};
use crate::palette::{self as p, Rgb};
use glam::{Vec2, Vec3};

/// The far kerb of the roads beside the plot, in metres from the middle. Trucks and cranes need all
/// of it, and cars that only pass by keep to the lane at [`PASSING`].
pub const KERB: f32 = 22.0;
pub const PASSING: f32 = 20.3;
/// Width of the pavement.
pub const PAVEMENT: f32 = 1.9;
/// From the fence behind a garden to the far kerb of the road there.
pub const BACK: f32 = 7.4;
/// From the pavement to the front of a house.
const GARDEN: [f32; 2] = [4.6, 7.0];

pub fn build(set: &mut Set) {
    let half = set.around.half;
    let ground = Ground {
        slope: [62.0, 96.0],
        rise: 8.0,
        ..Ground::flat(&set.around)
    };
    // The roads behind both gardens are narrower.
    let back = half.y + BACK;
    ground.lay(&mut set.still, &|_, c| c);
    roads(set, &ground, [-EDGE, EDGE]);

    let row = KERB + PAVEMENT;
    let mut seed = (set.rng.unit() * 9000.0) as u32;
    let mut next = || {
        seed += 1;
        seed
    };
    // One house in the street is a shop, and one lot is a playground.
    let mut lots: Vec<(Vec2, Vec2)> = Vec::new();
    for side in [-1.0f32, 1.0] {
        for i in 0..5 {
            let z = (i as f32 - 2.0) * 15.6;
            lots.push((Vec2::new(side * row, z), Vec2::new(side, 0.0)));
        }
        for i in 0..3 {
            let x = (i as f32 - 1.0) * 15.0;
            lots.push((Vec2::new(x, side * (back + PAVEMENT)), Vec2::new(0.0, side)));
        }
    }
    let special = (set.rng.unit() * 10.0) as usize;
    let park = (special + 3 + (set.rng.unit() * 5.0) as usize) % 16;
    let mut smoking = 0;
    for (number, (at, away)) in lots.into_iter().enumerate() {
        let shift = away.perp() * set.rng.range(-1.2, 1.2);
        let place = Lot {
            at: at + shift,
            away,
            // Your own back garden hides most of what is behind it.
            near: at.y > -back,
        };
        if number == special {
            let depth = 3.4 + 0.6;
            let shop = kit::shop(next(), set.around.dark);
            let foot = place.at(0.0, depth);
            set.put(&shop, on(foot, 0.0), place.yaw(), 1.0);
        } else if number == park {
            playground(set, &place, next());
        } else {
            let (house, foot) = lot(set, &place, next());
            if house.chimney && smoking < 2 && number % 5 == 1 {
                smoking += 1;
                smoke(set, house.smoke_from(), foot, place.yaw());
            }
        }
    }
    behind(set, &ground, back, next());
    lamps(set, &[-1.0, 1.0]);
    parked(set);
    for s in [-1.0, 1.0] {
        passing(set, s, None);
    }
}

/// A piece of land at the pavement.
pub struct Lot {
    /// The middle of its edge at the pavement.
    pub at: Vec2,
    /// Points away from the road.
    pub away: Vec2,
    /// Shown with everything that one only sees nearby.
    pub near: bool,
}

impl Lot {
    /// `x` to the side, as seen from the road, and `z` away from it.
    pub fn at(&self, x: f32, z: f32) -> Vec2 {
        self.at + self.away * z + self.away.perp() * x
    }

    /// Turns the front of a thing to the road.
    pub fn yaw(&self) -> f32 {
        facing(self.away, Vec2::ZERO)
    }
}

/// Smoke comes out of a chimney at `from`, on a thing that stands at `foot`.
pub fn smoke(set: &mut Set, from: Vec3, foot: Vec2, yaw: f32) {
    let at = set.apart(on(foot, 0.0)) + glam::Quat::from_rotation_y(yaw) * from;
    set.chimneys.push(at);
}

/// A house with its garden. Returns the house and where it stands.
pub fn lot(set: &mut Set, place: &Lot, seed: u32) -> (House, Vec2) {
    let tall = set.around.land.houses;
    let house = House::any(seed, tall, set.around.dark);
    let front = set.rng.range(GARDEN[0], GARDEN[1]) + house.deep * 0.5;
    let shift = -house.garage * 1.4;
    let foot = place.at(shift, front);
    set.put(&house.build(place.near), on(foot, 0.0), place.yaw(), 1.0);
    let tones = greens(set.around.trees, seed);
    let yaw = place.yaw();
    // What divides the garden from the pavement, with a gap for the path.
    let kind = set.rng.unit();
    let color = set.pick(&[p::TRIM_CREAM, p::WOOD_LIGHT, p::WALL_WHITE]);
    for (x, long) in [(-4.4, 4.8), (4.4, 4.8)] {
        let at = on(place.at(x, 0.5), 0.0);
        if kind < 0.45 {
            set.put(&nature::hedge(long, 0.95, 0.8, tones), at, yaw, 1.0);
        } else if kind < 0.8 {
            set.put(&kit::fence(long, place.near, color), at, yaw, 1.0);
        }
    }
    // The path to the door, and the way to the garage.
    let stone = Surface::new(set.pick(&[p::PATH_STONE, p::CONCRETE]), Material::Grit);
    let flat = |m: &mut Mesh, x: f32, w: f32, to: f32| {
        let q = [(-w, 0.0), (w, 0.0), (w, to), (-w, to)];
        m.panel(q.map(|(a, z)| on(place.at(x + a, z), 0.04)), stone);
    };
    flat(&mut set.still, 0.0, 0.6, front - house.deep * 0.5 + 0.3);
    if house.garage != 0.0 {
        // Seen from the road, left and right change places.
        let x = shift - house.garage * (house.wide * 0.5 + 1.75);
        flat(&mut set.still, x, 1.4, front);
        if set.chance(0.7) {
            let car = kit::car(seed + 3, set.around.dark);
            set.put(
                &car,
                on(place.at(x, front - house.deep * 0.5 - 2.6), 0.04),
                yaw,
                1.0,
            );
        }
    }
    // Trees beside and behind the house.
    let (left, detail) = (set.chance(0.5), 4);
    let side = if left { -1.0 } else { 1.0 };
    let h = set.rng.range(5.0, 7.6);
    let tree = nature::round(h, seed, tones, detail);
    let deep = set.rng.range(2.4, 9.5);
    set.put(&tree, on(place.at(side * 6.6, deep), 0.0), seed as f32, 1.0);
    for x in [-side * 5.0, side * 3.0] {
        let h = set.rng.range(6.0, 9.5);
        let other = greens(set.around.trees, seed + x as u32 + 50);
        let tree = nature::round(h, seed + 7, other, 2);
        set.put(
            &tree,
            on(place.at(x, front + house.deep * 0.5 + 3.5), 0.0),
            x,
            1.0,
        );
    }
    // Bushes along the wall, and small things at the pavement.
    for x in [-2.6, 2.4] {
        let size = Vec3::new(0.9, 0.55, 0.6) * set.rng.range(0.8, 1.3);
        let at = on(place.at(shift + x, front - house.deep * 0.5 - 0.6), 0.0);
        set.put_small(&nature::bush(size, seed, tones), at, yaw, 1.0);
    }
    let paint: [Rgb; 3] = [p::DOOR_RED, p::WALL_NAVY, p::WALL_SKY];
    let c = set.pick(&paint);
    set.put_small(&kit::letter_box(c), on(place.at(1.2, 0.2), 0.0), yaw, 1.0);
    if place.near {
        for i in 0..2 {
            let bin = kit::bin([p::HEDGE, p::WALL_NAVY][i]);
            let at = place.at(-side * (3.4 + 0.9 * i as f32), 1.4);
            set.put_small(&bin, on(at, 0.0), yaw + 0.3 * i as f32, 1.0);
        }
    }
    (house, foot)
}

fn playground(set: &mut Set, place: &Lot, seed: u32) {
    let tones = greens(set.around.trees, seed);
    let sand = Surface::new(p::SOIL_SAND, Material::Grit);
    let q = [(-3.0, 3.0), (3.0, 3.0), (3.0, 8.0), (-3.0, 8.0)];
    set.still
        .panel(q.map(|(x, z)| on(place.at(x, z), 0.04)), sand);
    set.put(
        &kit::swing(),
        on(place.at(-0.4, 5.5), 0.0),
        place.yaw() + 0.3,
        1.0,
    );
    for (i, (x, z)) in [
        (-6.0, 3.5),
        (5.6, 4.5),
        (-4.5, 11.0),
        (3.5, 12.5),
        (6.4, 10.0),
    ]
    .into_iter()
    .enumerate()
    {
        let h = set.rng.range(6.0, 9.0);
        let tree = nature::round(h, seed + i as u32, tones, 4);
        set.put(&tree, on(place.at(x, z), 0.0), i as f32, 1.0);
    }
    let fence = kit::fence(5.2, false, p::WOOD_LIGHT);
    for x in [-4.4, 4.4] {
        set.put(&fence, on(place.at(x, 0.5), 0.0), place.yaw(), 1.0);
    }
}

/// Asphalt all around the plot, with a pavement on its far side. The roads beside the plot reach
/// from one of `ends` to the other, along z.
pub fn roads(set: &mut Set, ground: &Ground, ends: [f32; 2]) {
    let half = set.around.half;
    let back = half.y + BACK;
    let asphalt = Surface::new(p::METAL_DARK.mix(p::CONCRETE, 0.30), Material::Grit);
    let slabs = Surface::new(p::CONCRETE.mix(p::PATH_STONE, 0.4), Material::Grit);
    let line = Surface::new(p::TRIM_CREAM.shade(0.95), Material::Soft);
    let m = &mut set.still;
    let v = Vec2::new;
    let from = half.x + 0.7;
    for s in [-1.0f32, 1.0] {
        let (middle, wide) = ((from + KERB) * 0.5 * s, KERB - from);
        ground.straight(
            m,
            v(middle, ends[0]),
            v(middle, ends[1]),
            12.0,
            (wide, 0.03, asphalt),
        );
        let x = s * (KERB + PAVEMENT * 0.5);
        // The pavement stops where a road crosses it.
        for (a, b) in [(ends[0], -back), (-back, back), (back, ends[1])] {
            ground.straight(m, v(x, a), v(x, b), 14.0, (PAVEMENT, 0.10, slabs));
        }
        let z = s * (half.y + back + 0.6) * 0.5;
        ground.straight(
            m,
            v(-from, z),
            v(from, z),
            9.0,
            (back - half.y - 0.6, 0.035, asphalt),
        );
        let z = s * (back + PAVEMENT * 0.5);
        ground.straight(m, v(-from, z), v(from, z), 9.0, (PAVEMENT, 0.10, slabs));
        // Dashes in the middle.
        for i in -14..=14 {
            let z = i as f32 * 4.6;
            if z < ends[0] || z > ends[1] {
                continue;
            }
            let q = v(s * 18.5, z);
            ground.straight(m, q - v(0.0, 1.0), q + v(0.0, 1.0), 2.0, (0.16, 0.05, line));
        }
        for i in -2..=2 {
            let q = v(i as f32 * 4.6, s * (half.y + back + 0.6) * 0.5);
            ground.straight(
                m,
                q - v(1.0, 0.0),
                q + v(1.0, 0.0),
                2.0,
                (0.16, 0.055, line),
            );
        }
        // A crossing for people on foot.
        for i in 0..8 {
            let q = v(s * (from + 0.8 + i as f32 * 1.06), -s * (half.y - 2.0));
            ground.straight(m, q - v(0.0, 1.4), q + v(0.0, 1.4), 3.0, (0.55, 0.05, line));
        }
    }
}

/// Roofs and trees behind the first row of houses, and a church.
fn behind(set: &mut Set, ground: &Ground, back: f32, seed: u32) {
    let tall = set.around.land.houses;
    let church = set.rng.range(0.0, 3.0) as usize;
    let mut i = 0u32;
    for ring in 0..2 {
        let (x, z) = (47.0 + 19.0 * ring as f32, back + 25.0 + 19.0 * ring as f32);
        let count = 11 - ring * 2;
        for k in 0..count {
            let a = (k as f32 + set.rng.range(0.1, 0.9)) / count as f32 * std::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            // Around a rectangle, but with round corners.
            let at = Vec2::new(
                c.signum() * c.abs().powf(0.6) * x,
                s.signum() * s.abs().powf(0.6) * z,
            );
            // The roads go on to the hills.
            if (at.x.abs() - 17.5).abs() < 9.5 {
                continue;
            }
            i += 1;
            let y = ground.height(at) - 0.2;
            if ring == 0 && k as usize == church * 4 + 1 {
                set.put(
                    &kit::church(set.around.dark),
                    on(at, y),
                    facing(at, Vec2::ZERO) + 0.5,
                    1.0,
                );
                continue;
            }
            let house = House::any(seed + 100 + i, tall, set.around.dark);
            set.put(&house.build(false), on(at, y), facing(at, Vec2::ZERO), 1.05);
        }
    }
    for k in 0..44 {
        let a = (k as f32 + set.rng.unit()) / 44.0 * std::f32::consts::TAU;
        let r = set.rng.range(43.0, 92.0);
        let at = Vec2::new(a.cos(), a.sin()) * r;
        if (at.x.abs() - 17.5).abs() < 7.5 || (at.y.abs() - back).abs() < 6.0 && at.x.abs() < 28.0 {
            continue;
        }
        let tones = greens(set.around.trees, seed + k);
        let h = set.rng.range(6.0, 10.5);
        let tree = nature::round(h, seed + k, tones, if r < 60.0 { 3 } else { 2 });
        let at = on(at, ground.height(at) - 0.2);
        if r > 60.0 && k % 2 == 0 {
            set.put_small(&tree, at, a, 1.0);
        } else {
            set.put(&tree, at, a, 1.0);
        }
    }
}

/// Lamps along the roads on these sides, -1 and 1, and behind both gardens.
pub fn lamps(set: &mut Set, sides: &[f32]) {
    let back = set.around.half.y + BACK;
    let lamp = kit::lamp(set.around.dark);
    let x = KERB + 0.5;
    for &s in sides {
        for i in -2..=2 {
            let at = Vec2::new(s * x, i as f32 * 15.6 + 7.8);
            set.put(&lamp, on(at, 0.1), facing(at, Vec2::new(0.0, at.y)), 1.0);
        }
    }
    for s in [-1.0f32, 1.0] {
        let at = Vec2::new(s * 7.5, s * (back + 0.5));
        set.put(&lamp, on(at, 0.1), facing(at, Vec2::new(at.x, 0.0)), 1.0);
    }
}

/// Cars that stand at the kerb behind both gardens.
pub fn parked(set: &mut Set) {
    let back = set.around.half.y + BACK;
    for s in [-1.0f32, 1.0] {
        for i in 0..2 {
            let x = (i as f32 - 0.5) * 13.0 + set.rng.range(-3.0, 3.0);
            let car = kit::car((set.rng.unit() * 97.0) as u32, set.around.dark);
            let yaw = std::f32::consts::FRAC_PI_2 * if set.chance(0.5) { 1.0 } else { -1.0 };
            set.put(&car, Vec3::new(x, 0.04, s * (back - 1.1)), yaw, 1.0);
        }
    }
}

/// Something that passes now and then on the side `s`, a car if nothing else.
pub fn passing(set: &mut Set, s: f32, other: Option<Mesh>) {
    let car = kit::car((set.rng.unit() * 97.0) as u32, set.around.dark);
    // They keep to the right.
    let end = |k: f32| Vec3::new(s * PASSING, 0.04, k * 95.0);
    let motion = Motion::Drive {
        from: end(s),
        to: end(-s),
        seconds: 21.0,
        round: set.rng.range(38.0, 60.0),
        late: set.rng.range(0.0, 60.0),
    };
    set.put_moving(&other.unwrap_or(car), motion);
}
