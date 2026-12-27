//! The special moves: once in a fight, a neighbour whose house has come down far enough does
//! something big with the tools of the game. This file says what each of the ten moves is.
//! [`crate::Tools`] counts the time and does the work, see `tools/special.rs`.

mod second;

use glam::Vec3;
use wars_core::Owner;

use crate::{
    Cannon, Gadget, Intent, Item, Laser, Moment, Person, STEP, Tool, Tuning,
    aim::{Aim, Weapon},
    animals::Animals,
    gadget::build,
};
pub(crate) use second::{STONES, Second};

/// The move comes when this much of the own house has come down for the first time, from 0 to 1.
pub(crate) const COMES: f32 = 0.35;
/// So often a hit in the warning can make it begin again.
pub(crate) const DELAYS: u32 = 2;
/// A shield in the way stops a move only after so many seconds of its warning, or nobody would see
/// what it stopped.
pub(crate) const SEEN: f32 = 1.0;
/// Nobody warns from behind their house: this near to the fence and this far from it, in metres.
pub(crate) const SIGHT: [f32; 2] = [0.3, 7.5];
/// A repair goes this much faster in [`Special::Repairs`].
pub(crate) const FAST: f32 = 5.0;
/// What stands in the garden only for the move comes from the house, this far away on your side, and
/// takes so many seconds for the way. That leads past the catapult.
const DRAGGED: Vec3 = Vec3::new(3.5, 0.0, 5.0);
const DRAGS: f32 = 2.5;
/// The slingshot stands this far in front of whoever shoots with it, in metres.
pub(crate) const BEFORE: f32 = 1.0;
/// Seconds for which they pull the rubber. They hurry.
const QUICK: f32 = 0.6;
/// Whoever shoots in a hurry misses by up to so much to each side and upwards, in metres.
pub(crate) const HASTY: [f32; 2] = [4.0, 2.5];
/// The same for each further throw at a place.
pub(crate) const AGAIN: [f32; 2] = [0.6, 0.3];
/// A repair in [`Special::Repairs`] also closes the holes that are this close to it, in metres.
pub(crate) const BESIDE: f32 = 2.5;
/// Potatoes in a full cannon.
const POTATOES: u32 = Cannon::POTATOES * 5;

/// The big move of a neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    /// Throws five gnomes in a row.
    Gnomes,
    /// Shoots three times with the slingshot, quickly.
    Slingshot,
    /// Drags out a second catapult.
    Catapult,
    /// Whistles for three dogs.
    Dogs,
    /// Empties the whole potato cannon at once.
    Cannon,
    /// Repairs everything very fast for a while.
    Repairs,
    /// The laser sweeps across the whole house.
    Laser,
    /// Sends all the goats together.
    Goats,
    /// Calls the plane and the crane together.
    Calls,
    /// Copies the tool that hurt their house most.
    Copy,
}

impl Special {
    /// In the order of the neighbours who have them.
    pub const ALL: [Self; 10] = [
        Self::Gnomes,
        Self::Slingshot,
        Self::Catapult,
        Self::Dogs,
        Self::Cannon,
        Self::Repairs,
        Self::Laser,
        Self::Goats,
        Self::Calls,
        Self::Copy,
    ];

    /// Which of the other moves shows what a tool can do. `None` if one use of the tool itself does.
    pub(crate) fn with(item: Item) -> Option<Self> {
        Some(match item {
            Item::Slingshot | Item::Vacuum => Self::Slingshot,
            Item::Catapult | Item::Magnet => Self::Catapult,
            Item::Dog => Self::Dogs,
            Item::Cannon | Item::TennisMachine => Self::Cannon,
            Item::Laser => Self::Laser,
            Item::Goats => Self::Goats,
            Item::Plane | Item::Crane => Self::Calls,
            Item::BowlingBall
            | Item::FryingPan
            | Item::Fireworks
            | Item::Lawnmower
            | Item::Washer
            | Item::Moles
            | Item::WaterTruck
            | Item::Storm
            | Item::Thundercloud
            | Item::Hail
            | Item::Cyclone => return None,
            _ => Self::Gnomes,
        })
    }

    /// The longest that it runs, in seconds. It ends earlier when everything is done.
    pub(crate) fn lasts(self) -> f32 {
        match self {
            Self::Gnomes => 7.0,
            Self::Slingshot => 4.5,
            Self::Catapult => 8.0 * STONES as f32,
            Self::Dogs => 14.0,
            Self::Cannon => 7.5,
            Self::Repairs => 20.0,
            Self::Laser => 11.0,
            Self::Goats => 30.0,
            Self::Calls => 32.0,
            Self::Copy => 36.0,
        }
    }

    /// It ends early when it has broken so much, as a share of the house. A wall that goats or light
    /// have cut through holds so much up that the whole house would come down with the next one.
    pub(crate) fn enough(self) -> Option<f32> {
        match self {
            Self::Goats => Some(0.06),
            Self::Calls => Some(0.05),
            Self::Laser => Some(0.03),
            _ => None,
        }
    }
}

/// The special move of one side while it goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpecialMove {
    pub owner: Owner,
    pub special: Special,
    /// The tool that [`Special::Copy`] has chosen.
    pub copies: Option<Item>,
    pub state: SpecialState,
    /// What the next shot goes for, or where the light begins. `None` if there is no single place.
    pub target: Option<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpecialState {
    /// It begins in `left` of `of` seconds. `left` stands still while they lie on the ground.
    Warns { left: f32, of: f32 },
    /// It goes on for `left` seconds at most.
    Runs { left: f32 },
}

/// What happens to a special move, for sound, hints and the display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialMoment {
    /// The warning begins. It comes again after each [`Self::Delayed`].
    Warns,
    /// A hit in the warning. It begins again once they are up.
    Delayed,
    Starts,
    /// The other side has found the answer, and it is over for good.
    Stopped,
    /// It is over, and nobody stopped it.
    Ends,
}

/// What stops a special move at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Knock them over, once it has begun. Before that it only delays the move.
    KnockOver,
    /// Throw things at the machine, truck or animals that they use.
    Hit,
    /// Use this, or let it stand in the way if it is a shield.
    Use(Item),
}

impl SpecialMove {
    /// The move that one sees. For [`Special::Copy`] it can be another one.
    #[must_use]
    pub fn shows(&self) -> Special {
        self.copies.and_then(Special::with).unwrap_or(self.special)
    }

    #[must_use]
    pub fn answer(&self) -> Answer {
        match self.shows() {
            Special::Gnomes | Special::Slingshot | Special::Repairs => Answer::KnockOver,
            Special::Catapult => Answer::Hit,
            Special::Dogs => Answer::Use(Item::Pizza),
            Special::Cannon => Answer::Use(Item::Mattress),
            Special::Laser => Answer::Use(Item::Mirror),
            Special::Goats => Answer::Use(Item::Hose),
            Special::Calls => Answer::Use(Item::Fireworks),
            Special::Copy => match self.copies {
                Some(item) if item.storm().is_some() => Answer::Use(Item::LeafBlower),
                Some(Item::BowlingBall | Item::FryingPan) => Answer::KnockOver,
                _ => Answer::Hit,
            },
        }
    }

    /// Whether what somebody on the other side does with a tool ends it.
    pub(crate) fn is_answered(&self, item: Item, moment: Moment) -> bool {
        let begins = matches!(moment, Moment::Called | Moment::Fires);
        begins && self.answer() == Answer::Use(item)
    }

    /// Whether what its own tool reports about itself ends it.
    pub(crate) fn is_beaten(&self, tool: Item, item: Item, moment: Moment) -> bool {
        moment == Moment::Stopped
            && match self.answer() {
                Answer::Use(Item::Mirror) => item == Item::Mirror,
                // The mower says so at the end of each drive.
                Answer::Hit => item == tool && item != Item::Lawnmower,
                Answer::Use(_) => item == tool && item.storm().is_some(),
                Answer::KnockOver => false,
            }
    }

    /// The tools that work in it, each with how it is used.
    pub(crate) fn acts(&self) -> Vec<(Item, Act)> {
        let once = |item| vec![(item, Act::nth(0))];
        let three = |item| (0..3).map(|n| (item, Act::nth(n))).collect();
        match self.shows() {
            Special::Gnomes => vec![(Item::Gnomes, Act::times(5, 1.2))],
            Special::Slingshot => vec![(Item::Slingshot, Act::times(3, 1.1))],
            Special::Catapult => once(Item::Catapult),
            Special::Dogs => three(Item::Dog),
            Special::Cannon => once(Item::Cannon),
            Special::Repairs => Vec::new(),
            Special::Laser => once(Item::Laser),
            Special::Goats => three(Item::Goats),
            Special::Calls => once(Item::Crane),
            Special::Copy => self.copies.map(once).unwrap_or_default(),
        }
    }
}

/// Where a move of one side is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stage {
    /// The house still stands well enough.
    Waits,
    /// It begins as soon as its owner has their hands free and is in sight.
    Due,
    Warns {
        left: f32,
    },
    Runs {
        left: f32,
    },
    Over,
}

/// The move that a side has in this fight, and what became of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan {
    pub special: Special,
    /// Seconds of its warning.
    pub warns: f32,
    pub stage: Stage,
    pub delays: u32,
    pub copies: Option<Item>,
    pub target: Option<Vec3>,
    /// Damage of the other house when the move began.
    pub before: f32,
    /// The other side has just done what stops it.
    pub answered: bool,
}

impl Plan {
    pub fn new(special: Special, warns: f32) -> Self {
        Self {
            special,
            warns,
            stage: Stage::Waits,
            delays: 0,
            copies: None,
            target: None,
            before: 0.0,
            answered: false,
        }
    }

    /// What others see of it. `None` before the warning and after the end.
    pub fn seen(&self, owner: Owner) -> Option<SpecialMove> {
        let state = match self.stage {
            Stage::Warns { left } => SpecialState::Warns {
                left: left.max(0.0),
                of: self.warns,
            },
            Stage::Runs { left } => SpecialState::Runs {
                left: left.max(0.0),
            },
            Stage::Waits | Stage::Due | Stage::Over => return None,
        };
        Some(SpecialMove {
            owner,
            special: self.special,
            copies: self.copies,
            state,
            target: self.target,
        })
    }
}

/// How a tool of a special move is used. No person has it in the hand, so nothing of theirs waits
/// for it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Act {
    /// The move has begun, and the tool works.
    pub goes: bool,
    /// Which one of three it is.
    pub nth: usize,
    /// How often it is still used, and the seconds between two times.
    pub times: u32,
    every: f32,
    /// Seconds until the next time.
    pub next: f32,
    /// Seconds for which the fire button is still down, and whether it went down in this step.
    fire: f32,
    pressed: bool,
    aim: Aim,
    /// Where its machine stands, and how far that has come from the house, from 0 to 1.
    pub dragged: Option<(Vec3, f32)>,
}

impl Act {
    /// For a machine that aims by itself.
    pub const AHEAD: Aim = Aim {
        yaw: 0.0,
        pitch: 0.0,
        hold: 0.0,
    };

    fn times(times: u32, every: f32) -> Self {
        Self {
            goes: false,
            nth: 0,
            times,
            every,
            next: 0.0,
            fire: 0.0,
            pressed: false,
            aim: Self::AHEAD,
            dragged: None,
        }
    }

    /// Used once. They set out one after the other.
    fn nth(nth: usize) -> Self {
        Self {
            nth,
            next: 0.6 * nth as f32,
            ..Self::times(1, 1.0)
        }
    }

    /// Lets one step pass. Returns whether it is time to use it again.
    pub fn pass(&mut self) -> bool {
        self.pressed = false;
        self.fire -= STEP;
        self.next -= STEP;
        crate::over(self.next) && self.times > 0
    }

    pub fn press(&mut self, item: Item, aim: Aim) {
        self.times -= 1;
        self.aim = aim;
        self.pressed = true;
        self.fire = match item {
            Item::Slingshot => QUICK,
            _ => aim.hold.max(STEP),
        };
        // It must have left before the next one, or before the end.
        self.next = self.every.max(self.fire + 0.1);
    }

    /// It is not used any more.
    pub fn leave(&mut self) {
        (self.times, self.fire, self.pressed) = (0, 0.0, false);
    }

    /// Whether it has been used as often as it should.
    pub fn is_done(&self) -> bool {
        self.times == 0 && self.next < 0.0
    }

    /// Whether the fire button is down, and whether it went down just now.
    pub fn button(&self) -> (bool, bool) {
        (!crate::over(self.fire), self.pressed)
    }

    /// It could not be used in this step, so it is tried again soon.
    pub fn again(&mut self) {
        self.times += 1;
        self.next = 0.5;
    }

    /// The person, as if they had this tool in the hand.
    pub fn person(&self, item: Item, person: &Person) -> Person {
        let intent = Intent {
            yaw: self.aim.yaw,
            pitch: self.aim.pitch,
            tool: Tool::Item(item),
            fire: self.button().0,
            ..Intent::default()
        };
        Person { intent, ..*person }
    }

    /// Moves its machine a little out of the house or back in. Returns where it is.
    pub fn drag(&mut self, owner: Owner, out: bool) -> Option<Vec3> {
        let (home, share) = self.dragged.as_mut()?;
        let step = STEP / DRAGS;
        *share = (*share + if out { step } else { -step }).clamp(0.0, 1.0);
        Some(*home + DRAGGED * owner.sign() * (1.0 - *share))
    }
}

/// How somebody points this tool.
pub(crate) fn weapon(item: Item) -> Weapon {
    match item {
        Item::Gnomes => Weapon::Gnomes,
        Item::Slingshot => Weapon::Slingshot,
        Item::BowlingBall => Weapon::BowlingBall,
        Item::FryingPan => Weapon::FryingPan,
        Item::PaintBalloon => Weapon::PaintBalloon,
        _ => Weapon::Phone,
    }
}

/// Makes the tool that a move brings along. `at` is where it stands, if it is a machine, and
/// `target` is what it goes for.
pub(crate) fn tool(
    item: Item,
    owner: Owner,
    at: Vec3,
    target: [Vec3; 2],
) -> Option<Box<dyn Gadget>> {
    Some(match item {
        Item::Catapult => Box::new(Second::new(owner)),
        Item::Cannon => Box::new(Cannon::salvo(POTATOES, target[0])),
        Item::Laser => Box::new(Laser::sweep(owner, at, target)),
        Item::Goats => Box::new(Animals::wild(item, owner)),
        _ => build(item, owner, FREE)?,
    })
}

/// No tool of a move costs anything.
pub(crate) const FREE: Tuning = Tuning {
    wait: 1.0,
    health: 0,
    price: 0.0,
    amount: 0,
};
