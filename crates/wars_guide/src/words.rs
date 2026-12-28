//! Every word of the hints.
//!
//! Short, plain, and true: a test compares them with the numbers of the game where it can.

use wars_ui::GameAction::{self, Back, Forward, Garden, Left, Right};
use wars_ui::guide::Word::{self, Key, Say};

use crate::Lesson;

const FIRE: GameAction = GameAction::Use;
const USE: GameAction = GameAction::Interact;

/// How to call a plane, for each key that it can have. The key depends on what else the player has
/// brought.
const CALLS: [[Word; 4]; GameAction::TOOLS.len()] = {
    let mut calls = [call(GameAction::Tool1); GameAction::TOOLS.len()];
    let mut key = 0;
    while key < calls.len() {
        calls[key] = call(GameAction::TOOLS[key]);
        key += 1;
    }
    calls
};

const fn call(phone: GameAction) -> [Word; 4] {
    [
        Say("Press"),
        Key(phone),
        Say("and look at their roof. The price is on its picture. Call with"),
        Key(FIRE),
    ]
}

/// The same for the trampoline.
const BLOCKS: [[Word; 5]; GameAction::TOOLS.len()] = {
    let mut blocks = [block(GameAction::Tool1); GameAction::TOOLS.len()];
    let mut key = 0;
    while key < blocks.len() {
        blocks[key] = block(GameAction::TOOLS[key]);
        key += 1;
    }
    blocks
};

const fn block(trampoline: GameAction) -> [Word; 5] {
    [
        Say("Take it with"),
        Key(trampoline),
        Say("When something falls, stand near its shadow. Press"),
        Key(FIRE),
        Say("when the ring has closed, just before it lands."),
    ]
}

const fn ask(relative: GameAction) -> [Word; 4] {
    [
        Say("Press"),
        Key(relative),
        Say("and look at their house to have it hit, at your house to have it repaired,"),
        Say("or at your lawn to have your machines loaded."),
    ]
}
const ASK_GRANDPA: [Word; 4] = ask(GameAction::Grandpa);
const ASK_SON: [Word; 4] = ask(GameAction::Son);

/// Title and text of a card. `key` is the number of the key that takes the tool, and `relative`
/// is the key that asks one of the family.
pub fn of(lesson: Lesson, key: usize, relative: GameAction) -> (&'static str, &'static [Word]) {
    match lesson {
        Lesson::Walk => (
            "Good morning, neighbour",
            &[
                Say("Move the mouse to look around. Walk with"),
                Key(Forward),
                Key(Left),
                Key(Back),
                Key(Right),
            ],
        ),
        Lesson::Throw => (
            "Throw a rock at their house",
            &[
                Say("Look a little above it. Hold"),
                Key(FIRE),
                Say("and let go. A longer hold flies farther."),
            ],
        ),
        Lesson::Damage => (
            "That is a start",
            &[Say(
                "The bars at the top show how much of each house is left. At 0%, a house has lost.",
            )],
        ),
        Lesson::Dodge => ("Look out!", &[Say("Something heavy lands here. Run!")]),
        Lesson::Sidestep => (
            "Rocks fly both ways",
            &[
                Say("Watch your neighbour. When a rock comes at you, step aside with"),
                Key(Left),
                Say("or"),
                Key(Right),
            ],
        ),
        Lesson::Load => (
            "Load the catapult",
            &[
                Say(
                    "Walk over a stone in the garden to pick it up. Then stand next to the catapult and press",
                ),
                Key(USE),
                Say("It fires by itself until it is empty."),
            ],
        ),
        Lesson::Phone => ("Call a plane", CALLS.get(key).unwrap_or(&CALLS[1])),
        Lesson::Ask => (
            "Your family helps",
            match relative {
                GameAction::Son => &ASK_SON,
                _ => &ASK_GRANDPA,
            },
        ),
        Lesson::Tools => (
            "What does it do?",
            &[
                Say("Press"),
                Key(GameAction::Arsenal),
                Say("to read about each of your tools. The fight waits."),
            ],
        ),
        Lesson::Block => ("Your trampoline", BLOCKS.get(key).unwrap_or(&BLOCKS[0])),
        Lesson::Catch => (
            "Your butterfly net",
            &[
                Say("Look at a rock or a gnome that flies at you. Press"),
                Key(FIRE),
                Say("when the ring has closed to catch it. Press again to throw it back."),
            ],
        ),
        Lesson::Pull => (
            "Your rug",
            &[
                Say("Roll it out in front of what comes over the lawn. Press"),
                Key(FIRE),
                Say("again when the ring has closed to pull it away."),
            ],
        ),
        Lesson::Combo => (
            "That was a combo",
            &[Say(
                "You hit one place with two different tools within 10 seconds. A third and a fourth pay even more. A rock is a good last one.",
            )],
        ),
        Lesson::Cook => (
            "Your barbecue",
            &[
                Say("Press"),
                Key(FIRE),
                Say("to put it on your lawn. Put a sausage on with"),
                Key(USE),
                Say("and take it off when the ring has closed. Then you are quick for 20 seconds."),
            ],
        ),
        Lesson::Party => (
            "Your party speaker",
            &[
                Say("Start the music in sight of the neighbour. After two beats, press"),
                Key(FIRE),
                Say(
                    "on every beat, when the ring closes. They dance for as long as you keep it up.",
                ),
            ],
        ),
        Lesson::Planks => (
            "A hole in your house",
            &[
                Say("Stand in front of it and hold"),
                Key(USE),
                Say("for 2 seconds. The planks win back half of the damage there."),
            ],
        ),
        Lesson::Pile => (
            "No planks left",
            &[
                Say("New ones lie on the pile in your garden. Take them with"),
                Key(USE),
            ],
        ),
        Lesson::Parcel => (
            "Your parcel",
            &[
                Say("You are far behind, so here is some help. Hold"),
                Key(USE),
                Say("next to it, then pick one of three things."),
            ],
        ),
        Lesson::TheirParcel => (
            "Their parcel",
            &[Say(
                "It helps them to catch up. Once it lands, smash it with a rock before they open it.",
            )],
        ),
        Lesson::Stuck => (
            "Stuck?",
            &[
                Say("Press"),
                Key(Garden),
                Say("to climb out. It takes you back to your garden, whenever you like."),
            ],
        ),
        Lesson::Prop => (
            "A room is about to fall",
            &[
                Say("Go there and hold"),
                Key(USE),
                Say("for 1.5 seconds to put a support under it."),
            ],
        ),
        Lesson::Fix => (
            "Your catapult is broken",
            &[
                Say("Stand next to it and hold"),
                Key(USE),
                Say("for 4 seconds to repair it."),
            ],
        ),
    }
}

/// Whether a card only tells something. The others ask for something and stay until it is done.
pub fn is_news(lesson: Lesson) -> bool {
    matches!(
        lesson,
        Lesson::Damage
            | Lesson::Catch
            | Lesson::Pull
            | Lesson::Combo
            | Lesson::Cook
            | Lesson::Party
    )
}

/// Enough to read a card twice while doing something else.
pub fn reading_seconds(lesson: Lesson) -> f32 {
    let (title, words) = of(lesson, 1, GameAction::Grandpa);
    let count = |text: &str| text.split_whitespace().count();
    let words: usize = words
        .iter()
        .map(|word| match word {
            Say(text) => count(text),
            Key(_) => 1,
        })
        .sum();
    2.0 + 0.35 * (count(title) + words) as f32
}
