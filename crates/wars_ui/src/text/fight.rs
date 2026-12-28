//! The words on the display during a fight.

use std::borrow::Cow;

use wars_core::{Owner, RoomKind};
use wars_tools::{Cooking, Help, Item, Special, Supply, Way};

use crate::fight::{
    HouseValues, Line, Named, News, PhoneLine, Praise, Prompt, Readiness, Refusal, RoomValue,
    SpecialValues, Stop, ThreatValues, Tool, ToolValues,
};

/// On a machine that nobody has switched on.
pub const OFF: &str = "Off";
/// The coins, for screen readers.
pub const COINS: &str = "Coins";
/// The planks, for screen readers.
pub const PLANKS: &str = "Planks";
/// Things for the machines that the player carries, for screen readers.
pub fn supply(supply: Supply) -> &'static str {
    match supply {
        Supply::Stones => "Stones",
        Supply::Potatoes => "Potatoes",
        Supply::Rockets => "Rockets",
    }
}

/// What the player did well. The coins stand beside it.
pub fn praise(praise: Praise) -> String {
    match praise {
        Praise::Block { .. } => "Perfect!".to_owned(),
        Praise::Combo { tools, .. } => format!("Combo x{tools}"),
        Praise::Delayed => "Delayed, not stopped".to_owned(),
        Praise::Stopped => "Well stopped!".to_owned(),
    }
}

/// On a call that costs nothing this time.
pub const FREE: &str = "Free";
/// Before the three things in a parcel.
pub const PICK: &str = "Pick one";
/// After a win, while the rest may still fall.
pub const TRIUMPH: &str = "You won! Flatten the rest";
/// The key that ends it at once, and what it does.
pub const TRIUMPH_ENDS: [&str; 2] = ["Esc", "ends it"];

/// Something in a parcel, or why it is of no use to the player.
pub fn help(help: Help, does_something: bool) -> &'static str {
    match (help, does_something) {
        (Help::Machines, true) => "Machines ready",
        (Help::Machines, false) => "No machine here",
        (Help::Call, true) => "One free call",
        (Help::Call, false) => "Nobody to call",
        (Help::Shelter, _) => "House safe for 15\u{a0}s",
    }
}

/// What is in a machine.
pub fn ammo([loads, most]: [u8; 2]) -> String {
    format!("{loads}/{most}")
}

/// Before what the player has to do when an attack comes.
const RUN: &str = "Get away!";

/// Name of a tool.
pub fn tool(tool: Tool) -> &'static str {
    match tool {
        Tool::Rocks => "Rocks",
        Tool::Item(item) => item.name(),
    }
}

/// A tool on the display, for screen readers.
pub fn tool_state(values: ToolValues) -> String {
    let name = tool(values.tool);
    let state = match values.readiness {
        Readiness::Broken => "broken",
        Readiness::Waiting(_) => "loading",
        Readiness::OnItsWay(_) => "on its way",
        Readiness::Empty => "empty",
        Readiness::Off => "switched off",
        Readiness::Ready if values.too_expensive => "not enough coins",
        Readiness::Ready if values.free => "free this time",
        Readiness::Ready => "ready",
    };
    match values.ammo {
        Some(ammo) => format!("{name}, {state}, {}", self::ammo(ammo)),
        None => format!("{name}, {state}"),
    }
}

/// How much of a house is left.
pub fn left(percent: u8) -> String {
    format!("{percent}%")
}

/// A house on the display, for screen readers.
pub fn house(name: &str, house: HouseValues) -> String {
    let left = left(house.left_percent);
    let safe = match house.sheltered {
        0 => String::new(),
        seconds => format!(", safe for {seconds} s"),
    };
    let cracking = match house.cracking {
        0 => String::new(),
        1 => ", a room is cracking".to_owned(),
        rooms => format!(", {rooms} rooms are cracking"),
    };
    let rooms: String = RoomKind::ALL
        .into_iter()
        .zip(house.rooms)
        .filter_map(|(kind, value)| {
            let state = match value {
                RoomValue::Whole => return None,
                RoomValue::Cracks => "cracks",
                RoomValue::Hurts(_) => "just lost",
                RoomValue::Lost => "lost",
            };
            Some(format!(", {} {state}", room(kind)))
        })
        .collect();
    format!("{name}: {left} left{cracking}{safe}{rooms}")
}

/// A room that matters.
fn room(kind: RoomKind) -> &'static str {
    match kind {
        RoomKind::Kitchen => "kitchen",
        RoomKind::Living => "living room",
        RoomKind::Bathroom => "bathroom",
        RoomKind::Bedroom => "bedroom",
    }
}

/// Coins that just came in or went out.
pub fn coins_change(change: i64) -> String {
    match change {
        0 => String::new(),
        ..0 => format!("\u{2212}{}", change.unsigned_abs()),
        1.. => format!("+{change}"),
    }
}

/// The line above the row.
pub fn line(line: Line) -> String {
    match line {
        Line::Down(seconds) => format!("Up again in {seconds}"),
        Line::Refused(why) => refusal(why).to_owned(),
        Line::Dances => "You have to dance! Run behind a wall.".to_owned(),
        Line::News(news) => self::news(news).to_owned(),
        Line::Hidden => "The smoke hides you".to_owned(),
        Line::Quick(seconds) => format!("Well fed! You are quick for {seconds} s"),
        Line::Call(item, line) => phone(item, line),
    }
}

fn news(news: News) -> &'static str {
    match news {
        News::Comes(Owner::You) => "A parcel for you!",
        News::Comes(Owner::Neighbour) => "They get a parcel. Once it lands, smash it with a rock!",
        News::Smashed(Owner::You) => "They smashed your parcel. How rude.",
        News::Smashed(Owner::Neighbour) => "Smashed! Return to sender.",
        News::TheyPicked(Help::Machines) => "Their parcel: all their machines are ready again",
        News::TheyPicked(Help::Call) => "Their parcel: their next call is free",
        News::TheyPicked(Help::Shelter) => "Their parcel: nothing breaks their house for 15 s",
        News::RoomLost(Owner::You, room) => match room {
            RoomKind::Kitchen => "Kitchen lost. Hand tools take longer for a minute",
            RoomKind::Living => "Living room lost. Calls take longer for a minute",
            RoomKind::Bathroom => "Bathroom lost. Your machines are slower for a minute",
            RoomKind::Bedroom => "Bedroom lost. A hit keeps you down longer for a minute",
        },
        News::RoomLost(Owner::Neighbour, room) => match room {
            RoomKind::Kitchen => "Their kitchen is gone. Their hand tools are slower for a minute",
            RoomKind::Living => "Their living room is gone. Their calls take longer for a minute",
            RoomKind::Bathroom => "Their bathroom is gone. Their machines are slower for a minute",
            RoomKind::Bedroom => "Their bedroom is gone. A hit keeps them down longer for a minute",
        },
    }
}

/// What to do with the phone in the hand.
fn phone(item: Item, line: PhoneLine) -> String {
    match line {
        PhoneLine::CoinsMissing(coins) => format!("{coins} coins short"),
        PhoneLine::PointAtTheirSide => "Look over the fence".to_owned(),
        PhoneLine::ReadyToCall => match item {
            Item::Crane => "Hit it there",
            Item::WaterTruck => "Pour it there, best at a corner",
            Item::Pizza => "Order now, they pay",
            Item::Storm => "Let the tornado walk there",
            Item::Thundercloud => "Strike there, best near a machine",
            Item::Hail => "Let it hail there",
            Item::Cyclone => "Turn around this place",
            _ => "Drop it there",
        }
        .to_owned(),
        PhoneLine::OnItsWay(0) => match item {
            Item::Crane | Item::WaterTruck => "Hard at work",
            Item::Pizza => "At their door",
            _ if item.storm().is_some() => "Look at that!",
            _ => "Look up!",
        }
        .to_owned(),
        PhoneLine::OnItsWay(seconds) => match item {
            Item::Pizza => format!("Rings in {seconds}"),
            Item::Storm => format!("Tornado in {seconds}"),
            Item::Thundercloud => format!("Lightning in {seconds}"),
            Item::Hail => format!("Hail in {seconds}"),
            Item::Cyclone => format!("Cyclone in {seconds}"),
            Item::WaterTruck => format!("Pours in {seconds}"),
            _ => format!("Lands in {seconds}"),
        },
        PhoneLine::Wait => "The line is busy".to_owned(),
    }
}

/// What the use key does here. `haul` is what the player has in both arms.
pub fn prompt(prompt: Prompt, haul: Option<Named>) -> Cow<'static, str> {
    let words = match prompt {
        Prompt::HoldMachine(item) => {
            let verb = match item.way() {
                Way::Shield => "Carry",
                _ => "Use",
            };
            return format!("{verb} the {}", item.name().to_lowercase()).into();
        }
        Prompt::Load(item) => return format!("Load the {}", item.name().to_lowercase()).into(),
        Prompt::SwitchOn(item) => {
            return format!("Switch on the {}", item.name().to_lowercase()).into();
        }
        Prompt::LetGo => "Step away",
        Prompt::PutDown => "Put it down here",
        Prompt::Repair => "Hold to repair",
        Prompt::NailPlanks => "Hold to nail planks",
        Prompt::HoldUpRoom => "Hold to put up a support",
        Prompt::OpenParcel => "Hold to open your parcel",
        Prompt::TakePlanks => "Take planks",
        Prompt::TakeUp(Item::CardboardHouse) => "Take the cardboard house down",
        Prompt::TakeUp(Item::RemoteCar) => "Pick the car up",
        Prompt::TakeUp(_) => "Roll the rug up",
        Prompt::Cook(Cooking::PutOn) => "Put a sausage on",
        Prompt::Cook(Cooking::TakeOff) => "Take the sausage off once it is golden",
        Prompt::Cook(Cooking::SetUp) => "Set the barbecue up again",
        Prompt::Take(thing) => {
            return format!("Take the {}, {} kg", thing.name, thing.kilograms).into();
        }
        Prompt::PutInto(item) => {
            return format!("Put it in the {}", item.name().to_lowercase()).into();
        }
        Prompt::DropOrThrow => {
            let it = haul.map_or("it".to_owned(), |thing| format!("the {}", thing.name));
            return format!("Put {it} down, or click to throw it").into();
        }
        Prompt::OpenDoor => "Open the door",
        Prompt::CloseDoor => "Close the door",
    };
    words.into()
}

/// What comes.
pub fn threat(threat: ThreatValues) -> &'static str {
    match threat.attack {
        Item::Catapult => "Catapult stone",
        Item::Plane => "Falling piano",
        Item::Crane => "Wrecking ball",
        Item::WaterTruck => "Water truck",
        Item::Pizza => "Pizza at your door",
        Item::Gnomes => "Garden gnome",
        Item::BowlingBall => "Bowling ball",
        Item::FryingPan => "Flying pan",
        Item::Slingshot => "Flower pot",
        Item::Fireworks => "Fireworks",
        Item::Lawnmower => "Runaway lawnmower",
        Item::Hose => "Pickle juice",
        Item::LeafBlower => "Wind",
        Item::Cannon => "Potatoes",
        Item::Laser => "Laser beam",
        Item::Mattress | Item::Mirror => "Shield",
        Item::TennisMachine => "Tennis balls",
        Item::Vacuum => "Flying furniture",
        Item::Washer => "Jumping washing machine",
        Item::Magnet => "Giant magnet",
        Item::Moles => "Moles",
        Item::Dog => "Thieving dog",
        Item::Goats => "Hungry goats",
        Item::Bees => "Bees",
        Item::Storm => "Tornado",
        Item::Trampoline => "Trampoline",
        Item::PaintBalloon => "Paint balloon",
        Item::ButterflyNet => "Butterfly net",
        Item::Rug => "Rug",
        Item::CardboardHouse => "Cardboard house",
        Item::Barbecue => "Barbecue",
        Item::RemoteCar => "Thieving car",
        Item::PartySpeaker => "Party music",
        Item::Thundercloud => "Lightning",
        Item::Hail => "Hail",
        Item::Cyclone => "Cyclone",
    }
}

/// The special move of a neighbour.
pub fn special(values: SpecialValues) -> Cow<'static, str> {
    let name = match values.special {
        Special::Gnomes => "Five gnomes in a row",
        Special::Slingshot => "Three quick shots",
        Special::Catapult => "A second catapult",
        Special::Dogs => "Three dogs at once",
        Special::Cannon => "All their potatoes at once",
        Special::Repairs => "Express repairs",
        Special::Laser => "A laser across your house",
        Special::Goats => "All the goats at once",
        Special::Calls => "Plane and crane together",
        Special::Copy => {
            let tool = values.copies.unwrap_or(Item::Gnomes).name().to_lowercase();
            return format!("Copycat: {tool}").into();
        }
    };
    name.into()
}

/// How to stop it.
pub fn special_advice(values: SpecialValues) -> Cow<'static, str> {
    let advice = match values.stop {
        // Before that, a hit only delays it.
        Stop::KnockOver if values.seconds.is_some() => "Knock them over once it starts",
        Stop::KnockOver => "Knock them over",
        Stop::Hit => match values.item {
            Some(Item::Moles) => "Throw a rock at the newest molehill",
            Some(Item::WaterTruck) => "Throw rocks at the driver",
            _ => "Break it",
        },
        Stop::Use(item) => match item {
            Item::Pizza => "Order them a pizza",
            Item::Mattress => "Put a mattress in the way",
            Item::Mirror => "Put a mirror in the way",
            Item::Hose => "Spray them with the hose",
            Item::Fireworks => "Light your fireworks",
            Item::LeafBlower => "Blow it away with a leaf blower",
            _ => return format!("Use the {}", item.name().to_lowercase()).into(),
        },
        Stop::Lacks(item) => {
            let tool = match item {
                Item::Pizza => "A pizza",
                Item::Mattress => "A mattress",
                Item::Mirror => "A mirror",
                Item::Hose => "A garden hose",
                Item::LeafBlower => "A leaf blower",
                _ => item.name(),
            };
            return format!("{tool} would stop it.\nA rock at them buys time.").into();
        }
    };
    advice.into()
}

/// What to do about it. `None` where the name and the arrow say everything.
pub fn threat_advice(threat: ThreatValues) -> Option<&'static str> {
    let advice = match threat.attack {
        Item::Moles => "Throw a rock at the newest molehill",
        Item::Goats if threat.special => "Use a hose, or throw a rock beside them",
        Item::Dog | Item::Goats => "Throw a rock beside them",
        Item::RemoteCar => "Throw a rock beside it",
        Item::Bees => "Run, or put a wall in between",
        Item::Storm => "Blow it away with a leaf blower, or run",
        Item::Thundercloud => "Stay away from machines, or blow the cloud away",
        Item::Hail => "Go inside, or blow the cloud away",
        Item::Cyclone => "Go inside, or into its calm middle",
        _ if threat.on_you => RUN,
        Item::Crane | Item::WaterTruck => "Throw rocks at the driver!",
        Item::Pizza => "Go there, or you pay for it",
        Item::TennisMachine => "Keep running, or hide",
        Item::Washer => "Throw rocks at it!",
        Item::Magnet => "It wants your things. Break it!",
        _ => return None,
    };
    Some(advice)
}

/// Why nothing happened.
fn refusal(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotEnoughCoins => "Not enough coins. Damage to their house earns more.",
        Refusal::StillLoading => "Still loading.",
        Refusal::Broken => "It is broken. Repair it first.",
        Refusal::LineBusy => "They are still there from your last call.",
        Refusal::LineDamaged => "Your phone line is damaged. Try again in a moment.",
        Refusal::CannotMarkThere => "Point at something on their side of the fence.",
        Refusal::NoPlanks => "No planks left. There are more on the pile in your garden.",
        Refusal::NothingToLoad(item) => match item.supply() {
            Some(Supply::Potatoes) => "Pick up potatoes in your garden first.",
            Some(Supply::Rockets) => "Pick up rockets in your garden first.",
            _ => "Pick up stones in your garden first, or bring something from your house.",
        },
        Refusal::TooBig(Item::Cannon) => {
            "Too big for the cannon. It takes small things up to 30 kg."
        }
        Refusal::TooBig(_) => "Too heavy for the slingshot. It takes things up to 110 kg.",
        Refusal::Full(_) => "It is full. Wait until it has fired.",
        Refusal::PlaneOnItsWay => "One piano at a time, please.",
        Refusal::NothingToSuck => "Point it at furniture in your own house or garden.",
        Refusal::NoMetal => "Nothing there sticks to a magnet.",
        Refusal::AnimalsOut => "They are still out. Wait until they are home.",
        Refusal::AnimalsRest => "They are tired. Give them a moment.",
        Refusal::NoWood => "No wooden wall there, and no planks.",
        Refusal::Raw => "Not golden yet. Wait for the ring.",
        Refusal::NotHeard => "The neighbour can't hear it. Get closer, with no wall in between.",
        Refusal::NoRoom => "No room there. Find free lawn, away from your house.",
        Refusal::NoUse(Help::Machines) => "You have no machine that it could help.",
        Refusal::NoUse(Help::Call) => "You have no phone number to call.",
        Refusal::NoUse(Help::Shelter) => "That does nothing now.",
        Refusal::NothingForFamily => {
            "Nothing to do there. Look at their house, or at your own things."
        }
    }
}
