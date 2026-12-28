//! What the shop sells, and who lives next door.

use serde::{Deserialize, Serialize};

use crate::Campaign;

/// The person in one house, as the player gets to know them before a fight.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Neighbour {
    /// Id of their house.
    pub house: String,
    /// What everybody on the street calls them.
    pub who: String,
    /// Id of the tool they like best. Beating them puts it into the shop.
    pub favourite: String,
    /// Ids of the tools they take into the fight. The file may name tools that the game does not
    /// have yet.
    #[serde(default)]
    pub brings: Vec<String>,
    /// Id of a tool that the player gets for this fight, without a place and for nothing, because
    /// the fight teaches how to use it.
    #[serde(default)]
    pub lends: Option<String>,
    /// What a new player learns in this fight.
    #[serde(default)]
    pub teaches: Option<Topic>,
    /// What they have against the player, before the first rock flies.
    pub quarrel: String,
    /// What they say before a fight, in their own words. It gives their weak point away.
    pub says: String,
    /// What they say when their house is down.
    pub beaten: String,
    /// What they say when the player's house is down.
    pub gloats: String,
}

/// What one of the first fights is about, in the order of these fights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    /// Throwing rocks, and stepping aside when one comes back.
    Dodging,
    /// Closing holes with planks.
    Repairing,
    /// Stopping an attack at the right moment.
    Blocking,
}

/// Everything the shop sells.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Stock {
    /// Coins of a new player, for a few first tools of their own choice.
    pub start_coins: u32,
    /// Tools that a new player takes into a fight. At most half of them can be machines. Rocks, planks
    /// and the family need no place.
    pub places: usize,
    /// There is one more place after each of these numbers of wins.
    pub more_after: Vec<usize>,
    /// Machines for which the garden has room. Only free play fills it.
    pub machines: usize,
    /// In the order of the shelves.
    pub goods: Vec<Goods>,
}

impl Stock {
    /// Tools that a player with so many wins takes into a fight.
    #[must_use]
    pub fn places(&self, wins: usize) -> usize {
        let more = self.more_after.iter().filter(|after| **after <= wins);
        self.places + more.count()
    }

    /// How many of these can be machines.
    #[must_use]
    pub fn machines_among(&self, places: usize) -> usize {
        (places / 2).min(self.machines)
    }
}

/// One tool or shield.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Goods {
    /// Stable id used in saved games, the same as in `wars_tools`. Never change one after release.
    pub id: String,
    pub name: String,
    /// What it does to the house, the neighbour or their machines.
    pub about: String,
    /// What the player does to use it. For a key it holds a
    /// name in braces, such as `{grandpa}`, because players can change the keys.
    pub how: String,
    /// What it is for. Players see this and not the kind.
    pub role: Role,
    pub kind: GoodsKind,
    /// 0 for what every player has from the start.
    pub price: u32,
    /// It is in the shop once this many neighbours are beaten. Without a number it comes only from
    /// a neighbour whose favourite it is. A favourite may also come sooner than the number says.
    #[serde(default)]
    pub after: Option<usize>,
    /// From the first improvement to the last.
    #[serde(default)]
    pub improvements: Vec<Improvement>,
}

/// What a tool is for. All tools are one family, and this is the only way in which players see them
/// sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Breaks the other house or the machines there.
    Attack,
    /// Stops attacks or sends them back.
    Defence,
    /// Helps the own side, or disturbs the neighbour without breaking walls.
    Support,
}

/// How a tool is used. Only the rules need it: a machine needs room in the garden, and a call costs
/// coins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GoodsKind {
    /// Carried in the hand.
    Hand,
    /// Stands in the garden.
    Machine,
    /// Comes when you phone, for coins in the fight.
    Call,
    Animal,
    /// Stands in the garden and protects the house.
    Shield,
    /// A relative who helps in the fight. Needs none of the places.
    Family,
}

/// A better version of a tool. It counts instead of the ones before it, not on top of them.
///
/// Nothing here makes a hit stronger. The houses are built for the hits as they are, and harder
/// neighbours have no stronger tools either.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Improvement {
    pub price: u32,
    /// Share of the usual wait until it can be used again, or until help comes.
    #[serde(default = "one")]
    pub wait: f32,
    /// It survives this many more hits.
    #[serde(default)]
    pub health: u32,
    /// Share of the usual price of a call.
    #[serde(default = "one")]
    pub call_price: f32,
    /// This many more shots, animals or pieces each time.
    #[serde(default)]
    pub amount: u32,
}

fn one() -> f32 {
    1.0
}

impl Improvement {
    /// A tool as it comes from the shop.
    pub const NONE: Self = Self {
        price: 0,
        wait: 1.0,
        health: 0,
        call_price: 1.0,
        amount: 0,
    };

    /// Whether it is at least as good as `other` in everything, and better in something.
    #[must_use]
    pub fn beats(&self, other: &Self) -> bool {
        let same = Self {
            price: self.price,
            ..*other
        };
        self.wait <= other.wait
            && self.health >= other.health
            && self.call_price <= other.call_price
            && self.amount >= other.amount
            && *self != same
    }
}

/// What is wrong with the shop and the neighbours, in plain words.
pub(crate) fn shop_problems(campaign: &Campaign) -> Vec<String> {
    let (goods, neighbours) = (&campaign.stock.goods, &campaign.neighbours);
    let mut found = Vec::new();
    for (i, one) in goods.iter().enumerate() {
        let mut say = |text: &str| found.push(format!("{}: {text}", one.id));
        if goods[..i].iter().any(|other| other.id == one.id) {
            say("is in the shop twice");
        }
        let long = |text: &str, most| text.chars().count() > most;
        if long(&one.about, 110) || long(&one.how, 90) {
            say("says too much about itself");
        }
        if one.about.is_empty() || one.how.is_empty() {
            say("does not explain itself");
        }
        if one.after.is_none() && !neighbours.iter().any(|n| n.favourite == one.id) {
            say("never comes into the shop");
        }
        if one.after.is_some_and(|after| after >= neighbours.len()) {
            say("comes after the last fight");
        }
        if one.price == 0 && one.after != Some(0) {
            say("is free, but not there from the start");
        }
        let mut before = &Improvement::NONE;
        for next in &one.improvements {
            if next.price == 0 || !next.beats(before) || !(0.0..=1.0).contains(&next.wait) {
                say("has an improvement that is none");
            }
            if one.kind == GoodsKind::Call && next.wait < 1.0 {
                say("has a shorter wait, but only coins limit calls");
            }
            before = next;
        }
    }
    if !campaign.stock.more_after.is_sorted_by(|a, b| a < b) {
        found.push("the wins that bring a place are out of order".to_owned());
    }
    for house in &campaign.houses {
        let living = neighbours.iter().filter(|n| n.house == house.id).count();
        if living != 1 {
            found.push(format!("{}: {living} neighbours live there", house.id));
        }
    }
    for one in neighbours {
        for id in one.brings.iter().chain(&one.lends) {
            if !goods.iter().any(|tool| tool.id == *id) {
                found.push(format!("{}: nobody knows the tool {id}", one.house));
            }
        }
        if !one.brings.contains(&one.favourite) {
            found.push(format!("{}: leaves the favourite tool at home", one.house));
        }
        for words in [&one.quarrel, &one.says, &one.beaten, &one.gloats] {
            if words.chars().count() > 75 {
                found.push(format!(
                    "{}: too long to read at a glance: {words}",
                    one.house
                ));
            }
        }
    }
    found
}
