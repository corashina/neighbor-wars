//! Joins the menus, the display and the saves to the game.

use wars_art::scenery::Kind;
use wars_core::{Owner, Relative};
use wars_gear::diary::{End, Fought};
use wars_gear::save::SaveDocument;
use wars_gear::save::{self, Loaded};
use wars_gear::{Diary, FreePlay, Progress, Shop};
use wars_guide::Lessons;
use wars_levels::{Campaign, House, Rules, Topic};
use wars_rival::Character;
use wars_tools::{Help, Item, Kit};
use wars_ui::dom::{LocalStore, Ui};
use wars_ui::fight::{FightView, left};
use wars_ui::guide::{GuideView, Tip};
use wars_ui::screens::{Ending, HouseReport, Mode, Pick};
use wars_ui::{GameAction, Settings, UiAction};
use wasm_bindgen::JsValue;
use web_sys::HtmlElement;

use crate::page::Wish;
use crate::{Controls, Display, Fight, Helper, Playing, career};

/// The player sees a lost fight for this many seconds before the result covers it. A win has an end
/// of its own, see [`Fight::triumph`].
const SEE_THE_END: f32 = 4.0;

/// Frames between two saves of the diary, about five seconds.
const SAVE_EVERY: u32 = 300;

/// Seconds from the end of the fight to its result.
fn wait(winner: Owner) -> f32 {
    match winner {
        Owner::You => 0.0,
        Owner::Neighbour => SEE_THE_END,
    }
}

/// What the page has to do because of the menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Build this house afresh. Holds its place in the campaign.
    Start(usize),
    /// Forget the fight.
    Leave,
    /// Take over the settings.
    Settings,
    /// The player chose this among all tools.
    Take(Pick),
}

pub struct Menus {
    ui: Ui,
    campaign: Campaign,
    shop: Shop,
    /// The same goods with the rules of free play.
    free_shop: Shop,
    progress: Progress,
    free: FreePlay,
    mode: Mode,
    lessons: Lessons,
    diary: Diary,
    /// The frames until the diary is saved again.
    save_in: u32,
    /// The house being fought at, as its place in the campaign.
    house: Option<usize>,
    /// The result of this fight is saved, and the player sees it or has seen it.
    finished: bool,
}

impl Menus {
    /// Shows the title inside an element that covers the canvas.
    pub fn new(overlay: &HtmlElement) -> Result<Self, JsValue> {
        let explain = |error: &dyn std::fmt::Display| JsValue::from_str(&error.to_string());
        let campaign = wars_levels::campaign().map_err(|error| explain(&error))?;
        let ui = Ui::new(overlay)?;
        let shop = career::shop(&campaign);
        ui.fill_shop(shop.clone());
        let free_shop = shop.clone().for_free_play();
        let progress = ui.load::<Progress>();
        let mut progress = progress.unwrap_or_else(|| Progress::new(campaign.stock.start_coins));
        shop.settle(&mut progress);
        ui.show_progress(&progress, career::house_cards(&campaign, &progress));
        let free: FreePlay = load_quietly();
        let menus = Self {
            ui,
            campaign,
            shop,
            free_shop,
            progress,
            free,
            mode: Mode::default(),
            lessons: load_quietly(),
            diary: load_quietly(),
            save_in: 0,
            house: None,
            finished: false,
        };
        menus.free_changed();
        menus.ui.keep_diary(&menus.diary);
        Ok(menus)
    }

    pub fn house(&self, number: usize) -> &House {
        &self.campaign.houses[number]
    }

    /// What you and the neighbour bring into a fight at this place in the campaign.
    pub fn kits(&self, number: usize) -> [Kit; 2] {
        let campaign = &self.campaign;
        let house = &campaign.houses[number];
        match self.mode {
            Mode::Street => career::kits(campaign, &self.shop, &self.progress, house, self.mode),
            Mode::Free => {
                let shop = &self.free_shop;
                career::kits(campaign, shop, &self.free.player(shop), house, self.mode)
            }
        }
    }

    /// How the neighbour at this place in the campaign fights.
    pub fn rival(&self, number: usize) -> Character {
        career::rival(&self.progress, self.house(number), self.mode)
    }

    /// Who of the family comes along to the next fight.
    pub fn family(&self) -> Vec<Helper> {
        match self.mode {
            Mode::Street => career::family(&self.shop, &self.progress),
            Mode::Free => career::family(&self.free_shop, &self.free.player(&self.free_shop)),
        }
    }

    /// Yours and then the neighbour's.
    pub fn houses(&self, number: usize) -> [&House; 2] {
        self.campaign.pair(number)
    }

    /// What the player chose for the fight at the house with this place in the campaign.
    pub fn wish(&self, number: usize) -> Wish {
        let (sky, place) = match self.mode {
            Mode::Street => (None, None),
            Mode::Free => (self.free.sky.as_ref(), self.free.place.as_ref()),
        };
        let house = |id: &String| self.campaign.houses.iter().position(|h| h.id == *id);
        Wish {
            house: number,
            sky: sky.and_then(house).unwrap_or(number),
            place: place.and_then(|id| Kind::ALL.into_iter().find(|kind| kind.id() == id)),
        }
    }

    /// Covers the picture while this house is built. `None` shows the picture again.
    pub fn show_loading(&self, number: Option<usize>) {
        self.ui
            .show_loading(number.map(|number| self.house(number).name.as_str()));
    }

    pub fn rules(&self) -> &Rules {
        &self.campaign.rules
    }

    pub fn settings(&self) -> Settings {
        self.ui.settings()
    }

    /// Whether the world must stand still.
    pub fn is_paused(&self) -> bool {
        self.ui.is_paused()
    }

    /// Whether the player is in a fight, paused or not.
    pub fn in_house(&self) -> bool {
        self.house.is_some()
    }

    /// Passes the keys and the mouse on, or lets go of them while a menu is open. Returns what
    /// stands in the garden and was chosen by its key.
    pub fn steer(&self, controls: &mut Controls, kit: &Kit) -> Option<Item> {
        if self.ui.is_playing() {
            controls.turn(self.ui.take_look());
            controls.read(|action| self.ui.held(action));
            controls.choose(kit, |action| self.ui.take_pressed(action))
        } else {
            controls.release_all();
            None
        }
    }

    /// Takes something out of the player's open parcel with the keys, before [`Self::steer`] can take a
    /// tool with them. `helps` is `None` while no parcel is open. Returns what does nothing for them.
    pub fn pick(
        &self,
        controls: &mut Controls,
        helps: Option<[bool; Help::ALL.len()]>,
    ) -> Option<Help> {
        controls.pick(helps, |action| self.ui.take_pressed(action))
    }

    /// Whether the player wants to go back to their garden.
    pub fn wants_home(&self) -> bool {
        self.ui.take_pressed(GameAction::Garden)
    }

    /// Who of the family the player has just asked for something.
    pub fn asks(&self) -> impl Iterator<Item = Relative> {
        let pressed = |who: &Relative| self.ui.take_pressed(GameAction::ask(*who));
        Relative::ALL.into_iter().filter(pressed)
    }

    /// Forgets the keys that were pressed while a fight was built.
    pub fn forget_presses(&self) {
        for action in GameAction::ALL {
            self.ui.take_pressed(action);
        }
    }

    /// The house whose neighbour the player looks at before a fight, as its place in the campaign.
    pub fn looks_at(&self) -> Option<usize> {
        let id = self.ui.meets()?;
        self.campaign.houses.iter().position(|h| h.id == id)
    }

    /// The first house of the street that still stands. `None` once the player has won everywhere.
    pub fn next_house(&self) -> Option<usize> {
        let won = |id: &str| self.progress.house(id).is_some_and(|past| past.completed);
        self.campaign.houses.iter().position(|h| !won(&h.id))
    }

    /// Handles what the player chose since the last frame.
    pub fn take_requests(&mut self) -> Vec<Request> {
        let actions = self.ui.take_actions();
        actions
            .into_iter()
            .filter_map(|action| self.react(action))
            .collect()
    }

    fn react(&mut self, action: UiAction) -> Option<Request> {
        match action {
            UiAction::Play(mode) => {
                self.mode = mode;
                None
            }
            UiAction::StartHouse(id) => {
                let number = self.campaign.houses.iter().position(|h| h.id == id)?;
                Some(self.start(number))
            }
            UiAction::RestartHouse => {
                let number = self.house?;
                Some(self.start(number))
            }
            UiAction::LeaveHouse => {
                self.house = None;
                self.diary.leave();
                self.ui.keep_diary(&self.diary);
                Some(Request::Leave)
            }
            UiAction::Buy(id) => {
                // The button only works when it can be bought.
                if self.shop.buy(&mut self.progress, &id).is_ok() {
                    self.progress_changed();
                }
                None
            }
            UiAction::Pack(id) if self.mode == Mode::Free => {
                let mut player = self.free.player(&self.free_shop);
                if self.free_shop.pack(&mut player, &id).is_ok() {
                    self.free.remember(&self.free_shop, &player);
                    self.ui.save(&self.free);
                    self.free_changed();
                }
                None
            }
            UiAction::ChooseSky(sky) => {
                self.free.sky = sky;
                self.ui.save(&self.free);
                self.free_changed();
                None
            }
            UiAction::ChoosePlace(place) => {
                self.free.place = place;
                self.ui.save(&self.free);
                self.free_changed();
                None
            }
            UiAction::Pack(id) => {
                if self.shop.pack(&mut self.progress, &id).is_ok() {
                    self.progress_changed();
                }
                None
            }
            UiAction::SlowDown(id, slower) => {
                self.progress.slow_down(&id, slower);
                self.progress_changed();
                None
            }
            UiAction::ResetProgress => {
                self.progress = Progress::new(self.campaign.stock.start_coins);
                self.learnt(&Lessons::default());
                self.progress_changed();
                None
            }
            UiAction::Take(pick) => Some(Request::Take(pick)),
            UiAction::SettingsChanged => Some(Request::Settings),
            UiAction::Pause => {
                // The player may be on the way to their report.
                self.save_in = 0;
                None
            }
            UiAction::Resume => None,
        }
    }

    fn start(&mut self, number: usize) -> Request {
        self.house = Some(number);
        self.finished = false;
        self.diary.begin(Fought {
            house: self.house(number).id.clone(),
            free: self.mode == Mode::Free,
            slower: career::is_slower(&self.progress, self.house(number), self.mode),
            ..Fought::default()
        });
        self.ui.keep_diary(&self.diary);
        Request::Start(number)
    }

    /// Shows how the fight is going. Touches the page only where a visible value changed.
    pub fn show(&mut self, playing: &mut Playing, controls: &Controls) {
        if self.house.is_none() {
            return;
        }
        if let Some(why) = playing.take_refusal() {
            self.ui.refuse(why);
        }
        if let Some(praise) = playing.take_praise() {
            self.ui.praise(praise);
        }
        if let Some(seconds) = playing.take_paint() {
            self.ui.paint(seconds);
        }
        if self.ui.explains_tools() {
            playing.guide.tools_opened();
        }
        self.write_down(playing);
        let intent = controls.intent();
        let news = playing.news();
        let fight = &mut playing.fight;
        let display = Display::new(fight, &intent);
        self.ui.update_fight(&FightView {
            leads_to: playing.lead.goal(),
            news,
            ..display.view()
        });
        // Whoever pauses now sees the result at once. The pause menu would let them leave without it.
        // A look at the tools is no pause: they may want to choose one for the last seconds.
        let paused = self.ui.is_paused() && !self.ui.explains_tools();
        if let Some((winner, seconds)) = fight.winner()
            && !self.finished
            && (seconds > wait(winner) || paused)
        {
            fight.end_triumph();
            self.finish(winner, fight);
        }
    }

    /// Keeps the diary up to date, now and then in the browser too, in case the page is closed.
    fn write_down(&mut self, playing: &Playing) {
        let Some(now) = self.diary.now() else {
            return;
        };
        self.save_in = self.save_in.saturating_sub(1);
        let winner = playing.fight.winner();
        if self.save_in > 0 && winner.is_none() {
            return;
        }
        self.save_in = SAVE_EVERY;
        playing.note(now);
        now.end = match winner {
            Some((Owner::You, _)) => End::Won,
            Some((Owner::Neighbour, _)) => End::Lost,
            None => End::None,
        };
        self.ui.keep_diary(&self.diary);
    }

    /// What the fight at this house teaches. Free play teaches nothing on purpose.
    pub fn topic(&self, number: usize) -> Option<Topic> {
        let street = self.mode == Mode::Street;
        let house = self.campaign.houses.get(number).filter(|_| street)?;
        self.campaign.neighbour(&house.id)?.teaches
    }

    /// What the player has learnt so far.
    pub fn lessons(&self) -> Lessons {
        self.lessons.clone()
    }

    pub fn learnt(&mut self, lessons: &Lessons) {
        self.lessons = lessons.clone();
        self.ui.save(lessons);
    }

    /// `way` leads to what the player chose among all tools.
    pub fn show_guide(&self, view: &GuideView, way: Option<Tip>) {
        self.ui.lead(way);
        self.ui.show_guide(view);
    }

    fn finish(&mut self, winner: Owner, fight: &Fight) {
        let Some(number) = self.house else {
            return;
        };
        self.finished = true;
        let house = &self.campaign.houses[number];
        let theirs = fight.prize_share();
        let won = winner == Owner::You;
        let neighbour = self.campaign.neighbour(&house.id).cloned();
        let (who, beaten, gloats) =
            neighbour.map_or_else(Default::default, |n| (n.who, n.beaten, n.gloats));
        let mut report = HouseReport {
            id: house.id.clone(),
            who,
            says: if won { beaten } else { gloats },
            ending: if won { Ending::Won } else { Ending::Lost },
            theirs_left: left(theirs, fight.win_share()),
            yours_left: left(fight.damage(Owner::You), fight.win_share()),
            kept: 0,
            prize: 0,
            last: false,
            place: false,
            news: Vec::new(),
        };
        if self.mode == Mode::Free {
            self.ui.show_result(report);
            return;
        }
        let coins = fight.coins(Owner::You);
        let before = self.progress.clone();
        let pay = career::finish(
            &self.campaign,
            &mut self.progress,
            house,
            theirs,
            coins,
            won,
        );
        let news = self.shop.news(&before, &self.progress);
        report.kept = pay.kept;
        report.prize = pay.prize;
        report.last = career::beat_everybody(&self.campaign, &self.progress)
            && !career::beat_everybody(&self.campaign, &before);
        report.place = self.shop.places(&self.progress) > self.shop.places(&before);
        report.news = news.map(|one| [one.id.clone(), one.name.clone()]).collect();
        self.progress_changed();
        self.ui.show_result(report);
    }

    fn free_changed(&self) {
        let player = self.free.player(&self.free_shop);
        let cards = career::free_cards(&self.campaign);
        let (sky, place) = (self.free.sky.clone(), self.free.place.clone());
        self.ui.show_free_play(&player, cards, sky, place);
    }

    fn progress_changed(&self) {
        self.ui.save(&self.progress);
        let cards = career::house_cards(&self.campaign, &self.progress);
        self.ui.show_progress(&self.progress, cards);
    }
}

/// For what is not worth a message when it is lost: the hints already seen, and the tools packed in
/// free play.
fn load_quietly<T: SaveDocument + Default>() -> T {
    match save::load(&LocalStore) {
        Ok(Loaded::Latest(document) | Loaded::Backup(document)) => document,
        _ => T::default(),
    }
}
