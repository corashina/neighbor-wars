//! Two goats eat a wooden wall, one piece after the other. Brick is safe, so at a brick house they
//! eat the pile of planks instead. Scared away in time, they leave the pile as it was.

use glam::Vec3;
use wars_core::Owner;

use super::{Doing, Pack, RUN_CLEAR, heading};
use crate::{Context, Effect, Loot, Moment, Order, STEP, World};

pub const SPEED: f32 = 2.6;
/// They stand this far from the wall, in metres.
const ARM: f32 = 0.9;
/// Seconds between two bites, and bites until they are full.
const CHEW: f32 = 1.5;
const FULL: u32 = 10;
/// They walk along the wall for the next piece, but not farther than this in metres.
const STROLL: f32 = 1.8;
/// In a special move they run their horns into any wall, with this many joules.
const BUTT: f32 = 16000.0;
/// Seconds between two of these, and how many there are until they are tired.
const RUNS_UP: f32 = 1.2;
const BUTTS: u32 = 8;
/// The middle of a goat is this far from the other one, to each side, in metres.
const APART: f32 = 0.6;
/// They look for a wall this far behind the middle of the garden, in metres.
const DEEP: f32 = 9.0;
/// Bites until the pile of planks is gone.
const PILE: u32 = 6;

/// Where they stand to eat the wall that is closest to the mark.
pub fn place(world: &dyn World, side: Owner, mark: Vec3) -> Option<Vec3> {
    let wall = world.wood(side, mark)?;
    Some((wall.at + wall.out * ARM).with_y(0.0))
}

/// The pile of planks on this side, while there is one.
pub fn pile(loot: &[Loot], side: Owner) -> Option<Loot> {
    let mut there = loot.iter().filter(|one| one.owner == side);
    there.find(|one| one.item.is_none()).copied()
}

/// Where they stand to eat the pile: on the side of the fence.
pub fn place_at(pile: &Loot) -> Vec3 {
    (pile.at - Vec3::Z * (pile.owner.sign() * ARM)).with_y(0.0)
}

/// Where the wall of any kind stands that is closest to the mark, felt at the height of a goat from
/// the lawn. None of them go where a room is about to fall.
fn wall_near(world: &dyn World, side: Owner, mark: Vec3, shaky: Option<Vec3>) -> Option<Vec3> {
    /// Tries to each side, and metres between two of them.
    const TRIES: i32 = 5;
    const STRIDE: f32 = 0.9;
    let look = |n: i32| {
        let from = Vec3::new(n as f32 * STRIDE, 0.8, 5.0 * side.sign());
        world.ray(from, from + Vec3::Z * (side.sign() * DEEP))
    };
    let far = |at: &Vec3| (*at - mark).with_y(0.0).length();
    let walls = (-TRIES..=TRIES).filter_map(look);
    walls
        .filter(|at| shaky.is_none_or(|shaky| (*at - shaky).with_y(0.0).length() > RUN_CLEAR))
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// Where they stand to butt the wall that is closest to the mark.
pub fn place_before(
    world: &dyn World,
    side: Owner,
    mark: Vec3,
    shaky: Option<Vec3>,
) -> Option<Vec3> {
    let wall = wall_near(world, side, mark, shaky)?;
    Some((wall - Vec3::Z * (side.sign() * ARM)).with_y(0.0))
}

/// Runs the horns into the wall. Once it is down they go to the next one.
fn butt(goats: &mut Pack, cx: &mut Context) {
    let side = goats.owner.other();
    let shaky = goats.shaky.take();
    if goats.seconds + STEP / 2.0 < RUNS_UP && shaky.is_none() {
        return;
    }
    goats.seconds = 0.0;
    let direction = Vec3::Z * side.sign();
    // Both goats at once.
    let feel = |aside: f32| {
        let from = goats.goal.with_y(0.8) + Vec3::X * aside;
        let wall = cx.world.ray(from, from + direction * (ARM + 0.5));
        wall.filter(|_| shaky.is_none())
    };
    let mut walls = [feel(-APART), feel(APART)];
    if walls == [None; 2] {
        walls[0] = feel(0.0);
    }
    if walls == [None; 2] {
        return match place_before(cx.world, side, goats.goal, shaky) {
            Some(next) if next.distance(goats.goal) > 0.1 => {
                goats.goal = next;
                goats.set(Doing::Coming);
            }
            _ => goats.set(Doing::GoingHome),
        };
    }
    goats.yaw = heading(direction);
    goats.count += 1;
    for at in walls.into_iter().flatten() {
        cx.orders.push(Order::Hit {
            owner: goats.owner,
            at,
            direction,
            energy: BUTT,
        });
        cx.happens(goats.item, Moment::Works, at);
    }
    if goats.count == BUTTS {
        goats.set(Doing::GoingHome);
    }
}

fn eat_pile(goats: &mut Pack, pile: Loot, there: &[Loot], cx: &mut Context) {
    if !there.contains(&pile) {
        return goats.set(Doing::GoingHome);
    }
    goats.yaw = heading(pile.at - goats.at);
    goats.count += 1;
    cx.happens(goats.item, Moment::Works, pile.at);
    if goats.count == PILE {
        cx.effects.push(Effect::Steal(pile));
        goats.set(Doing::GoingHome);
    }
}

pub fn work(goats: &mut Pack, there: &[Loot], cx: &mut Context) {
    if goats.butts {
        return butt(goats, cx);
    }
    if goats.seconds + STEP / 2.0 < (goats.count + 1) as f32 * CHEW {
        let near = goats.goal - goats.at;
        goats.at += near.clamp_length_max(SPEED * 0.4 * STEP);
        return;
    }
    if let Some(pile) = goats.loot {
        return eat_pile(goats, pile, there, cx);
    }
    let mouth = goats.goal.with_y(0.8);
    let near = |at: Vec3| (at - mouth).with_y(0.0).length() <= ARM + STROLL;
    let wall = cx.world.wood(goats.owner.other(), mouth);
    let Some(wall) = wall.filter(|wall| near(wall.at)) else {
        return goats.set(Doing::GoingHome);
    };
    goats.goal = (wall.at + wall.out * ARM).with_y(0.0);
    goats.yaw = heading(-wall.out);
    goats.count += 1;
    cx.orders.push(Order::Bite {
        at: wall.at,
        direction: -wall.out,
    });
    cx.happens(goats.item, Moment::Works, wall.at);
    if goats.count == FULL + cx.tuning.amount {
        goats.set(Doing::GoingHome);
    }
}
