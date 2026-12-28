//! What happened in the player's fights, for a report that a tester copies and sends to whoever makes
//! the game. It stays in the browser, and the game never sends it anywhere.

use crate::save::SaveDocument;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// More fights than this are not kept. The oldest ones go first.
const MOST_FIGHTS: usize = 40;
/// The same for errors, with the longest line in characters.
const MOST_ERRORS: usize = 5;
const LONGEST_ERROR: usize = 240;

/// Where the browser keeps the last errors, one in each line. A crash has to write its own while the
/// rest of the game may be broken, so this is no [`SaveDocument`].
pub const ERRORS_KEY: &str = "neighbor-wars.errors";

/// How a fight ended.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    /// It still goes on. Found in a save, it means that the page was closed.
    #[default]
    None,
    /// The neighbour's house is down.
    Won,
    /// The player's house is down.
    Lost,
    /// The player went to the menu or started again.
    Left,
    /// The player closed the page, or the game crashed.
    Closed,
}

/// One fight.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fought {
    /// Id of the neighbour's house.
    pub house: String,
    /// It was in free play.
    pub free: bool,
    /// The player had asked for a slower neighbour.
    pub slower: bool,
    /// How long it took without the pauses.
    pub seconds: u32,
    /// How it ended.
    pub end: End,
    /// Percent of the player's house and of the neighbour's that were down.
    pub down: [u8; 2],
    /// Ids of the tools that the player had with them, and how often they used each one. Rocks are not
    /// among them.
    pub tools: BTreeMap<String, u32>,
    /// How many rocks they threw.
    pub rocks: u32,
}

/// The last fights, the newest at the end.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Diary {
    /// The fights.
    pub fights: Vec<Fought>,
}

impl Diary {
    /// A new fight begins. One that still goes on was left for it.
    pub fn begin(&mut self, fight: Fought) {
        self.leave();
        self.fights.push(fight);
        let too_many = self.fights.len().saturating_sub(MOST_FIGHTS);
        self.fights.drain(..too_many);
    }

    /// The fight that goes on now.
    pub fn now(&mut self) -> Option<&mut Fought> {
        self.fights.last_mut().filter(|one| one.end == End::None)
    }

    /// The player gives up on the fight that goes on, if there is one.
    pub fn leave(&mut self) {
        if let Some(now) = self.now() {
            now.end = End::Left;
        }
    }
}

impl SaveDocument for Diary {
    const KEY: &'static str = "neighbor-wars.diary";
    const VERSION: u64 = 1;

    fn migrate(_: u64, _: Value) -> Option<Value> {
        None
    }

    fn repair(mut self) -> Self {
        if let Some(now) = self.now() {
            now.end = End::Closed;
        }
        self
    }
}

/// Adds an error to the ones under [`ERRORS_KEY`].
#[must_use]
pub fn with_error(old: &str, error: &str) -> String {
    let error = error.split_whitespace().collect::<Vec<_>>().join(" ");
    let error: String = error.chars().take(LONGEST_ERROR).collect();
    let mut all: Vec<&str> = old.lines().filter(|line| *line != error).collect();
    all.push(&error);
    let first = all.len().saturating_sub(MOST_ERRORS);
    all[first..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{Loaded, MemoryStore, load, save};

    #[test]
    fn a_fight_that_was_going_on_when_the_page_closed_says_so() {
        let mut diary = Diary::default();
        for house in ["a", "b"] {
            diary.begin(Fought {
                house: house.to_owned(),
                ..Fought::default()
            });
        }
        let mut store = MemoryStore::default();
        save(&mut store, &diary).expect("the store works");
        let Ok(Loaded::Latest(loaded)) = load::<Diary>(&store) else {
            panic!("the diary is gone");
        };
        let ends: Vec<End> = loaded.fights.iter().map(|one| one.end).collect();
        assert_eq!(ends, [End::Left, End::Closed]);
    }

    #[test]
    fn only_the_last_errors_stay_and_none_twice() {
        let mut errors = String::new();
        for error in ["old", "b", "c\n at d", "b", "e", "f", "g"] {
            errors = with_error(&errors, error);
        }
        assert_eq!(errors, "c at d\nb\ne\nf\ng");
    }
}
