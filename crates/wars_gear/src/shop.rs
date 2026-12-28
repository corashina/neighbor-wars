//! Buying and improving tools between fights, and choosing which ones to take along.

use crate::progress::Progress;
use std::fmt;
use wars_levels::{Campaign, Goods, GoodsKind, Improvement, Neighbour, Stock};

/// The shop with everything on its shelves.
#[derive(Debug, Clone, Default)]
pub struct Shop {
    stock: Stock,
    neighbours: Vec<Neighbour>,
    /// Only machines need a place. See [`Shop::for_free_play`].
    only_machines: bool,
}

/// What the shop has to say about one of its goods.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offer<'a> {
    /// The tool or shield.
    pub goods: &'a Goods,
    /// 0 for one that the player doesn't have, 1 for a new one, and 1 more for each improvement.
    pub level: u8,
    /// What the player can do about it.
    pub state: OfferState<'a>,
}

/// What the player can do about one of the goods.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OfferState<'a> {
    /// It is not for sale yet.
    Locked(Lock<'a>),
    /// The player has the coins.
    ForSale {
        /// Price of the tool, or of its next improvement.
        price: u32,
    },
    /// The player has too few coins.
    TooExpensive {
        /// Price of the tool, or of its next improvement.
        price: u32,
        /// Coins that are missing.
        missing: u32,
    },
    /// There is nothing left to improve.
    Finished,
}

/// What the player has to do before something is for sale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lock<'a> {
    /// Beat the one whose favourite tool it is.
    Beat(&'a Neighbour),
    /// Beat this many more neighbours.
    BeatMore(usize),
}

/// Why something was not bought. Nothing is spent then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyError {
    /// The shop doesn't have it, or not yet.
    NotForSale,
    /// There is nothing left to improve.
    Finished,
    /// The player has too few coins.
    TooExpensive {
        /// Coins that are missing.
        missing: u32,
    },
}

impl fmt::Display for BuyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotForSale => write!(f, "not for sale"),
            Self::Finished => write!(f, "nothing left to improve"),
            Self::TooExpensive { missing } => write!(f, "{missing} coins short"),
        }
    }
}

impl std::error::Error for BuyError {}

/// Why a tool can't come along.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackError {
    /// The player doesn't have it, or it needs no place.
    NotATool,
    /// Another tool has to stay at home first.
    NoRoom,
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotATool => write!(f, "not a tool to take along"),
            Self::NoRoom => write!(f, "no room"),
        }
    }
}

impl std::error::Error for PackError {}

impl Shop {
    /// The shop of the campaign. `known` says whether the game has a tool with this id, so that
    /// nobody pays for one that is still being built.
    #[must_use]
    pub fn new(campaign: &Campaign, known: impl Fn(&str) -> bool) -> Self {
        let mut stock = campaign.stock.clone();
        stock.goods.retain(|one| known(&one.id));
        Self {
            stock,
            neighbours: campaign.neighbours.clone(),
            only_machines: false,
        }
    }

    /// The same shop for free play. Only machines need a place there, because the garden has no
    /// more room. Everything else always comes along.
    #[must_use]
    pub fn for_free_play(self) -> Self {
        Self {
            only_machines: true,
            ..self
        }
    }

    /// How many things that need a place this player takes along.
    #[must_use]
    pub fn places(&self, progress: &Progress) -> usize {
        if self.only_machines {
            self.stock.machines
        } else {
            self.stock.places(self.wins(progress))
        }
    }

    /// How many of the places can go to machines.
    #[must_use]
    pub fn machines(&self, progress: &Progress) -> usize {
        if self.only_machines {
            self.stock.machines
        } else {
            self.stock.machines_among(self.places(progress))
        }
    }

    /// The most places that anybody can have.
    #[must_use]
    pub fn most_places(&self) -> usize {
        if self.only_machines {
            self.stock.machines
        } else {
            self.stock.places(usize::MAX)
        }
    }

    /// Wins that this player still needs for one more place. `None` for somebody who has all.
    #[must_use]
    pub fn next_place(&self, progress: &Progress) -> Option<usize> {
        let wins = self.wins(progress);
        let next = self.stock.more_after.iter().find(|after| **after > wins);
        next.filter(|_| !self.only_machines)
            .map(|after| after - wins)
    }

    /// How many of the neighbours this player has beaten.
    fn wins(&self, progress: &Progress) -> usize {
        let beaten = |one: &&Neighbour| progress.house(&one.house).is_some_and(|p| p.completed);
        self.neighbours.iter().filter(beaten).count()
    }

    /// Whether one more of the goods could come along.
    #[must_use]
    pub fn has_room(&self, progress: &Progress, goods: &Goods) -> bool {
        let packed = || self.packed(progress);
        let machine = |one: &Goods| one.kind == GoodsKind::Machine;
        let full = packed().filter(|one| machine(one)).count() >= self.machines(progress);
        packed().count() < self.places(progress) && !(machine(goods) && full)
    }

    /// One of the goods.
    #[must_use]
    pub fn goods(&self, id: &str) -> Option<&Goods> {
        self.stock.goods.iter().find(|one| one.id == id)
    }

    /// Whether the player has nothing yet but could buy something, so the shop comes before the
    /// fight.
    #[must_use]
    pub fn first_choice(&self, progress: &Progress) -> bool {
        let mut offers = self.offers(progress);
        offers.clone().all(|offer| offer.level == 0)
            && offers.any(|offer| matches!(offer.state, OfferState::ForSale { .. }))
    }

    /// Everything on the shelves, also what is not for sale yet.
    pub fn offers<'a>(&'a self, progress: &'a Progress) -> impl Iterator<Item = Offer<'a>> + Clone {
        self.stock
            .goods
            .iter()
            .map(|goods| self.offer(goods, progress))
    }

    fn offer<'a>(&'a self, goods: &'a Goods, progress: &Progress) -> Offer<'a> {
        let level = level(goods, progress);
        let next = match level {
            0 => Some(goods.price),
            _ => goods
                .improvements
                .get(usize::from(level) - 1)
                .map(|better| better.price),
        };
        let lock = self.lock(goods, progress).filter(|_| level == 0);
        let state = match (lock, next) {
            (Some(lock), _) => OfferState::Locked(lock),
            (None, None) => OfferState::Finished,
            (None, Some(price)) => match price.saturating_sub(progress.money) {
                0 => OfferState::ForSale { price },
                missing => OfferState::TooExpensive { price, missing },
            },
        };
        Offer {
            goods,
            level,
            state,
        }
    }

    fn lock(&self, goods: &Goods, progress: &Progress) -> Option<Lock<'_>> {
        let beaten = |house: &str| progress.house(house).is_some_and(|past| past.completed);
        let mut lovers = self.neighbours.iter().filter(|n| n.favourite == goods.id);
        let wins = self.wins(progress);
        let more = goods.after.map(|after| after.saturating_sub(wins));
        if more == Some(0) || lovers.clone().any(|one| beaten(&one.house)) {
            return None;
        }
        // The neighbours come in a fixed order, so the first one is the closest.
        let before = |n: &Neighbour| self.neighbours.iter().position(|one| one == n);
        match (lovers.next(), more) {
            (Some(lover), Some(more)) if before(lover) >= Some(wins + more) => {
                Some(Lock::BeatMore(more))
            }
            (Some(lover), _) => Some(Lock::Beat(lover)),
            (None, more) => Some(Lock::BeatMore(more.unwrap_or(usize::MAX))),
        }
    }

    /// Buys a tool, or its next improvement, and returns its new level. A new tool comes along to
    /// the next fight if there is room.
    ///
    /// # Errors
    /// If it is not for sale or too expensive. Nothing changes then.
    pub fn buy(&self, progress: &mut Progress, id: &str) -> Result<u8, BuyError> {
        let goods = self.goods(id).ok_or(BuyError::NotForSale)?;
        let offer = self.offer(goods, progress);
        let price = match offer.state {
            OfferState::ForSale { price } => price,
            OfferState::Locked(_) => return Err(BuyError::NotForSale),
            OfferState::Finished => return Err(BuyError::Finished),
            OfferState::TooExpensive { missing, .. } => {
                return Err(BuyError::TooExpensive { missing });
            }
        };
        let level = offer.level + 1;
        progress.money -= price;
        // Or it would push out a tool that comes after it on the shelves.
        if level == 1 && self.needs_place(goods) && !self.has_room(progress, goods) {
            progress.at_home.insert(id.to_owned());
        }
        progress.tools.insert(id.to_owned(), level);
        Ok(level)
    }

    /// The tools that come along to the next fight, in the order of the shelves.
    pub fn packed<'a>(&'a self, progress: &'a Progress) -> impl Iterator<Item = &'a Goods> {
        let (mut room, mut garden) = (self.places(progress), self.machines(progress));
        self.tools(progress).filter(move |goods| {
            let machine = goods.kind == GoodsKind::Machine;
            let fits = room > 0 && (garden > 0 || !machine);
            let comes = fits && !progress.at_home.contains(&goods.id);
            room -= usize::from(comes);
            garden -= usize::from(comes && machine);
            comes
        })
    }

    /// Whether one of the goods takes one of the places. Everything else always comes along.
    #[must_use]
    pub fn needs_place(&self, goods: &Goods) -> bool {
        match goods.kind {
            GoodsKind::Family => false,
            GoodsKind::Machine => true,
            GoodsKind::Hand | GoodsKind::Call | GoodsKind::Animal | GoodsKind::Shield => {
                !self.only_machines
            }
        }
    }

    /// What the player has and what needs no place, such as the family.
    pub fn always<'a>(&'a self, progress: &'a Progress) -> impl Iterator<Item = &'a Goods> {
        self.stock
            .goods
            .iter()
            .filter(|one| !self.needs_place(one) && level(one, progress) > 0)
    }

    /// The tools that the player has and that need a place, in the order of the shelves.
    pub fn tools<'a>(&'a self, progress: &'a Progress) -> impl Iterator<Item = &'a Goods> {
        self.stock
            .goods
            .iter()
            .filter(|one| self.needs_place(one) && level(one, progress) > 0)
    }

    /// Takes a tool along, or leaves it at home if it was packed.
    ///
    /// # Errors
    /// If all places are taken, or if there is no such tool.
    pub fn pack(&self, progress: &mut Progress, id: &str) -> Result<(), PackError> {
        let packed: Vec<&str> = self.packed(progress).map(|one| one.id.as_str()).collect();
        if packed.contains(&id) {
            progress.at_home.insert(id.to_owned());
            return Ok(());
        }
        let Some(goods) = self.tools(progress).find(|one| one.id == id) else {
            return Err(PackError::NotATool);
        };
        if !self.has_room(progress, goods) {
            return Err(PackError::NoRoom);
        }
        progress.at_home.remove(id);
        Ok(())
    }

    /// Leaves everything at home that has no place. A save from the time with ten places keeps the
    /// tools for which its owner has paid the most.
    pub fn settle(&self, progress: &mut Progress) {
        let paid = |goods: &Goods| {
            let better = usize::from(level(goods, progress)).saturating_sub(1);
            let more = goods.improvements.iter().take(better).map(|one| one.price);
            goods.price + more.sum::<u32>()
        };
        let wanted = |goods: &&Goods| !progress.at_home.contains(&goods.id);
        let mut along: Vec<_> = self.tools(progress).filter(wanted).collect();
        along.sort_by_key(|goods| std::cmp::Reverse(paid(goods)));
        let (mut room, mut garden) = (self.places(progress), self.machines(progress));
        let stays = along.into_iter().filter(|goods| {
            let machine = goods.kind == GoodsKind::Machine;
            let fits = room > 0 && (garden > 0 || !machine);
            room -= usize::from(fits);
            garden -= usize::from(fits && machine);
            !fits
        });
        let stays: Vec<_> = stays.map(|goods| goods.id.clone()).collect();
        progress.at_home.extend(stays);
    }

    /// The id and the highest level of everything on the shelves.
    pub fn best(&self) -> impl Iterator<Item = (String, u8)> {
        self.stock
            .goods
            .iter()
            .map(|one| (one.id.clone(), highest(one)))
    }

    /// How much better than a new one the player's tool is.
    #[must_use]
    pub fn improvement(&self, progress: &Progress, id: &str) -> Improvement {
        self.goods(id)
            .and_then(|goods| {
                let last = usize::from(level(goods, progress)).checked_sub(2)?;
                goods.improvements.get(last).copied()
            })
            .unwrap_or(Improvement::NONE)
    }

    /// What came into the shop between two states of the progress.
    pub fn news<'a>(
        &'a self,
        before: &'a Progress,
        after: &'a Progress,
    ) -> impl Iterator<Item = &'a Goods> {
        self.stock.goods.iter().filter(|goods| {
            level(goods, after) == 0
                && self.lock(goods, before).is_some()
                && self.lock(goods, after).is_none()
        })
    }
}

/// The level that the player has, 0 for nothing.
fn level(goods: &Goods, progress: &Progress) -> u8 {
    // An old save can hold a level that no longer exists.
    let bought = progress.tools.get(&goods.id).copied().unwrap_or(0);
    bought.max(u8::from(goods.price == 0)).min(highest(goods))
}

/// The level with every improvement.
fn highest(goods: &Goods) -> u8 {
    1 + goods.improvements.len() as u8
}

#[cfg(test)]
mod tests {
    use wars_levels::Role;

    use super::*;
    use crate::progress::HouseRecord;

    fn shop() -> Shop {
        let goods = |id: &str, kind, price, after| Goods {
            id: id.to_owned(),
            name: id.to_owned(),
            about: String::new(),
            how: String::new(),
            role: Role::Attack,
            kind,
            price,
            after,
            improvements: vec![
                Improvement {
                    price: price + 10,
                    wait: 0.8,
                    ..Improvement::NONE
                },
                Improvement {
                    price: price + 20,
                    wait: 0.6,
                    ..Improvement::NONE
                },
            ],
        };
        let lives = |house: &str, favourite: &str| Neighbour {
            house: house.to_owned(),
            who: house.to_owned(),
            favourite: favourite.to_owned(),
            quarrel: String::new(),
            says: String::new(),
            beaten: String::new(),
            gloats: String::new(),
            brings: Vec::new(),
            lends: None,
            teaches: None,
        };
        Shop {
            stock: Stock {
                start_coins: 0,
                places: 2,
                more_after: Vec::new(),
                machines: 5,
                goods: vec![
                    goods("catapult", GoodsKind::Machine, 0, Some(0)),
                    goods("plane", GoodsKind::Call, 100, Some(0)),
                    goods("laser", GoodsKind::Machine, 200, None),
                    goods("dog", GoodsKind::Animal, 50, Some(2)),
                    goods("mirror", GoodsKind::Shield, 50, Some(0)),
                ],
            },
            neighbours: vec![
                lives("shed", "rocks"),
                lives("cabin", "laser"),
                lives("cottage", "dog"),
            ],
            only_machines: false,
        }
    }

    fn player(money: u32, beaten: &[&str]) -> Progress {
        let won = HouseRecord {
            completed: true,
            best_collapse_percent: 70,
            ..HouseRecord::default()
        };
        Progress {
            money,
            houses: beaten
                .iter()
                .map(|id| ((*id).to_owned(), won.clone()))
                .collect(),
            ..Progress::default()
        }
    }

    fn state<'a>(shop: &'a Shop, progress: &'a Progress, id: &str) -> OfferState<'a> {
        let mut offers = shop.offers(progress);
        offers.find(|offer| offer.goods.id == id).unwrap().state
    }

    fn packed(shop: &Shop, progress: &Progress) -> Vec<String> {
        shop.packed(progress).map(|one| one.id.clone()).collect()
    }

    #[test]
    fn a_new_player_has_what_costs_nothing() {
        let (shop, progress) = (shop(), Progress::default());
        assert_eq!(packed(&shop, &progress), ["catapult"]);
        assert_eq!(
            state(&shop, &progress, "catapult"),
            OfferState::TooExpensive {
                price: 10,
                missing: 10
            }
        );
    }

    #[test]
    fn buying_takes_the_coins_and_then_sells_the_improvements() {
        let (shop, mut progress) = (shop(), player(330, &[]));
        for (level, left, wait) in [(1, 230, 1.0), (2, 120, 0.8), (3, 0, 0.6)] {
            assert_eq!(shop.buy(&mut progress, "plane"), Ok(level));
            assert_eq!(progress.money, left);
            assert_eq!(shop.improvement(&progress, "plane").wait, wait);
        }
        progress.money = 1000;
        assert_eq!(shop.buy(&mut progress, "plane"), Err(BuyError::Finished));
        assert_eq!(progress.money, 1000);
    }

    #[test]
    fn too_few_coins_change_nothing() {
        let (shop, mut progress) = (shop(), player(99, &[]));
        let before = progress.clone();
        assert_eq!(
            shop.buy(&mut progress, "plane"),
            Err(BuyError::TooExpensive { missing: 1 })
        );
        assert_eq!(progress, before);
    }

    #[test]
    fn beating_a_neighbour_puts_the_favourite_tool_into_the_shop() {
        let (shop, before) = (shop(), player(500, &["shed"]));
        let OfferState::Locked(Lock::Beat(who)) = state(&shop, &before, "laser") else {
            panic!("the laser must be locked");
        };
        assert_eq!(who.house, "cabin");
        let mut unlucky = before.clone();
        assert_eq!(shop.buy(&mut unlucky, "laser"), Err(BuyError::NotForSale));

        let mut after = player(500, &["shed", "cabin"]);
        let news: Vec<_> = shop.news(&before, &after).map(|one| &one.id).collect();
        assert_eq!(news, ["laser", "dog"]);
        assert_eq!(shop.buy(&mut after, "laser"), Ok(1));
    }

    #[test]
    fn at_most_half_of_the_places_go_to_machines() {
        let shop = shop();
        let mut progress = player(1000, &["shed", "cabin", "cottage"]);
        shop.buy(&mut progress, "laser").unwrap();
        assert_eq!(packed(&shop, &progress), ["catapult"]);
        assert_eq!(shop.pack(&mut progress, "laser"), Err(PackError::NoRoom));
        shop.buy(&mut progress, "plane").unwrap();
        assert_eq!(packed(&shop, &progress), ["catapult", "plane"]);
        shop.pack(&mut progress, "catapult").unwrap();
        shop.pack(&mut progress, "laser").unwrap();
        assert_eq!(packed(&shop, &progress), ["plane", "laser"]);
    }

    #[test]
    fn wins_bring_more_places() {
        let campaign = wars_levels::campaign().expect("the data loads");
        let shop = Shop::new(&campaign, |_| true);
        let found = (0..=10).map(|wins| {
            let won: Vec<_> = campaign.houses[..wins]
                .iter()
                .map(|h| h.id.as_str())
                .collect();
            let player = player(0, &won);
            let next = shop.next_place(&player);
            (shop.places(&player), shop.machines(&player), next)
        });
        let found: Vec<_> = found.collect();
        assert_eq!(found[0], (4, 2, Some(1)));
        assert_eq!(found[1], (5, 2, Some(2)));
        assert_eq!(found[6], (7, 3, Some(1)));
        assert_eq!(found[7], (8, 4, None));
        assert_eq!(found[10], (shop.most_places(), 4, None));
    }

    #[test]
    fn a_save_with_ten_tools_keeps_the_dearest_and_loses_none() {
        let campaign = wars_levels::campaign().expect("the data loads");
        let shop = Shop::new(&campaign, |_| true);
        let mut progress = player(0, &["garden_shed"]);
        let all = [
            "catapult",
            "plane",
            "gnomes",
            "mattress",
            "pizza",
            "laser",
            "crane",
            "slingshot",
            "cannon",
            "hose",
        ];
        progress.tools = all.map(|id| (id.to_owned(), 1)).into();
        progress.tools.insert("gnomes".to_owned(), 2);
        shop.settle(&mut progress);
        assert_eq!(progress.tools.len(), all.len());
        let along = packed(&shop, &progress);
        assert_eq!(along, ["gnomes", "cannon", "hose", "laser", "crane"]);
        let before = progress.clone();
        shop.settle(&mut progress);
        assert_eq!(progress, before, "the choice stays");
    }
}
