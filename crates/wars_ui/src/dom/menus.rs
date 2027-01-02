//! Draws one menu screen. A screen is thrown away and drawn again whenever
//! something on it changes, which only happens when the player presses a button.

use super::album::{self, Kind, photo};
use super::build::{Control, Controls, add, add_text, mark_chosen};
use super::pictures;
use super::{arsenal, goods, settings, shop};
use crate::controls::GameAction;
use crate::family::FamilyView;
use crate::fight::ToolValues;
use crate::screens::{Command, Ending, HouseCard, HouseReport, Mode, Notice, Question, Screen};
use crate::settings::Settings;
use crate::street;
use crate::text::arsenal::READY;
use crate::text::{self, KeyLayout, button, heading};
use wars_gear::{Diary, Progress, Shop};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, HtmlElement};

/// What the player has in one of the modes.
#[derive(Default)]
pub(super) struct Player {
    pub progress: Progress,
    pub houses: Vec<HouseCard>,
    /// The house whose sky they have chosen for every fight.
    pub sky: Option<String>,
    /// The id of the place they have chosen for every fight.
    pub place: Option<String>,
}

/// Everything a menu may show.
pub(super) struct Content {
    pub mode: Mode,
    pub street: Player,
    pub free: Player,
    pub shop: Shop,
    /// The same goods with the rules of free play.
    pub free_shop: Shop,
    /// The ids of the goods in the order in which they stand in the shop, see
    /// [`order`](crate::shelves::order).
    pub shelves: Vec<String>,
    /// The id of what the player looks at in the shop or before a fight.
    pub looks_at: Option<String>,
    /// The house that the player has opened in the list.
    pub picked: Option<usize>,
    /// The browser can show the pictures of the game.
    pub photos: bool,
    /// What the player has with them in this fight, how many planks, and who helps.
    pub arsenal: Vec<ToolValues>,
    pub planks: Option<u8>,
    pub family: FamilyView,
    /// Id of the tool that the player has bought with the last press.
    pub just_bought: Option<String>,
    pub report: Option<HouseReport>,
    /// The player's fights, for a report about them.
    pub diary: Diary,
    /// The errors of this and earlier visits, and whether the report is in the clipboard.
    pub errors: String,
    pub copied: bool,
    pub settings: Settings,
    pub layout: KeyLayout,
    pub listening: Option<GameAction>,
    /// The last key pressed while listening can't be used.
    pub key_refused: bool,
    pub in_house: bool,
}

impl Content {
    pub fn is_free(&self) -> bool {
        self.mode == Mode::Free
    }

    /// The player in the mode that is open.
    pub fn player(&self) -> &Player {
        match self.mode {
            Mode::Street => &self.street,
            Mode::Free => &self.free,
        }
    }

    pub fn progress(&self) -> &Progress {
        &self.player().progress
    }

    /// The shop with the rules of the mode that is open.
    pub fn shop(&self) -> &Shop {
        match self.mode {
            Mode::Street => &self.shop,
            Mode::Free => &self.free_shop,
        }
    }

    /// What is printed on the key for an action.
    pub fn key(&self, action: GameAction) -> String {
        text::binding(self.settings.controls.binding(action), &self.layout)
    }

    /// Puts the player's own keys into a text about a tool.
    pub fn with_keys(&self, how: &str) -> String {
        let keys = text::arsenal::KEYS.map(|(_, action)| self.key(action));
        text::arsenal::with_keys(how, &keys)
    }
}

pub(super) type Drawn = Result<(), JsValue>;

/// Draws a screen into `parent` and fills in its controls.
pub(super) fn draw(
    parent: &Element,
    screen: Screen,
    content: &Content,
    controls: &mut Controls,
) -> Drawn {
    controls.screen = screen;
    match screen {
        Screen::Title => title(parent, content, controls),
        Screen::Houses => houses(parent, content, controls),
        Screen::Meet(house) => arsenal::meet(parent, house, content, controls),
        Screen::Shop => shop::draw(parent, content, controls),
        Screen::Playing => Ok(()),
        Screen::Arsenal => arsenal::during_a_fight(parent, content, controls),
        Screen::Pause => pause(parent, controls),
        Screen::Settings => settings::draw(parent, content, controls),
        Screen::Confirm(question) => confirm(parent, question, content, controls),
        Screen::Result(_) => result(parent, content, controls),
        Screen::Report => report(parent, content, controls),
        Screen::Notice(kind) => notice(parent, kind, controls),
    }
}

fn title(parent: &Element, content: &Content, controls: &mut Controls) -> Drawn {
    let page = panel(parent, "page title", text::GAME)?;
    let Player {
        houses, progress, ..
    } = &content.street;
    album::view(&page, Kind::Scene, album::STREET)?;
    // It hangs on the house in the picture, in planks.
    add_text(&page, "h1", "", text::GAME)?;
    let ways = add(&page, "nav", "")?;
    let next = match street::next(houses, progress).and_then(|next| houses.get(next)) {
        Some(house) => text::next(&house.who, &house.name),
        None if houses.is_empty() => String::new(),
        None => text::ALL_FLAT.to_owned(),
    };
    for (class, label, note, command) in [
        (
            "button main",
            button::PLAY,
            Some(text::PLAY_NOTE),
            Command::OpenHouses(Mode::Street),
        ),
        (
            "button",
            button::FREE_PLAY,
            Some(text::FREE_PLAY_NOTE),
            Command::OpenHouses(Mode::Free),
        ),
        ("button", button::SETTINGS, None, Command::OpenSettings),
    ] {
        let way = controls.button(&ways, class, "", command)?;
        add_text(&way, "b", "", label)?;
        if label == button::PLAY {
            add_text(&way, "span", "", &next)?;
        }
        way.set_attribute("aria-label", label)?;
        if let Some(note) = note {
            way.set_attribute("aria-description", note)?;
        }
    }
    Ok(())
}

/// What beating this neighbour pays.
pub(super) fn prize(parent: &Element, house: &HouseCard) -> Drawn {
    let line = add(parent, "span", "prize")?;
    pictures::icon(&line, "icon", pictures::COIN)?;
    add_text(&line, "span", "", &text::win(house.prize))?;
    Ok(())
}

/// Lets the player make a neighbour slower, or as fast as before, if the game offers that.
pub(super) fn offer(parent: &Element, house: &HouseCard, controls: &mut Controls) -> Drawn {
    let Some(slower) = house.slower else {
        return Ok(());
    };
    let offer = add(parent, "div", "offer")?;
    let words = text::offers_slower(&house.who);
    add_text(&offer, "p", "", &words)?;
    let command = Command::SlowDown(house.id.clone(), !slower);
    let label = text::slower(&house.who);
    let switch = settings::switch(&offer, &label, slower, command, controls)?;
    switch.set_attribute("aria-description", &words)
}

/// What the player knows about a house: a sign and a few words.
fn state(house: &HouseCard, content: &Content) -> Option<(pictures::Icon, String)> {
    let progress = content.progress();
    if house.locked {
        Some((pictures::LOCK, heading::LOCKED.to_owned()))
    } else if street::is_down(house, progress) {
        Some((pictures::FLAG, heading::FLATTENED.to_owned()))
    } else {
        let record = progress.house(&house.id).filter(|_| !content.is_free());
        record.map(|past| {
            let best = text::best_result(past.best_collapse_percent);
            (pictures::HOME, best)
        })
    }
}

/// In front of one neighbour's house. All neighbours are on the pickets of a fence at the bottom.
fn houses(parent: &Element, content: &Content, controls: &mut Controls) -> Drawn {
    let title = if content.is_free() {
        heading::ANY_HOUSE
    } else {
        heading::HOUSES
    };
    let page = panel(parent, "page houses", title)?;
    let (houses, progress) = (&content.player().houses, content.progress());
    let down = |house: &HouseCard| street::is_down(house, progress);
    let count = houses.iter().filter(|house| down(house)).count();
    let count = text::flattened(count, houses.len());
    let count = if content.is_free() { "" } else { &count };
    let open = street::open(houses, progress, content.picked);
    if let Some(house) = houses.get(open) {
        let kind = if down(house) { Kind::Ruin } else { Kind::House };
        album::view(&page, kind, &house.id)?;
    }
    top_row(&page, title, count, content, controls)?;

    let body = add(&page, "div", "scroller stand")?;
    let about = add(&body, "div", "about")?;
    let outer = add(&body, "div", "fence")?;
    let pickets = add(&outer, "div", "pickets")?;
    let first = controls.list.len();
    let mut middle = None;
    for (number, house) in houses.iter().enumerate() {
        let (is_open, state) = (number == open, state(house, content));
        let picket = add(&pickets, "button", "picket")?;
        picket.set_attribute("type", "button")?;
        picket.set_attribute("data-house", &house.id)?;
        picket.toggle_attribute_with_force("data-locked", house.locked)?;
        picket.toggle_attribute_with_force("data-down", down(house))?;
        // The neighbour comes first, as on every other screen.
        let label = [
            Some(&house.who),
            Some(&house.name),
            state.as_ref().map(|(_, words)| words),
        ];
        let label: Vec<&str> = label.into_iter().flatten().map(String::as_str).collect();
        picket.set_attribute("aria-label", &label.join(", "))?;
        let front = add(&picket, "span", "front")?;
        photo(&front, "person", Kind::Person, &house.id)?;
        if let Some((icon, _)) = &state {
            pictures::icon(&picket, "icon", icon)?;
        }
        add_text(&picket, "b", "", &house.who)?;
        mark_chosen(&picket, is_open)?;
        let control = if house.locked {
            Control::Blocked
        } else {
            Control::Press(Command::OpenHouse(number))
        };
        controls.attach(&picket, control)?;
        if is_open {
            let picket = picket.dyn_ref::<HtmlElement>();
            middle = picket.map(|picket| picket.offset_left() + picket.offset_width() / 2);
        }
    }
    controls.first = first + open;
    controls.choice(first, open);
    if let Some(choice) = controls.choices.last_mut() {
        choice.then = Some(controls.list.len());
    }
    // In a narrow window the fence is wider than the screen.
    if let Some(middle) = middle {
        outer.set_scroll_left(middle - outer.client_width() / 2);
    }

    let Some(house) = houses.get(open) else {
        return Ok(());
    };
    add_text(&about, "h2", "", &house.who)?;
    let board = add(&about, "div", "paper")?;
    let facts = add(&board, "p", "facts")?;
    add_text(&facts, "b", "", &house.name)?;
    if !(content.is_free() || down(house)) {
        prize(&facts, house)?;
    }
    if let Some((icon, words)) = state(house, content) {
        let state = add(&facts, "span", "state")?;
        pictures::icon(&state, "icon", icon)?;
        add_text(&state, "span", "", &words)?;
    }
    add_text(&board, "p", "quarrel", &house.quarrel)?;
    controls.button(&about, "button main on", READY, Command::Meet(open))?;
    Ok(())
}

fn pause(parent: &Element, controls: &mut Controls) -> Drawn {
    let page = panel(parent, "note pause", heading::PAUSED)?;
    add_text(&page, "h1", "", heading::PAUSED)?;
    add_text(&page, "p", "", heading::PAUSED_NOTE)?;
    let ways = add(&page, "div", "column")?;
    for (class, label, command) in [
        ("button main", button::RESUME, Command::Back),
        ("button", button::SETTINGS, Command::OpenSettings),
        ("button", button::RESTART, Command::Ask(Question::Restart)),
        ("button", button::LEAVE, Command::Ask(Question::Leave)),
    ] {
        controls.button(&ways, class, label, command)?;
    }
    Ok(())
}

fn confirm(
    parent: &Element,
    question: Question,
    content: &Content,
    controls: &mut Controls,
) -> Drawn {
    let key = match question {
        Question::SwapKeys { owner, .. } => {
            text::binding(content.settings.controls.binding(owner), &content.layout)
        }
        _ => String::new(),
    };
    let dialog = text::question(question, &key);
    let page = panel(parent, "note dialog", &dialog.title)?;
    page.set_attribute("role", "alertdialog")?;
    add_text(&page, "h1", "", &dialog.title)?;
    add_text(&page, "p", "", &dialog.body)?;
    let row = add(&page, "div", "row")?;
    // The harmless answer comes first, so a hasty Enter costs nothing.
    controls.button(&row, "button", dialog.no, Command::Back)?;
    controls.button(&row, "button main", dialog.yes, Command::Yes)?;
    Ok(())
}

/// The text is there to read, so that nobody sends what they have not seen.
fn report(parent: &Element, content: &Content, controls: &mut Controls) -> Drawn {
    let page = panel(parent, "note dialog", heading::REPORT)?;
    page.set_attribute("role", "dialog")?;
    add_text(&page, "h1", "", heading::REPORT)?;
    let Player {
        houses, progress, ..
    } = &content.street;
    let text = text::report::report(
        &content.diary,
        &content.errors,
        houses,
        progress,
        &content.shop,
    );
    let field = add_text(&page, "textarea", "report", &text)?;
    field.set_attribute("readonly", "")?;
    field.set_attribute("rows", "12")?;
    field.set_attribute("aria-label", heading::REPORT)?;
    let hint = if content.copied {
        text::report::COPIED
    } else {
        text::report::COPY_IT
    };
    add_text(&page, "p", "", hint)?.set_attribute("role", "status")?;
    let row = add(&page, "div", "row")?;
    controls.button(&row, "button main", button::UNDERSTOOD, Command::Back)?;
    Ok(())
}

fn notice(parent: &Element, notice: Notice, controls: &mut Controls) -> Drawn {
    let (title, body) = text::notice(notice);
    let page = panel(parent, "note dialog", title)?;
    page.set_attribute("role", "alertdialog")?;
    add_text(&page, "h1", "", title)?;
    add_text(&page, "p", "", body)?;
    let row = add(&page, "div", "row")?;
    controls.button(&row, "button main", button::UNDERSTOOD, Command::Back)?;
    Ok(())
}

fn result(parent: &Element, content: &Content, controls: &mut Controls) -> Drawn {
    let Some(report) = &content.report else {
        return Ok(());
    };
    let won = report.ending == Ending::Won;
    let (headline, story) = text::result(report, content.mode);
    let class = if won {
        "note result won"
    } else {
        "note result lost"
    };
    let page = panel(parent, class, &headline)?;
    // The winner beside what is left of the other house.
    let scene = add(&page, "div", "scene")?;
    let (winner, ruin) = if won {
        (album::YOU, report.id.as_str())
    } else {
        (report.id.as_str(), street::YOURS)
    };
    photo(&scene, "ruin", Kind::Ruin, ruin)?;
    photo(&scene, "person", Kind::Person, winner)?;
    if won {
        let stars = add(&scene, "div", "stars")?;
        for _ in 0..if report.last { 3 } else { 1 } {
            pictures::icon(&stars, "icon star", pictures::STAR)?;
        }
    }
    let head = add(&page, "header", "head")?;
    add_text(&head, "h1", "", &headline)?;
    add_text(&head, "p", "", &story)?;

    let pair = add(&page, "div", "pair")?;
    for (side, name, left) in [
        ("yours", heading::YOUR_HOUSE, report.yours_left),
        ("theirs", report.who.as_str(), report.theirs_left),
    ] {
        let says = add(&pair, "p", &format!("home {side}"))?;
        pictures::icon(&says, "icon", pictures::HOME)?;
        add_text(&says, "b", "", name)?;
        let bar = add(&says, "span", "bar")?;
        add(&bar, "i", "")?.set_attribute("style", &format!("width: {left}%"))?;
        add_text(&says, "b", "share", &text::fight::left(left))?;
    }
    if !content.is_free() {
        let bill = add(&page, "dl", "bill")?;
        for (class, label, coins) in [
            ("", heading::KEPT, report.kept),
            ("plus", heading::PRIZE, report.prize),
            ("sum", heading::IN_THE_JAR, content.progress().money),
        ] {
            let line = add(&bill, "div", class)?;
            add_text(&line, "dt", "", label)?;
            let sum = add(&line, "dd", "")?;
            pictures::icon(&sum, "icon", pictures::COIN)?;
            add_text(&sum, "span", "", &coins.to_string())?;
        }
    }
    if report.place {
        let news = add(&page, "div", "news")?;
        add_text(&news, "b", "", heading::NEW_PLACE)?;
        add_text(
            &news,
            "span",
            "",
            &text::new_place(content.shop().places(content.progress())),
        )?;
    }
    if !report.news.is_empty() {
        let news = add(&page, "div", "news")?;
        add_text(&news, "b", "", heading::NEWS)?;
        for [id, name] in &report.news {
            let one = add(&news, "span", "")?;
            goods::picture(&one, id, content.photos)?;
            add_text(&one, "span", "", name)?;
        }
    }
    let mut houses = content.player().houses.iter();
    if let Some(house) = houses.find(|house| !won && house.id == report.id) {
        offer(&page, house, controls)?;
    }

    // Another choice of tools may help, but only somebody with many of them has a choice.
    let choice = content.shop().tools(content.progress()).count()
        > content.shop().places(content.progress());
    let again = if choice {
        Command::MeetAgain
    } else {
        Command::PlayAgain
    };
    let elsewhere = (button::OTHER_HOUSE, Command::Back);
    let shop = (button::SHOP, Command::OpenShop);
    // The way on comes last, at the right: after a win to the shop, or to another house where there
    // is no shop.
    let buttons = match (won, content.is_free()) {
        (true, true) => vec![(button::FLATTEN_AGAIN, again), elsewhere],
        (true, false) => vec![(button::FLATTEN_AGAIN, again), elsewhere, shop],
        (false, true) => vec![elsewhere, (button::TRY_AGAIN, again)],
        (false, false) => vec![elsewhere, shop, (button::TRY_AGAIN, again)],
    };
    controls.first = controls.list.len() + buttons.len() - 1;
    let row = add(&page, "div", "row")?;
    for (label, command) in buttons {
        let class = if controls.list.len() == controls.first {
            "button main"
        } else {
            "button"
        };
        controls.button(&row, class, label, command)?;
    }
    Ok(())
}

/// A screen's outermost element, announced by its heading.
pub(super) fn panel(parent: &Element, class: &str, label: &str) -> Result<Element, JsValue> {
    let panel = add(parent, "section", class)?;
    panel.set_attribute("role", "dialog")?;
    panel.set_attribute("aria-label", label)?;
    Ok(panel)
}

/// The part of a screen that scrolls when large text doesn't fit.
pub(super) fn scroller(parent: &Element, class: &str) -> Result<Element, JsValue> {
    let outer = add(parent, "div", "scroller")?;
    add(&outer, "div", class)
}

/// The top of every large menu: the way back at the left, then the name of the screen, and the
/// coins with the way to the shop at the right.
pub(super) fn top_row(
    page: &Element,
    title: &str,
    note: &str,
    content: &Content,
    controls: &mut Controls,
) -> Drawn {
    let top = add(page, "header", "top-row")?;
    let back = controls.button(&top, "button back", "", Command::Back)?;
    pictures::icon(&back, "icon", pictures::ARROW_LEFT)?;
    add_text(&back, "span", "", button::BACK)?;
    let names = add(&top, "div", "names")?;
    add_text(&names, "h1", "", title)?;
    if !note.is_empty() {
        add_text(&names, "p", "", note)?;
    }
    match controls.screen {
        Screen::Settings => return Ok(()),
        _ if content.is_free() => {
            add_text(&top, "p", "all-yours", text::ALL_YOURS)?;
            return Ok(());
        }
        _ => {}
    }
    if controls.screen == Screen::Shop {
        goods::legend(&top)?;
    }
    let jar = add(&top, "p", "coins")?;
    pictures::icon(&jar, "icon", pictures::COIN)?;
    add_text(&jar, "span", "", &content.progress().money.to_string())?;
    let label = format!("{}: {}", heading::COINS, content.progress().money);
    jar.set_attribute("aria-label", &label)?;
    if controls.screen != Screen::Shop {
        controls.button(&top, "button", button::SHOP, Command::OpenShop)?;
    }
    Ok(())
}
