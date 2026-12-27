//! Fixed moments of a fight, to look at one state of the display for as long as you like.
//! Open the page with `#` and one of these names, such as `#phone`. `#won`, `#perfect`, `#street`,
//! `#lost` and `#building` show the screens around a fight.

use wars_core::{Owner, Relative, RoomKind};
use wars_tools::{Cue, Help, Item, Special, SpecialMove, SpecialState};
use wars_ui::controls::GameAction;
use wars_ui::family::{FamilyView, Member, Order, Task};
use wars_ui::fight::{
    Aim, FightView, HouseView, Named, News, Praise, Prompt, Refusal, RoomSign, SpecialView, Threat,
    Tool, ToolState, ToolView,
};
use wars_ui::guide::{Height, Tip, Way, Word};
use wars_ui::screens::{Ending, Pick};

const FRIDGE: Named = Named {
    name: "fridge",
    kilograms: 90,
};
const ROCKS: ToolView = tool(Tool::Rocks, ToolState::Ready);
const PHONE: ToolView = tool(Tool::PLANE, ToolState::Ready);
const SLINGSHOT: ToolView = tool(Tool::Item(Item::Slingshot), ToolState::Ready);
const CATAPULT: ToolView = ToolView {
    ammo: Some([3, 4]),
    ..tool(Tool::Item(Item::Catapult), ToolState::Ready)
};

const fn tool(tool: Tool, state: ToolState) -> ToolView {
    ToolView {
        state,
        price: if matches!(tool, Tool::PLANE) { 60 } else { 0 },
        ..ToolView::new(tool)
    }
}

const fn held(tool: ToolView) -> ToolView {
    ToolView {
        in_use: true,
        ..tool
    }
}

const fn house(destroyed: f32, cracking: u8) -> HouseView {
    HouseView {
        destroyed,
        cracking,
        sheltered: 0.0,
        rooms: [RoomSign::Whole; 4],
    }
}

const fn sheltered(house: HouseView, seconds: f32) -> HouseView {
    HouseView {
        sheltered: seconds,
        ..house
    }
}

/// A house with its kitchen, living room, bathroom and bedroom in these states.
const fn with_rooms(house: HouseView, rooms: [RoomSign; 4]) -> HouseView {
    HouseView { rooms, ..house }
}

/// Every state of a room, for each side.
const YOUR_ROOMS: [RoomSign; 4] = [
    RoomSign::Whole,
    RoomSign::Cracks { left: 2.0 },
    RoomSign::Hurts { left: 40.0 },
    RoomSign::Lost,
];
const THEIR_ROOMS: [RoomSign; 4] = [
    RoomSign::Hurts { left: 12.0 },
    RoomSign::Lost,
    RoomSign::Whole,
    RoomSign::Cracks { left: 1.0 },
];

/// A tool whose next call costs nothing.
const fn free(tool: ToolView) -> ToolView {
    ToolView {
        price: 0,
        free: true,
        ..tool
    }
}

const BLOCKER: &[ToolView] = &[
    ROCKS,
    held(tool(Tool::Item(Item::Trampoline), ToolState::Ready)),
    PHONE,
    CATAPULT,
];
const FULL: &[ToolView] = &[
    held(ROCKS),
    ToolView {
        price: 90,
        ..tool(Tool::Item(Item::Crane), ToolState::Ready)
    },
    ToolView {
        price: 160,
        ..tool(Tool::Item(Item::WaterTruck), ToolState::Ready)
    },
    tool(Tool::PLANE, ToolState::OnItsWay { seconds: 4.2 }),
    tool(Tool::Item(Item::Bees), ToolState::Waiting { left: 0.6 }),
    tool(Tool::Item(Item::Gnomes), ToolState::Ready),
    tool(Tool::Item(Item::Hose), ToolState::Waiting { left: 0.4 }),
    CATAPULT,
    ToolView {
        ammo: Some([0, 6]),
        ..tool(Tool::Item(Item::Cannon), ToolState::Empty)
    },
    tool(Tool::Item(Item::Laser), ToolState::Off),
    tool(Tool::Item(Item::Washer), ToolState::Broken),
];

/// The same after a win, or with a free call from the parcel.
const FULL_AND_FREE: &[ToolView] = &{
    let mut all = [ROCKS; FULL.len()];
    let mut at = 0;
    while at < FULL.len() {
        all[at] = if FULL[at].price > 0 {
            free(FULL[at])
        } else {
            FULL[at]
        };
        at += 1;
    }
    all
};

const fn family(grandpa: Task, son: Task, order: Option<Order>) -> FamilyView {
    let grandpa = Member {
        who: Relative::Grandpa,
        task: grandpa,
    };
    let son = Member {
        who: Relative::Son,
        task: son,
    };
    FamilyView {
        members: [Some(grandpa), Some(son)],
        order,
    }
}

/// Everything, as in free play.
const EVERYTHING: [ToolView; Item::ALL.len() + 1] = {
    let mut all = [held(ROCKS); Item::ALL.len() + 1];
    let mut at = 0;
    while at < Item::ALL.len() {
        all[at + 1] = tool(Tool::Item(Item::ALL[at]), ToolState::Ready);
        at += 1;
    }
    all
};

/// How the fight ended, their share and then your share that fell, for the names of a result.
pub fn result(name: &str) -> Option<(Ending, f32, f32)> {
    match name {
        "won" | "street" => Some((Ending::Won, 0.74, 0.38)),
        "perfect" => Some((Ending::Won, 0.71, 0.0)),
        "lost" => Some((Ending::Lost, 0.46, 0.7)),
        _ => None,
    }
}

/// One moment.
pub struct Sample {
    pub view: FightView<'static>,
    pub refusal: Option<Refusal>,
    pub tip: Option<Tip>,
    /// What the player did well, and whether the player has paint in the eyes.
    pub praise: Option<Praise>,
    pub painted: bool,
}

impl Sample {
    pub fn named(name: &str) -> Option<Self> {
        let start = FightView {
            coins: 40,
            planks: Some(3),
            carried: [2, 0, 0],
            tools: const { &[held(ROCKS), PHONE, CATAPULT] },
            ..FightView::default()
        };
        let middle = FightView {
            yours: house(0.21, 0),
            theirs: house(0.34, 0),
            coins: 132,
            ..start
        };
        let calling = FightView {
            tools: const { &[ROCKS, held(PHONE), CATAPULT] },
            ..middle
        };
        let way = |degrees, metres| Way {
            degrees,
            metres,
            height: Height::Level,
        };
        let piano = Threat {
            attack: Item::Plane,
            way: way(0, 0),
            on_you: true,
            seconds: 3.4,
            special: false,
        };
        let stone = Threat {
            attack: Item::Catapult,
            way: way(-105, 6),
            on_you: false,
            seconds: 1.6,
            special: false,
        };
        let bees = Threat {
            attack: Item::Bees,
            seconds: 0.0,
            ..stone
        };
        let goats = Threat {
            attack: Item::Goats,
            seconds: 2.0,
            special: true,
            ..stone
        };
        let special = |special, copies, left, has_answer| {
            Some(SpecialView {
                what: SpecialMove {
                    owner: Owner::Neighbour,
                    special,
                    copies,
                    state: match left {
                        Some(left) => SpecialState::Warns { left, of: 6.0 },
                        None => SpecialState::Runs { left: 9.0 },
                    },
                    target: None,
                },
                has_answer,
                // Whoever stops goats looks at the goats.
                way: left.map(|_| way(30, 7)),
            })
        };
        let mut refusal = None;
        let mut tip = None;
        let mut praise = None;
        let mut painted = false;
        let blocks = |close, perfect| FightView {
            tools: BLOCKER,
            cue: Some(Cue { close, perfect }),
            threats: [Some(piano), None, None],
            ..middle
        };
        let view = match name {
            "start" => {
                tip = Some(Tip {
                    title: "Throw a rock",
                    words: &[
                        Word::Say("Hold"),
                        Word::Key(GameAction::Use),
                        Word::Say("for more power, then let go."),
                    ],
                    way: None,
                    brief: false,
                    done: false,
                });
                start
            }
            "power" => FightView {
                aim: Aim::Power(0.6),
                ..middle
            },
            "full-power" => FightView {
                tools: const { &[ROCKS, PHONE, held(SLINGSHOT)] },
                aim: Aim::Power(1.0),
                prompt: Some((Prompt::LetGo, 0.0)),
                ..middle
            },
            "empty" => {
                refusal = Some(Refusal::NothingToLoad(Item::Catapult));
                FightView {
                    tools: const {
                        &[
                            held(ROCKS),
                            ToolView {
                                ammo: Some([0, 4]),
                                ..tool(Tool::Item(Item::Catapult), ToolState::Empty)
                            },
                            tool(Tool::Item(Item::Laser), ToolState::Off),
                        ]
                    },
                    carried: [0; 3],
                    prompt: Some((Prompt::Load(Item::Catapult), 0.0)),
                    ..middle
                }
            }
            "phone" => FightView {
                aim: Aim::Mark { allowed: true },
                ..calling
            },
            "phone-elsewhere" => FightView {
                aim: Aim::Mark { allowed: false },
                ..calling
            },
            "phone-poor" => {
                refusal = Some(Refusal::NotEnoughCoins);
                FightView {
                    coins: 45,
                    aim: Aim::Mark { allowed: true },
                    ..calling
                }
            }
            "plane-coming" => FightView {
                tools: const {
                    &[
                        ROCKS,
                        held(tool(Tool::PLANE, ToolState::OnItsWay { seconds: 6.5 })),
                        tool(Tool::Item(Item::Catapult), ToolState::Waiting { left: 0.6 }),
                    ]
                },
                coins: 72,
                ..middle
            },
            "attack" => FightView {
                threats: [Some(stone), None, None],
                ..middle
            },
            // The ring closes, the right moment is there, and what a block pays.
            "ring" => blocks(0.55, false),
            "now" => blocks(1.0, true),
            "praise" | "combo" | "delayed" | "stopped" => {
                praise = Some(match name {
                    "delayed" => Praise::Delayed,
                    "stopped" => Praise::Stopped,
                    "combo" => Praise::Combo {
                        tools: 3,
                        coins: 15,
                    },
                    _ => Praise::Block { coins: 25 },
                });
                FightView {
                    tools: BLOCKER,
                    ..middle
                }
            }
            "painted" => {
                painted = true;
                middle
            }
            // An arrow leads to a machine that the player chose.
            "lead" => {
                tip = Some(Tip {
                    title: "Catapult",
                    words: &[
                        Word::Say("Walk up to it and press"),
                        Word::Key(GameAction::Interact),
                        Word::Say("to load it. Then it fires by itself."),
                    ],
                    way: Some(way(40, 9)),
                    brief: false,
                    done: false,
                });
                FightView {
                    leads_to: Some(Pick::Tool(Tool::Item(Item::Catapult))),
                    ..middle
                }
            }
            "repair" => FightView {
                yours: house(0.44, 1),
                planks: Some(1),
                tools: const {
                    &[
                        held(ROCKS),
                        PHONE,
                        tool(Tool::Item(Item::Catapult), ToolState::Broken),
                    ]
                },
                prompt: Some((Prompt::HoldUpRoom, 0.55)),
                ..middle
            },
            "down" => FightView {
                down_s: 1.8,
                ..middle
            },
            "end" => FightView {
                yours: house(0.58, 0),
                theirs: house(0.71, 0),
                coins: 1284,
                ..middle
            },
            // A player who has bought a lot.
            "full" => FightView {
                tools: FULL,
                carried: [3, 6, 2],
                family: family(
                    Task::Does(Order::Machines),
                    Task::Waits,
                    Some(Order::Attack(Tool::Rocks)),
                ),
                ..middle
            },
            "free" => FightView {
                tools: &EVERYTHING,
                ..middle
            },
            "family" => FightView {
                family: family(Task::Done(Order::Repair), Task::Down, None),
                ..middle
            },
            // The special move: a warning with and without the tool that stops it, a move that goes on,
            // and goats of a move for a player without a hose.
            "special" => FightView {
                special: special(Special::Goats, None, Some(2.4), true),
                ..middle
            },
            "special-lacks" => FightView {
                special: special(Special::Cannon, None, Some(2.4), false),
                ..middle
            },
            "special-knock" => FightView {
                special: special(Special::Gnomes, None, Some(5.6), true),
                ..middle
            },
            "special-copy" => FightView {
                special: special(Special::Copy, Some(Item::TennisMachine), Some(2.4), false),
                ..middle
            },
            "special-runs" => FightView {
                special: special(Special::Goats, None, None, true),
                threats: [Some(goats), None, None],
                ..middle
            },
            "special-goats" => FightView {
                threats: [Some(goats), None, None],
                ..middle
            },
            // The rooms that matter: all their states on both sides, what a loss costs, the sign beside
            // the aim, and a phone without a living room. Everywhere else they are whole.
            "rooms" => FightView {
                yours: with_rooms(house(0.32, 1), YOUR_ROOMS),
                theirs: with_rooms(house(0.41, 1), THEIR_ROOMS),
                aims_at: Some((Owner::Neighbour, RoomKind::Bedroom)),
                ..middle
            },
            "room-lost" | "their-room-lost" => {
                let yours = name == "room-lost";
                let owner = if yours { Owner::You } else { Owner::Neighbour };
                let [kitchen, bedroom] = [RoomKind::Kitchen, RoomKind::Bedroom];
                let mut rooms = [RoomSign::Whole; 4];
                let kind = if yours { kitchen } else { bedroom };
                rooms[kind.index()] = RoomSign::Hurts { left: 58.0 };
                let mut view = middle;
                let house = if yours {
                    &mut view.yours
                } else {
                    &mut view.theirs
                };
                house.rooms = rooms;
                view.news = Some(News::RoomLost(owner, kind));
                view
            }
            "room-aim" => FightView {
                aims_at: Some((Owner::Neighbour, RoomKind::Kitchen)),
                threats: [
                    Some(Threat {
                        way: way(90, 6),
                        ..stone
                    }),
                    None,
                    None,
                ],
                aim: Aim::Power(0.6),
                ..middle
            },
            "line-damaged" => {
                refusal = Some(Refusal::LineDamaged);
                FightView {
                    yours: with_rooms(house(0.32, 0), {
                        let mut rooms = [RoomSign::Whole; 4];
                        rooms[RoomKind::Living.index()] = RoomSign::Hurts { left: 25.0 };
                        rooms
                    }),
                    ..calling
                }
            }
            // The parcel: it comes, it can be opened, it is open, and what comes out of it.
            "parcel" | "at-parcel" => {
                let there = name == "at-parcel";
                tip = Some(Tip {
                    title: "Your parcel",
                    words: &[],
                    way: Some(way(20, if there { 1 } else { 6 })),
                    brief: true,
                    done: false,
                });
                FightView {
                    news: (!there).then_some(News::Comes(Owner::You)),
                    prompt: there.then_some((Prompt::OpenParcel, 0.6)),
                    ..middle
                }
            }
            "their-parcel" => FightView {
                news: Some(News::Comes(Owner::Neighbour)),
                ..calling
            },
            "pick" => FightView {
                helps: Some([true; 3]),
                ..middle
            },
            "pick-in-vain" => {
                refusal = Some(Refusal::NoUse(Help::Machines));
                FightView {
                    helps: Some([false, false, true]),
                    ..middle
                }
            }
            "shelter" => FightView {
                yours: sheltered(house(0.44, 2), 12.0),
                theirs: sheltered(house(0.24, 0), 4.0),
                tools: const { &[ROCKS, free(held(PHONE)), CATAPULT] },
                aim: Aim::Mark { allowed: true },
                ..middle
            },
            "triumph" => FightView {
                triumph_s: Some(12.4),
                tools: FULL_AND_FREE,
                ..Self::named("crowded")?.view
            },
            // Everything that can show at once.
            "crowded-special" => {
                tip = Self::named("start")?.tip;
                FightView {
                    news: Some(News::RoomLost(Owner::Neighbour, RoomKind::Bedroom)),
                    special: special(Special::Cannon, None, Some(2.4), false),
                    ..Self::named("crowded")?.view
                }
            }
            "crowded-pick" => {
                refusal = Some(Refusal::NoUse(Help::Call));
                tip = Self::named("start")?.tip;
                FightView {
                    yours: with_rooms(sheltered(house(0.55, 2), 14.0), YOUR_ROOMS),
                    theirs: with_rooms(sheltered(house(0.3, 11), 9.0), THEIR_ROOMS),
                    helps: Some([true, false, true]),
                    tools: FULL,
                    carried: [3, 6, 2],
                    ..Self::named("crowded")?.view
                }
            }
            "crowded" => {
                refusal = Some(Refusal::NoPlanks);
                tip = Self::named("start")?.tip;
                FightView {
                    yours: with_rooms(house(0.55, 2), YOUR_ROOMS),
                    theirs: with_rooms(house(0.66, 11), THEIR_ROOMS),
                    aims_at: Some((Owner::Neighbour, RoomKind::Bedroom)),
                    coins: 1284,
                    planks: Some(0),
                    aim: Aim::Mark { allowed: true },
                    prompt: Some((Prompt::DropOrThrow, 0.0)),
                    haul: Some(FRIDGE),
                    family: family(
                        Task::Does(Order::Attack(Tool::PLANE)),
                        Task::Waits,
                        Some(Order::Attack(Tool::PLANE)),
                    ),
                    threats: [Some(piano), Some(stone), Some(bees)],
                    ..calling
                }
            }
            _ => return None,
        };
        Some(Self {
            view,
            refusal,
            tip,
            praise,
            painted,
        })
    }
}
