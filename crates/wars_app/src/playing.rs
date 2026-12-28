//! The fight being played, with its sound, its hints and how it feels. It knows nothing about the
//! browser.

use std::collections::BTreeMap;

use wars_audio::{Director, Ear, Event as Heard, Fight as Ended, Scene};
use wars_audio_events::{SoundLink, ear};
use wars_core::{Owner, Relative, Who};
use wars_feel::Feel;
use wars_gear::diary::Fought;
use wars_guide::{Guide, Lessons};
use wars_levels::{House, Rules, Topic};
use wars_sim::Sim;
use wars_tools::{Event, Help, Item, Kit, Moment, STEP, Tool};
use wars_ui::GameAction;
use wars_ui::fight::{News, Praise, Refusal};
use wars_ui::guide::{GuideView, Tip};

use crate::{
    Fight, Helper, Intent, display,
    hands::Follow,
    lead::{self, Lead},
    neighbours,
};

/// News of a parcel or a room stays for so many seconds.
const NEWS: f32 = 5.0;

pub struct Playing {
    pub fight: Fight,
    pub feel: Feel,
    pub guide: Guide,
    pub hands: Follow,
    pub lead: Lead,
    sound: SoundLink,
    refusal: Option<Refusal>,
    praise: Option<Praise>,
    paint: Option<f32>,
    /// Steps since the start until somebody won, how many rocks the player threw, and how often they
    /// used each tool.
    steps: u32,
    rocks: u32,
    used: BTreeMap<&'static str, u32>,
    /// What has happened to a parcel or to rooms, and for how many seconds each is still news. The
    /// first one shows, and the others wait for it.
    news: Vec<(News, f32)>,
}

impl Playing {
    /// `sim` must be new and have the same `houses`: yours and the neighbour's. `kits` are what you
    /// and the neighbour bring. `seed` decides what
    /// happens by chance, `topic` is what the fight teaches, and `lessons` is what the player knows
    /// already.
    #[must_use]
    pub fn new(
        sim: Sim,
        houses: [&House; 2],
        rules: &Rules,
        kits: [Kit; 2],
        seed: u64,
        topic: Option<Topic>,
        lessons: Lessons,
    ) -> Self {
        let mut sound = SoundLink::new(&sim, rules.win_share);
        sound.person = neighbours::voice(&houses[Owner::Neighbour.index()].id);
        Self {
            feel: Feel::default(),
            hands: Follow::default(),
            lead: Lead::default(),
            guide: Guide::new(&sim, topic, lessons),
            sound,
            refusal: None,
            praise: None,
            paint: None,
            steps: 0,
            rocks: 0,
            used: BTreeMap::new(),
            news: Vec::new(),
            fight: Fight::new(sim, houses, rules, kits, seed),
        }
    }

    /// Moves the fight on by one step. `director` hears what happens, if there is sound.
    pub fn step(&mut self, intent: &Intent, director: Option<&mut Director>) {
        let fight = &mut self.fight;
        let (before, goes_on) = (fight.winner(), fight.goes_on());
        let pulled = fight.tools().power(Owner::You).unwrap_or(0.0);
        fight.step(intent);
        self.feel.step(fight.sim(), &intent.walk());
        if shoots_slingshot(fight) {
            self.feel.kick(pulled);
        }
        self.hands.step(fight);
        self.lead.step(fight.tools());
        let used = fight.tool_events();
        self.steps += u32::from(before.is_none());
        for (who, tool) in used.iter().filter_map(Event::use_of) {
            match (who, tool) {
                (Who::You, Tool::Rocks) => self.rocks += 1,
                (Who::You, Tool::Item(item)) => *self.used.entry(item.id()).or_default() += 1,
                _ => {}
            }
        }
        self.refusal = display::refusal(used, fight.tools(), intent.tool).or(self.refusal);
        self.praise = display::praise(used).or(self.praise);
        self.paint = display::paint(used).or(self.paint);
        // On the ground the player reads how long they still lie there.
        if fight.sim().down(Owner::You) <= 0.0
            && let Some((_, left)) = self.news.first_mut()
        {
            *left -= STEP;
        }
        self.news.retain(|(_, left)| *left > 0.0);
        for news in display::news(used) {
            let is_room = |news: &News| matches!(news, News::RoomLost(..));
            if is_room(&news) {
                self.news.push((news, NEWS));
            } else {
                // A parcel does not wait, and only the latest about it counts.
                self.news.retain(|(old, _)| is_room(old));
                self.news.insert(0, (news, NEWS));
            }
        }
        if fight.winner().is_some() {
            self.news.clear();
            self.guide.rest();
        }
        self.guide.step(
            fight.sim(),
            fight.tools(),
            used,
            fight.coins(Owner::You),
            intent.yaw,
        );
        let Some(director) = director else {
            return;
        };
        let neighbour = fight.neighbour(1.0).at.to_array();
        let events = fight.rival().events();
        let tools = goes_on.then(|| fight.tools());
        self.sound
            .step(fight.sim(), tools, events, neighbour, director);
        if let (None, Some((winner, _))) = (before, fight.winner()) {
            let voice = self.sound.person.voice();
            director.event(Heard::Fight(match winner {
                Owner::You => Ended::Won { neighbour, voice },
                Owner::Neighbour => Ended::Lost { neighbour, voice },
            }));
        }
    }

    /// Brings the player back to their garden.
    pub fn go_home(&mut self) {
        if self.fight.go_home() {
            self.feel.moved();
        }
    }

    /// Takes some of the family along. Call it once, before the first step.
    pub fn invite(&mut self, helpers: &[Helper]) {
        self.fight.invite(helpers);
        for helper in helpers {
            self.guide.family_comes(GameAction::ask(helper.who));
        }
    }

    /// Asks one of the family for what fits to the place that the player looks at.
    pub fn ask(&mut self, who: Relative, intent: &Intent) {
        if !self.fight.family().has(who) {
            return;
        }
        if self.fight.call(who, intent) {
            self.guide.family_asked();
        } else {
            self.refusal = Some(Refusal::NothingForFamily);
        }
    }

    /// Why the last press did nothing, once.
    pub fn take_refusal(&mut self) -> Option<Refusal> {
        self.refusal.take()
    }

    /// Writes down how the fight goes, for the report of a tester.
    pub fn note(&self, into: &mut Fought) {
        into.seconds = (self.steps as f32 * STEP) as u32;
        into.rocks = self.rocks;
        into.down =
            [Owner::You, Owner::Neighbour].map(|owner| (self.fight.damage(owner) * 100.0) as u8);
        let kit = self.fight.tools().kit(Owner::You).items();
        let times = |id: &str| self.used.get(id).copied().unwrap_or(0);
        into.tools = kit
            .map(|item| (item.id().to_owned(), times(item.id())))
            .collect();
    }

    /// The player asked for something in their parcel that does nothing for them.
    pub fn refuse(&mut self, help: Help) {
        self.refusal = Some(Refusal::NoUse(help));
    }

    /// What has just happened to a parcel or a room.
    #[must_use]
    pub fn news(&self) -> Option<News> {
        self.news.first().map(|(news, _)| *news)
    }

    /// What the player did well, once.
    pub fn take_praise(&mut self) -> Option<Praise> {
        self.praise.take()
    }

    /// How long the player has paint in the eyes, once after each hit.
    pub fn take_paint(&mut self) -> Option<f32> {
        self.paint.take()
    }

    /// What the guide shows to a player who looks along `yaw`.
    #[must_use]
    pub fn help(&self, yaw: f32) -> GuideView {
        self.guide.view(self.fight.sim(), yaw)
    }

    /// The way to what the player chose among all tools, or else to their parcel. `hints` says whether
    /// they want cards for new players: one that is more urgent, or explains the parcel, goes first.
    #[must_use]
    pub fn way(&self, yaw: f32, hints: bool) -> Option<Tip> {
        let eye = self.fight.sim().person().eye();
        let tools = self.fight.tools();
        let parcel = || {
            let waits = hints && self.guide.outranks_the_parcel() || self.fight.winner().is_some();
            (!waits).then(|| lead::parcel(tools, eye, yaw)).flatten()
        };
        lead::car(tools, eye, yaw)
            .or_else(|| self.lead.tip(tools, eye, yaw))
            .or_else(parcel)
    }

    /// Where the player listens from, and how the fight sounds in this frame.
    #[must_use]
    pub fn sound(&self, yaw: f32) -> (Ear, Scene) {
        let sim = self.fight.sim();
        (ear(sim.person().eye(), yaw), self.sound.scene(sim))
    }
}

/// Whether the player has let go of the slingshot in this step. The family uses it too.
fn shoots_slingshot(fight: &Fight) -> bool {
    let yours = fight.tools().user(Owner::You, Item::Slingshot) == Some(Who::You);
    yours
        && fight.tool_events().iter().any(|event| {
            matches!(
                event,
                Event::Used {
                    owner: Owner::You,
                    item: Item::Slingshot,
                    moment: Moment::Fires,
                    ..
                }
            )
        })
}
