//! The street with all houses, as the player sees it when picking one.

use crate::screens::HouseCard;
use wars_gear::Progress;

/// The id of the house that is the player's own in every fight.
pub const YOURS: &str = "brick_cottage";

/// Whether the player has beaten the neighbour in this house.
pub fn is_down(house: &HouseCard, progress: &Progress) -> bool {
    progress.house(&house.id).is_some_and(|past| past.completed)
}

/// The first house still standing, which is the one to play next. `None` once all are down.
pub fn next(houses: &[HouseCard], progress: &Progress) -> Option<usize> {
    houses
        .iter()
        .position(|house| !house.locked && !is_down(house, progress))
}

/// The house whose strip is open: what the player has picked, or the next one, or the last one of a
/// street that lies flat.
pub fn open(houses: &[HouseCard], progress: &Progress, picked: Option<usize>) -> usize {
    picked
        .or_else(|| next(houses, progress))
        .unwrap_or(houses.len().saturating_sub(1))
}
