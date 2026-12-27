//! Combos: coins for hitting one place of the other house with several tools, one soon after the
//! other. So it pays to aim where somebody has just opened the house, and to plan which tool goes
//! next.

use glam::Vec3;
use wars_core::Owner;

use crate::{Event, Item, Load, Order, STEP, auto, over};

/// Coins for the second, the third and every later tool.
const COINS: [u32; 3] = [10, 15, 25];
/// A side gets no more than this in one fight, or whoever leads would call one plane after another.
const MOST_COINS: u32 = 100;
/// Seconds for the next tool.
const LASTS: f32 = 10.0;
/// To the side and up or down from the first hit, in metres. A room is about 4 m wide. How deep in the
/// house it was does not count: what flies through a fresh hole hits the same place for the player.
const NEAR: [f32; 2] = [2.5, 3.0];

/// What hits a house. Things that come from the same tool are the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum With {
    Thrown(Load),
    Item(Item),
}

impl With {
    /// `None` for a tennis ball, because nobody aims it at a wall.
    fn thrown(load: Load) -> Option<Self> {
        Some(Self::Thrown(match load {
            Load::TennisBall => return None,
            Load::Bathtub => Load::Piano,
            Load::Shard => Load::Gnome,
            other => other,
        }))
    }

    /// There is always another rock, so it can go on with a combo but not begin one.
    fn begins(self) -> bool {
        self != Self::Thrown(Load::Rock)
    }
}

#[derive(Debug)]
struct Combo {
    at: Vec3,
    with: Vec<With>,
    left: f32,
}

/// The combos of both sides, by [`Owner::index`].
#[derive(Debug, Default)]
pub(crate) struct Combos {
    open: [Vec<Combo>; 2],
    pub coins: [u32; 2],
}

impl Combos {
    pub fn step(&mut self) {
        for combo in &mut self.open {
            combo.retain_mut(|one| {
                one.left -= STEP;
                !over(one.left)
            });
        }
    }

    /// Something of `owner` that flew or ran has hit the other house.
    pub fn landed(&mut self, owner: Owner, load: Load, at: Vec3) -> Option<Event> {
        self.hit(owner, With::thrown(load)?, at)
    }

    /// The same for a tool that does its work without sending anything, by what it asks for.
    pub fn works(&mut self, owner: Owner, item: Item, order: &Order) -> Option<Event> {
        let at = match *order {
            Order::Hit { at, .. } | Order::Soak { at, .. } | Order::Bite { at, .. } => at,
            Order::Burn { to, .. } => to,
            // Below the footings.
            Order::Undermine { corner, .. } => corner.with_y(1.0),
            _ => return None,
        };
        // The lawn before the house is not a part of it.
        auto::in_house(at, owner.other()).then(|| self.hit(owner, With::Item(item), at))?
    }

    fn hit(&mut self, owner: Owner, with: With, at: Vec3) -> Option<Event> {
        let open = &mut self.open[owner.index()];
        let near = |one: &&mut Combo| {
            let away = (one.at - at).abs();
            away.x < NEAR[0] && away.y < NEAR[1]
        };
        let Some(combo) = open.iter_mut().find(near) else {
            if with.begins() {
                open.push(Combo {
                    at,
                    with: vec![with],
                    left: LASTS,
                });
            }
            return None;
        };
        if combo.with.contains(&with) {
            return None;
        }
        combo.with.push(with);
        combo.left = LASTS;
        let tools = combo.with.len();
        let had = &mut self.coins[owner.index()];
        let coins = COINS[(tools - 2).min(COINS.len() - 1)].min(MOST_COINS - *had);
        *had += coins;
        Some(Event::Combo {
            owner,
            at,
            tools: tools as u32,
            coins,
        })
    }
}
