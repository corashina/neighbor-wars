//! What the display shows during a fight between the two neighbours, and working out when it has
//! to change.
//!
//! The game fills in a [`FightView`] every frame. [`FightValues`] rounds it to what a player could
//! see, so the page is only touched when something visible changed.

use wars_core::{Owner, RoomKind};
use wars_tools::{Answer, Cooking, HURTS, Item, Special, SpecialMove, SpecialState};
pub use wars_tools::{Cue, Help, Supply, Tool};

use crate::controls::GameAction;
use crate::family::FamilyView;
use crate::guide::Way;
use crate::screens::Pick;

/// Places in the row: rocks, everything with a number key, and one for a tool without a key while the
/// player holds it.
pub const ROW_PLACES: usize = 1 + GameAction::TOOLS.len() + 1;
/// The keys that take something out of an open parcel, in the order of [`Help::ALL`]. They choose no
/// tool until then.
pub const PICKS: [GameAction; Help::ALL.len()] =
    [GameAction::Tool1, GameAction::Tool2, GameAction::Tool3];
/// Tools that a player can have in a fight. Free play has more than there are keys.
pub const MAX_ARSENAL: usize = wars_tools::MOST_ITEMS;
/// Steps that a wait, a throw or a piece of work is shown in.
pub const STEPS: u8 = 32;
/// Coins that come in within this time add up to one number on the screen.
const EARNINGS_MS: f64 = 1600.0;
/// Below this many percent, a house is in serious trouble.
const LOW: u8 = 25;
/// Attacks that show at once. More than this nobody can run from.
pub const MAX_THREATS: usize = 3;

/// What a tool is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToolState {
    /// It can be used now.
    Ready,
    /// It loads or cools.
    Waiting {
        /// Part of the wait that is left, 0 to 1.
        left: f32,
    },
    /// Somebody was called and is on the way.
    OnItsWay {
        /// Seconds until it hits.
        seconds: f32,
    },
    /// It has to be repaired first.
    Broken,
    /// Nothing is in it that it could shoot.
    Empty,
    /// It works by itself, but nobody has switched it on.
    Off,
}

/// One tool of the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolView {
    /// Which one.
    pub tool: Tool,
    /// What it is doing.
    pub state: ToolState,
    /// Whether the player has it in the hand, or holds on to the machine.
    pub in_use: bool,
    /// Coins for each use, or 0.
    pub price: u32,
    /// The next use costs nothing, but usually it does.
    pub free: bool,
    /// What is in a machine that the player loads, and how much fits.
    pub ammo: Option<[u8; 2]>,
}

impl ToolView {
    /// A tool that lies ready and costs nothing.
    pub const fn new(tool: Tool) -> Self {
        Self {
            tool,
            state: ToolState::Ready,
            in_use: false,
            price: 0,
            free: false,
            ammo: None,
        }
    }
}

/// How a room that matters is.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum RoomSign {
    /// It stands.
    #[default]
    Whole,
    /// It cracks.
    Cracks {
        /// Seconds until it falls, unless somebody holds it up.
        left: f32,
    },
    /// It has fallen, and its owner feels that.
    Hurts {
        /// Seconds until they feel it no more.
        left: f32,
    },
    /// It has fallen, and that has no effect any more.
    Lost,
}

/// How one of the houses is doing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HouseView {
    /// Part that has fallen, 0 to 1.
    pub destroyed: f32,
    /// Rooms that crack now and fall soon.
    pub cracking: u8,
    /// Seconds for which nothing can break it, or 0.
    pub sheltered: f32,
    /// The rooms that matter, in the order of [`RoomKind::ALL`].
    pub rooms: [RoomSign; RoomKind::ALL.len()],
}

/// What the middle of the screen has to show.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Aim {
    /// Only where the player looks.
    #[default]
    Look,
    /// The button is held: power from 0 to 1.
    Power(f32),
    /// Picking a place for a call.
    Mark {
        /// Whether the place in the middle of the screen will do.
        allowed: bool,
    },
}

/// Something from the player's own house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named {
    /// In lower case, such as "fridge".
    pub name: &'static str,
    /// How heavy it is.
    pub kilograms: u8,
}

/// What the use key does here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "the names say it all")]
pub enum Prompt {
    HoldMachine(Item),
    Load(Item),
    SwitchOn(Item),
    LetGo,
    /// A shield, in front of the player.
    PutDown,
    Repair,
    NailPlanks,
    HoldUpRoom,
    /// The parcel that came for the player.
    OpenParcel,
    TakePlanks,
    /// A tool that lies or stands on the lawn, such as the rug.
    TakeUp(Item),
    /// At the barbecue.
    Cook(Cooking),
    /// Something large that the player carries in both arms from then on.
    Take(Named),
    /// Holds the machine that shoots it.
    PutInto(Item),
    /// The fire button throws it instead.
    DropOrThrow,
    OpenDoor,
    CloseDoor,
}

impl Prompt {
    /// Whether the key has to stay down until the work is done.
    pub fn is_held(self) -> bool {
        match self {
            Self::Repair | Self::NailPlanks | Self::HoldUpRoom | Self::OpenParcel => true,
            Self::HoldMachine(_)
            | Self::Load(_)
            | Self::SwitchOn(_)
            | Self::LetGo
            | Self::PutDown
            | Self::TakePlanks
            | Self::TakeUp(_)
            | Self::Cook(_)
            | Self::Take(_)
            | Self::PutInto(_)
            | Self::DropOrThrow
            | Self::OpenDoor
            | Self::CloseDoor => false,
        }
    }
}

/// An attack on its way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Threat {
    /// The tool that it comes from.
    pub attack: Item,
    /// Where it lands, seen from the player. See [`Way::new`].
    pub way: Way,
    /// Whether it hits the player who stays here.
    pub on_you: bool,
    /// Seconds until it hits.
    pub seconds: f32,
    /// It belongs to the neighbour's special move.
    pub special: bool,
}

/// The special move of the neighbour, from its warning until it is over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpecialView {
    /// What the rules say about it.
    pub what: SpecialMove,
    /// Whether the player has the tool that stops it, if it takes one.
    pub has_answer: bool,
    /// The neighbour or their machine, seen from the player. `None` if the player has to look at
    /// what is on its way instead.
    pub way: Option<Way>,
}

/// The tool that does the work of a special move. `None` for repairs.
pub fn special_item(what: &SpecialMove) -> Option<Item> {
    let item = match what.shows() {
        Special::Gnomes => Item::Gnomes,
        Special::Slingshot => Item::Slingshot,
        Special::Catapult => Item::Catapult,
        Special::Dogs => Item::Dog,
        Special::Cannon => Item::Cannon,
        Special::Laser => Item::Laser,
        Special::Goats => Item::Goats,
        Special::Calls => Item::Plane,
        Special::Copy => return what.copies,
        Special::Repairs => return None,
    };
    Some(item)
}

/// Something that the player did well, and what it paid. For [`Ui::praise`](crate::dom::Ui).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "the names say it all")]
pub enum Praise {
    /// A block at the right moment.
    Block { coins: u32 },
    /// So many tools have hit the same place, one soon after the other.
    Combo { tools: u32, coins: u32 },
    /// The special move of the neighbour has to begin again.
    Delayed,
    /// The special move of the neighbour is over for good.
    Stopped,
}

impl Praise {
    /// What it paid, if it was about coins.
    pub fn coins(self) -> Option<u32> {
        match self {
            Self::Block { coins } | Self::Combo { coins, .. } => Some(coins),
            Self::Delayed | Self::Stopped => None,
        }
    }
}

/// Why nothing happened. For [`Ui::refuse`](crate::dom::Ui).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "the names say it all")]
pub enum Refusal {
    NotEnoughCoins,
    StillLoading,
    Broken,
    CannotMarkThere,
    NoPlanks,
    /// Holds the machine that needs something.
    NothingToLoad(Item),
    /// Hold the machine that does not take what the player carries.
    TooBig(Item),
    Full(Item),
    PlaneOnItsWay,
    LineBusy,
    /// Whoever came has left, but without a living room the next call has to wait.
    LineDamaged,
    NothingToSuck,
    NoMetal,
    AnimalsOut,
    AnimalsRest,
    NoWood,
    /// Something is in the way of what the player wants to put on the lawn.
    NoRoom,
    /// The sausage needs more time.
    Raw,
    /// The neighbour is too far away for the music.
    NotHeard,
    /// The family finds nothing to do where the player looks.
    NothingForFamily,
    /// The player picked a help from the parcel that would do nothing for them.
    NoUse(Help),
}

/// What has just happened to a parcel or to a room that matters. The line above the row tells it for a few seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    /// It hangs on its parachute, for this side.
    Comes(Owner),
    /// The other side has smashed the parcel of this side.
    Smashed(Owner),
    /// The neighbour took this out of theirs. What the player takes shows without words.
    TheyPicked(Help),
    /// This side has lost a room, and feels it for a while.
    RoomLost(Owner, RoomKind),
}

/// What support tools do to the player for a while.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    /// The neighbour's music keeps hands and feet busy.
    Dances,
    /// Smoke hides the player, so nobody can aim at them.
    Hidden,
    /// Quick after a good sausage, for this many seconds.
    Quick(f32),
}

/// Everything the display needs to know about this frame.
#[derive(Debug, Clone, Copy)]
pub struct FightView<'a> {
    /// The player's house.
    pub yours: HouseView,
    /// The neighbour's house.
    pub theirs: HouseView,
    /// Part of a house that has to fall to end the fight, 0 to 1.
    pub target: f32,
    /// The player's coins.
    pub coins: u32,
    /// Planks that the player carries. `None` hides them.
    pub planks: Option<u8>,
    /// Things for the machines that the player carries, by [`Supply::index`].
    pub carried: [u8; 3],
    /// What the player carries in both arms.
    pub haul: Option<Named>,
    /// The player's tools in the order of the row, at most [`MAX_ARSENAL`].
    pub tools: &'a [ToolView],
    /// What the middle of the screen shows.
    pub aim: Aim,
    /// The room that matters that the player aims at, in either house.
    pub aims_at: Option<(Owner, RoomKind)>,
    /// What the use key does here, and the part that is done, 0 to 1.
    pub prompt: Option<(Prompt, f32)>,
    /// The attacks on the player's side, the most urgent one first.
    pub threats: [Option<Threat>; MAX_THREATS],
    /// The special move of the neighbour. It goes before every attack.
    pub special: Option<SpecialView>,
    /// Who has come along, and what they do.
    pub family: FamilyView,
    /// Seconds until the player is up again, or 0.
    pub down_s: f32,
    /// How close the right moment for the tool in the hand is.
    pub cue: Option<Cue>,
    /// Where the arrow leads after the player chose something that stands in the garden.
    pub leads_to: Option<Pick>,
    /// What a support tool does to the player now.
    pub mood: Option<Mood>,
    /// What has just happened to a parcel or a room.
    pub news: Option<News>,
    /// While the player's parcel is open: whether each of [`Help::ALL`] would do something.
    pub helps: Option<[bool; Help::ALL.len()]>,
    /// Seconds that are left to flatten the rest, after a win.
    pub triumph_s: Option<f32>,
}

impl Default for FightView<'_> {
    /// Two whole houses and nothing to fight with.
    fn default() -> Self {
        Self {
            yours: HouseView::default(),
            theirs: HouseView::default(),
            target: 0.7,
            coins: 0,
            planks: None,
            carried: [0; 3],
            haul: None,
            tools: &[],
            aim: Aim::Look,
            aims_at: None,
            prompt: None,
            threats: [None; MAX_THREATS],
            special: None,
            family: FamilyView::default(),
            down_s: 0.0,
            cue: None,
            leads_to: None,
            mood: None,
            news: None,
            helps: None,
            triumph_s: None,
        }
    }
}

/// A [`RoomSign`] rounded to what the player can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "same as `RoomSign`")]
pub enum RoomValue {
    Whole,
    Cracks,
    /// Holds 1 to [`STEPS`], the part of the time that is left.
    Hurts(u8),
    Lost,
}

impl From<RoomSign> for RoomValue {
    fn from(sign: RoomSign) -> Self {
        match sign {
            RoomSign::Whole => Self::Whole,
            RoomSign::Cracks { .. } => Self::Cracks,
            RoomSign::Hurts { left } => Self::Hurts(steps(left / HURTS).max(1)),
            RoomSign::Lost => Self::Lost,
        }
    }
}

/// A [`HouseView`] rounded to what the player can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseValues {
    /// How much it can still take, from 100 to 0, where it has lost.
    pub left_percent: u8,
    /// Rooms that fall soon. A house that has lost has no news about them.
    pub cracking: u8,
    /// Whole seconds for which nothing can break it.
    pub sheltered: u8,
    /// The rooms that matter, in the order of [`RoomKind::ALL`].
    pub rooms: [RoomValue; RoomKind::ALL.len()],
}

impl HouseValues {
    fn new(house: HouseView, target: f32) -> Self {
        let left_percent = left(house.destroyed, target);
        Self {
            left_percent,
            cracking: if left_percent == 0 { 0 } else { house.cracking },
            sheltered: whole_seconds(house.sheltered),
            rooms: house.rooms.map(RoomValue::from),
        }
    }

    /// Whether the fight is nearly over for this house.
    pub fn is_low(self) -> bool {
        self.left_percent < LOW
    }
}

/// How much a house can still take, in percent, when `target` of it may fall. It is 0 exactly when
/// the house has lost.
pub fn left(destroyed: f32, target: f32) -> u8 {
    // Compared as whole percents, so that both ends of the scale are where the rules have them.
    let gone = u32::from(percent(destroyed)) * 100 / u32::from(percent(target).max(1));
    100_u32.saturating_sub(gone) as u8
}

/// A [`ToolState`] rounded to what the player can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "same as `ToolState`, in whole steps and seconds"
)]
pub enum Readiness {
    Ready,
    /// Holds 1 to [`STEPS`].
    Waiting(u8),
    /// Holds whole seconds.
    OnItsWay(u8),
    Broken,
    Empty,
    Off,
}

/// A [`ToolView`] rounded to what the player can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolValues {
    /// Which tool.
    pub tool: Tool,
    /// What it is doing.
    pub readiness: Readiness,
    /// Whether it is in the hand.
    pub in_use: bool,
    /// The key that chooses it. Only free play has more tools than keys.
    pub key: Option<GameAction>,
    /// Coins for each use, or 0.
    pub price: u32,
    /// The next use costs nothing, but usually it does.
    pub free: bool,
    /// The player can't pay for it now.
    pub too_expensive: bool,
    /// What is in it, and how much fits.
    pub ammo: Option<[u8; 2]>,
}

impl ToolValues {
    fn new(tool: &ToolView, key: Option<GameAction>, coins: u32) -> Self {
        Self {
            tool: tool.tool,
            readiness: tool.state.into(),
            in_use: tool.in_use,
            key,
            price: tool.price,
            free: tool.free,
            too_expensive: tool.price > coins,
            ammo: tool.ammo,
        }
    }
}

/// Everything that the player has with them. Rocks have a key of their own, and the other tools
/// have the number keys, in the order of the row.
pub fn arsenal(view: &FightView<'_>) -> impl Iterator<Item = ToolValues> {
    let coins = view.coins;
    let mut keys = GameAction::TOOLS.into_iter();
    view.tools.iter().map(move |tool| {
        let key = match tool.tool {
            Tool::Rocks => Some(GameAction::Rocks),
            Tool::Item(_) => keys.next(),
        };
        ToolValues::new(tool, key, coins)
    })
}

/// The tools in the one row at the bottom, in the order of their keys. What has no key joins them at
/// the end for as long as the player holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row(pub [Option<ToolValues>; ROW_PLACES]);

impl Row {
    fn new(view: &FightView<'_>) -> Self {
        let shown = arsenal(view).filter(|tool| tool.key.is_some() || tool.in_use);
        let mut places = [None; ROW_PLACES];
        for (place, mut tool) in places.iter_mut().zip(shown) {
            // The panel of the parcel has these keys now.
            let taken = |key| PICKS.contains(&key) && view.helps.is_some();
            tool.key = tool.key.filter(|key| !taken(*key));
            *place = Some(tool);
        }
        Self(places)
    }

    /// What the player has in the hand, or the machine that they hold on to.
    pub fn in_use(&self) -> Option<Tool> {
        let mut used = self.0.iter().flatten().filter(|tool| tool.in_use);
        used.next().map(|tool| tool.tool)
    }
}

/// What to do with a phone in the hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneLine {
    /// Holds how many coins are missing.
    CoinsMissing(u32),
    /// Look at the other side of the fence first.
    PointAtTheirSide,
    /// Click now.
    ReadyToCall,
    /// Holds whole seconds until the piano lands.
    OnItsWay(u8),
    /// The line is busy.
    Wait,
}

/// The one line above the row. Only the most important one shows, see [`FightValues::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// The player lies on the ground for this many whole seconds.
    Down(u8),
    /// Why the last thing the player tried did nothing.
    Refused(Refusal),
    /// The player has to dance.
    Dances,
    /// What has just happened to a parcel or a room.
    News(News),
    /// What the call in the hand needs.
    Call(Item, PhoneLine),
    /// Smoke hides the player.
    Hidden,
    /// The player is quick for this many whole seconds.
    Quick(u8),
}

/// An [`Aim`] in whole steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "same as `Aim`, in whole steps")]
pub enum AimValue {
    Look,
    /// Holds 0 to [`STEPS`].
    Power(u8),
    Mark {
        allowed: bool,
    },
}

/// A [`Cue`] in whole steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CueValue {
    /// The moment comes. Holds 0 to [`STEPS`], which is right before it.
    Close(u8),
    /// A click is perfect now.
    Now,
}

impl From<Cue> for CueValue {
    fn from(cue: Cue) -> Self {
        if cue.perfect {
            Self::Now
        } else {
            Self::Close(steps(cue.close))
        }
    }
}

/// A [`Threat`] in whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "same as `Threat`, in whole seconds")]
pub struct ThreatValues {
    pub attack: Item,
    pub degrees: i16,
    pub on_you: bool,
    pub seconds: u8,
    pub special: bool,
}

/// How the player can end a special move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// Knock the neighbour over, once it has begun.
    KnockOver,
    /// Throw things at what they use.
    Hit,
    /// Use this tool.
    Use(Item),
    /// This tool would do it, but the player does not have it.
    Lacks(Item),
}

/// A [`SpecialView`] rounded to what the player can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialValues {
    /// The move of this neighbour.
    pub special: Special,
    /// The tool that [`Special::Copy`] has chosen.
    pub copies: Option<Item>,
    /// The tool that does the work.
    pub item: Option<Item>,
    /// What to do about it.
    pub stop: Stop,
    /// Where the arrow points.
    pub degrees: Option<i16>,
    /// Whole seconds until it begins. `None` while it goes on.
    pub seconds: Option<u8>,
}

impl SpecialValues {
    /// `None` once it goes on and the player has nothing to stop it with. Then each attack of it says
    /// what helps.
    fn new(view: &SpecialView) -> Option<Self> {
        let what = &view.what;
        let seconds = match what.state {
            SpecialState::Warns { left, .. } => Some(whole_seconds(left)),
            SpecialState::Runs { .. } => None,
        };
        // Whoever breaks the machine stops it too.
        let machine = matches!(what.shows(), Special::Cannon | Special::Laser);
        let stop = match what.answer() {
            Answer::KnockOver => Stop::KnockOver,
            Answer::Hit => Stop::Hit,
            Answer::Use(item) if view.has_answer => Stop::Use(item),
            Answer::Use(item) if seconds.is_some() => Stop::Lacks(item),
            Answer::Use(_) if machine => Stop::Hit,
            Answer::Use(_) => return None,
        };
        Some(Self {
            special: what.special,
            copies: what.copies,
            item: special_item(what),
            stop,
            degrees: view.way.map(|way| way.degrees),
            seconds,
        })
    }
}

/// A [`FightView`] rounded to what the player can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "same as `FightView`")]
pub struct FightValues {
    pub yours: HouseValues,
    pub theirs: HouseValues,
    pub coins: u32,
    pub planks: Option<u8>,
    pub carried: [u8; 3],
    pub haul: Option<Named>,
    pub row: Row,
    pub aim: AimValue,
    /// The room that matters that the player aims at, and how it is.
    pub aims_at: Option<(RoomKind, RoomValue)>,
    /// Holds the part that is done, 0 to [`STEPS`].
    pub prompt: Option<(Prompt, u8)>,
    pub threats: [Option<ThreatValues>; MAX_THREATS],
    pub special: Option<SpecialValues>,
    pub family: FamilyView,
    pub line: Option<Line>,
    pub cue: Option<CueValue>,
    pub leads_to: Option<Pick>,
    pub helps: Option<[bool; Help::ALL.len()]>,
    /// Holds whole seconds.
    pub triumph: Option<u8>,
}

impl FightValues {
    /// Rounds a view.
    pub fn new(view: &FightView<'_>, refusal: Option<Refusal>) -> Self {
        let down_s = whole_seconds(view.down_s);
        let call = |tool: &ToolView| match tool.tool {
            Tool::Item(item) if tool.in_use && tool.tool.is_phone() => {
                let missing = tool.price.saturating_sub(view.coins);
                let line = phone_line(tool.state.into(), missing, view.aim);
                Some(Line::Call(item, line))
            }
            _ => None,
        };
        let call = view.tools.iter().find_map(call);
        // The line about the call says it already, and how many are missing.
        let counts_coins = matches!(call, Some(Line::Call(_, PhoneLine::CoinsMissing(_))));
        let refusal = refusal.filter(|why| !(*why == Refusal::NotEnoughCoins && counts_coins));
        let line = match down_s {
            0 => {
                let mood = view.mood.map(|mood| match mood {
                    Mood::Dances => Line::Dances,
                    Mood::Hidden => Line::Hidden,
                    Mood::Quick(seconds) => Line::Quick(whole_seconds(seconds)),
                });
                let dances = mood.filter(|mood| *mood == Line::Dances);
                let refusal = refusal.map(Line::Refused);
                let news = view.news.map(Line::News);
                refusal.or(dances).or(news).or(call).or(mood)
            }
            _ => Some(Line::Down(down_s)),
        };
        let yours = HouseValues::new(view.yours, view.target);
        let theirs = HouseValues::new(view.theirs, view.target);
        // After a win no room matters any more.
        let aims_at = view
            .aims_at
            .filter(|_| down_s == 0 && view.triumph_s.is_none());
        Self {
            yours,
            theirs,
            aims_at: aims_at.map(|(owner, kind)| {
                let house = match owner {
                    Owner::You => yours,
                    Owner::Neighbour => theirs,
                };
                (kind, house.rooms[kind.index()])
            }),
            coins: view.coins,
            // Nothing breaks the player's house any more.
            planks: view.planks.filter(|_| view.triumph_s.is_none()),
            carried: view.carried,
            haul: view.haul,
            row: Row::new(view),
            aim: match view.aim {
                _ if down_s > 0 => AimValue::Look,
                Aim::Look => AimValue::Look,
                Aim::Power(power) => AimValue::Power(steps(power)),
                Aim::Mark { allowed } => AimValue::Mark { allowed },
            },
            prompt: view
                .prompt
                .filter(|_| down_s == 0)
                .map(|(prompt, done)| (prompt, steps(done))),
            threats: view.threats.map(|threat| {
                // The fight is won, so nothing has to be stopped any more.
                threat
                    .filter(|_| view.triumph_s.is_none())
                    .map(|threat| ThreatValues {
                        attack: threat.attack,
                        degrees: threat.way.degrees,
                        on_you: threat.on_you,
                        seconds: whole_seconds(threat.seconds),
                        special: threat.special,
                    })
            }),
            special: view
                .special
                .filter(|_| view.triumph_s.is_none())
                .and_then(|special| SpecialValues::new(&special)),
            // On the ground the player asks for nothing, and nobody listens who is busy.
            family: FamilyView {
                order: view
                    .family
                    .order
                    .filter(|_| down_s == 0 && view.family.waits()),
                ..view.family
            },
            line,
            cue: view.cue.filter(|_| down_s == 0).map(CueValue::from),
            leads_to: view.leads_to,
            helps: view.helps,
            triumph: view.triumph_s.map(whole_seconds),
        }
    }
}

fn phone_line(readiness: Readiness, missing: u32, aim: Aim) -> PhoneLine {
    match readiness {
        Readiness::OnItsWay(seconds) => PhoneLine::OnItsWay(seconds),
        Readiness::Waiting(_) | Readiness::Broken | Readiness::Empty | Readiness::Off => {
            PhoneLine::Wait
        }
        Readiness::Ready if missing > 0 => PhoneLine::CoinsMissing(missing),
        Readiness::Ready if aim == (Aim::Mark { allowed: true }) => PhoneLine::ReadyToCall,
        Readiness::Ready => PhoneLine::PointAtTheirSide,
    }
}

impl From<ToolState> for Readiness {
    fn from(state: ToolState) -> Self {
        match state {
            ToolState::Ready => Self::Ready,
            // Rounded up, so it only looks ready when it is.
            ToolState::Waiting { left } => {
                match (left.clamp(0.0, 1.0) * f32::from(STEPS)).ceil() as u8 {
                    0 => Self::Ready,
                    left => Self::Waiting(left),
                }
            }
            ToolState::OnItsWay { seconds } => Self::OnItsWay(whole_seconds(seconds)),
            ToolState::Broken => Self::Broken,
            ToolState::Empty => Self::Empty,
            ToolState::Off => Self::Off,
        }
    }
}

/// Adds up coins that come in shortly after each other, for one "+25" instead of ten small ones.
#[derive(Debug, Clone, Copy, Default)]
pub struct Earnings {
    coins: Option<u32>,
    change: i64,
    until_ms: f64,
}

impl Earnings {
    /// Takes the coins of this frame and gives the change to show, or 0.
    pub fn update(&mut self, coins: u32, now_ms: f64) -> i64 {
        let change = i64::from(coins) - i64::from(self.coins.replace(coins).unwrap_or(coins));
        if now_ms >= self.until_ms {
            self.change = 0;
        }
        if change != 0 {
            // Paying is news of its own. It must not hide in what just came in.
            let same_kind = change.signum() == self.change.signum();
            self.change = change + if same_kind { self.change } else { 0 };
            self.until_ms = now_ms + EARNINGS_MS;
        }
        self.change
    }
}

/// Whole percent, rounded down so a win never shows too early. The tiny extra makes 0.7 read as
/// 70, which a float would otherwise miss.
pub fn percent(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 100.0 + 1e-3) as u8
}

/// Rounded up, so that 0 means now.
fn whole_seconds(seconds: f32) -> u8 {
    seconds.max(0.0).ceil() as u8
}

fn steps(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * f32::from(STEPS)).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_left_exactly_when_the_house_has_lost() {
        assert_eq!(left(0.0, 0.7), 100);
        assert_eq!(left(0.699, 0.7), 2);
        assert_eq!(left(0.7, 0.7), 0);
        let house = |destroyed| {
            let view = HouseView {
                destroyed,
                cracking: 2,
                ..HouseView::default()
            };
            HouseValues::new(view, 0.7)
        };
        assert!(house(0.6).is_low() && house(0.6).cracking == 2);
        assert_eq!(house(0.7).cracking, 0);
    }

    #[test]
    fn only_what_matters_most_shows() {
        let tools = [ToolView {
            in_use: true,
            price: 60,
            ..ToolView::new(Tool::PLANE)
        }];
        let view = FightView {
            tools: &tools,
            coins: 45,
            ..FightView::default()
        };
        let short = Line::Call(Item::Plane, PhoneLine::CoinsMissing(15));
        let line = |view: FightView<'_>, refusal| FightValues::new(&view, refusal).line;
        assert_eq!(line(view, None), Some(short));
        assert_eq!(line(view, Some(Refusal::NotEnoughCoins)), Some(short));
        let broken = Some(Refusal::Broken);
        assert_eq!(line(view, broken), Some(Line::Refused(Refusal::Broken)));
        let parcel = FightView {
            news: Some(News::Comes(Owner::You)),
            ..view
        };
        assert_eq!(line(parcel, None), parcel.news.map(Line::News));
        assert_eq!(line(parcel, broken), line(view, broken));
        let mut aims = FightView {
            aims_at: Some((Owner::Neighbour, RoomKind::Living)),
            ..view
        };
        // The rim around a sign shows until the very end.
        aims.theirs.rooms[RoomKind::Living.index()] = RoomSign::Hurts { left: 0.1 };
        let beside = FightValues::new(&aims, None).aims_at;
        assert_eq!(beside, Some((RoomKind::Living, RoomValue::Hurts(1))));
        let down = FightView {
            down_s: 1.2,
            ..aims
        };
        assert_eq!(line(down, broken), Some(Line::Down(2)));
        assert_eq!(FightValues::new(&down, None).aims_at, None);

        // What nobody can stop any more is no news, unless its machine can break.
        let stop = |special, state, has_answer| {
            let what = SpecialMove {
                owner: Owner::Neighbour,
                special,
                copies: None,
                state,
                target: None,
            };
            let special = SpecialView {
                what,
                has_answer,
                way: None,
            };
            SpecialValues::new(&special).map(|values| values.stop)
        };
        let warns = SpecialState::Warns { left: 2.0, of: 3.0 };
        let runs = SpecialState::Runs { left: 9.0 };
        let lacks = Stop::Lacks(Item::Hose);
        assert_eq!(stop(Special::Goats, warns, false), Some(lacks));
        assert_eq!(stop(Special::Goats, runs, false), None);
        assert_eq!(stop(Special::Laser, runs, false), Some(Stop::Hit));
    }

    #[test]
    fn a_tool_without_a_key_is_in_the_row_only_while_it_is_held() {
        let mut tools = vec![ToolView::new(Tool::Rocks)];
        let items = Item::ALL.iter().take(GameAction::TOOLS.len() + 2);
        tools.extend(items.map(|item| ToolView::new(Tool::Item(*item))));
        let row = |tools: &[ToolView]| {
            let view = FightView {
                tools,
                ..FightView::default()
            };
            let row = FightValues::new(&view, None).row.0;
            (row.iter().flatten().count(), row[0].unwrap().key)
        };
        assert_eq!(row(&tools), (11, Some(GameAction::Rocks)));
        tools[12].in_use = true;
        assert_eq!(row(&tools).0, ROW_PLACES);
    }

    #[test]
    fn an_open_parcel_borrows_the_first_three_keys() {
        let mut tools = vec![ToolView::new(Tool::Rocks)];
        tools.extend(
            Item::ALL
                .iter()
                .map(|item| ToolView::new(Tool::Item(*item))),
        );
        let keys = |helps| {
            let view = FightView {
                tools: &tools[..6],
                helps,
                ..FightView::default()
            };
            let row = FightValues::new(&view, None).row.0;
            row.iter()
                .flatten()
                .filter(|tool| tool.key.is_some())
                .count()
        };
        assert_eq!(keys(None), 6);
        assert_eq!(keys(Some([true; 3])), 3);
    }

    #[test]
    fn tool_only_looks_ready_when_it_is() {
        let readiness = |left| Readiness::from(ToolState::Waiting { left });
        assert_eq!(readiness(0.001), Readiness::Waiting(1));
        assert_eq!(readiness(0.0), Readiness::Ready);
        assert_eq!(readiness(1.0), Readiness::Waiting(STEPS));
    }
}
