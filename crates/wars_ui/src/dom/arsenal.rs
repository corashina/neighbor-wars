//! What the player takes along before a fight, and the window that explains the tools during one. In
//! both, the tools stand in one row at the bottom, in the order of their keys.

use super::album::{self, Kind, photo};
use super::build::{Control, Controls, add, add_text, mark_chosen};
use super::fight::Place;
use super::goods::{self, CloseUp};
use super::menus::{Content, Drawn, offer, panel, prize, scroller, top_row};
use super::pictures;
use crate::arsenal::{Arsenal, Cell, CellState};
use crate::controls::GameAction;
use crate::screens::{Command, HouseCard};
use crate::text::{self, arsenal as words, button, family as family_words};
use wasm_bindgen::JsValue;
use web_sys::Element;

/// So many tools at home still have room for their names.
const FEW: usize = 8;

/// Before a fight: you stand on your lawn with your tools, and the neighbour waits behind the fence.
pub(super) fn meet(
    parent: &Element,
    number: usize,
    content: &Content,
    controls: &mut Controls,
) -> Drawn {
    let Some(house) = content.player().houses.get(number) else {
        return Ok(());
    };
    let page = panel(parent, "page ready", words::READY)?;
    album::view(&page, Kind::House, &house.id)?;
    album::view(&page, Kind::Scene, album::LAWN)?;
    photo(&page, "you", Kind::Person, album::YOU_READY)?;
    top_row(&page, words::READY, "", content, controls)?;

    let (progress, shop) = (content.progress(), content.shop());
    let arsenal = Arsenal::before_a_fight(shop, progress, house.lent.as_deref());
    let looks_at = content.looks_at.as_deref();
    let mut all = arsenal.before();
    let is_lent = |cell: &&Cell| cell.state == CellState::Lent;
    let chosen = all
        .position(|cell| looks_at == Some(cell.id.as_str()))
        // The player has not asked for it, so the screen tells about it first.
        .or_else(|| arsenal.before().position(|cell| is_lent(&cell)))
        .or_else(|| arsenal.before().position(|cell| cell.key.is_some()))
        .unwrap_or(0);
    let is_chosen = |cell: &Cell| arsenal.before().nth(chosen) == Some(cell);

    let body = add(&page, "div", "scroller stage")?;
    neighbour(&body, house, content, controls)?;
    let first = controls.list.len();
    let at_home = arsenal.others.len() + arsenal.home.len();
    if at_home > 0 {
        let title = if content.is_free() {
            words::ALSO
        } else {
            words::AT_HOME
        };
        let many = at_home > FEW;
        if many {
            page.class_list().add_1("many")?;
        }
        let home = add(&body, "div", "at-home")?;
        add_text(&home, "h2", "", title)?;
        let tiles = add(&home, "div", "tiles")?;
        for cell in arsenal.others.iter().chain(&arsenal.home) {
            let tile = tile(&tiles, cell, is_chosen(cell), content, controls)?;
            if many {
                tile.set_attribute("title", &cell.name)?;
            }
        }
    }

    let along = add(&body, "div", "along")?;
    let head = add(&along, "div", "head")?;
    add_text(&head, "h2", "", words::ALONG)?;
    let taken = shop.packed(progress).count();
    let places = shop.places(progress);
    let lent = arsenal.row.iter().filter(is_lent).count();
    let taken = words::places(taken, places, content.is_free());
    add_text(&head, "p", "taken", &taken)?.set_attribute("role", "status")?;
    if lent > 0 {
        add_text(&head, "p", "", words::PLUS_LENT)?;
    } else if let Some(wins) = shop.next_place(progress) {
        add_text(&head, "p", "", &words::next_place(wins))?;
    }
    let row = add(&along, "div", "packed")?;
    for cell in &arsenal.row {
        tile(&row, cell, is_chosen(cell), content, controls)?;
    }
    let slots = if content.is_free() {
        GameAction::TOOLS.len()
    } else {
        places + lent
    };
    for _ in arsenal.row.len()..slots {
        add(&row, "i", "slot")?;
    }
    for cell in &arsenal.family {
        let tile = tile(&row, cell, is_chosen(cell), content, controls)?;
        tile.class_list().add_1("relative")?;
    }
    if arsenal.before().next().is_some() {
        controls.choice(first, chosen);
    }

    match arsenal.before().nth(chosen) {
        Some(cell) => chosen_tool(&body, cell, content, controls)?,
        None => no_tools(&body, content)?,
    }
    let ways = add(&page, "footer", "ways")?;
    let start = Command::Start(house.id.clone());
    let choice = shop.first_choice(progress);
    if choice {
        page.class_list().add_1("choice")?;
    } else {
        controls.first = controls.list.len();
    }
    let class = if choice { "button" } else { "button main" };
    let start = controls.button(&ways, class, "", start)?;
    add_text(&start, "b", "", button::FIGHT)?;
    if !content.is_free() {
        prize(&start, house)?;
    }
    if choice {
        controls.first = controls.list.len();
        let choose = controls.button(&ways, "button main", "", Command::OpenShop)?;
        add_text(&choose, "b", "", words::CHOOSE)?;
    }
    Ok(())
}

/// A row of small pictures in free play. One of them is chosen, or the first button, which leaves
/// it open.
struct Pictures<'a> {
    title: &'a str,
    /// What the first button says.
    open: &'a str,
    /// The attribute with the id, by which the style sheet draws a picture.
    attribute: &'a str,
    /// The id and the name of each.
    all: &'a [(&'a str, &'a str)],
    chosen: Option<&'a str>,
    /// Says in words what the fight will have.
    status: &'a str,
    choose: fn(Option<String>) -> Command,
}

impl Pictures<'_> {
    fn draw(&self, parent: &Element, controls: &mut Controls) -> Drawn {
        let row = add(parent, "div", "pictures")?;
        add_text(&row, "h2", "", self.title)?;
        let first = controls.list.len();
        let open = controls.button(&row, "open", self.open, (self.choose)(None))?;
        mark_chosen(&open, self.chosen.is_none())?;
        for &(id, name) in self.all {
            let one = controls.button(&row, "one", "", (self.choose)(Some(id.to_owned())))?;
            one.set_attribute(self.attribute, id)?;
            one.set_attribute("aria-label", name)?;
            one.set_attribute("title", name)?;
            mark_chosen(&one, self.chosen == Some(id))?;
        }
        let number = self.all.iter().position(|(id, _)| self.chosen == Some(id));
        controls.choice(first, number.map_or(0, |number| number + 1));
        add_text(&row, "p", "", self.status)?.set_attribute("role", "status")
    }
}

/// The choice of the sky over the fight and of the place around it, in free play.
fn surroundings(
    parent: &Element,
    house: &str,
    content: &Content,
    controls: &mut Controls,
) -> Drawn {
    let player = content.player();
    let (sky, place) = (player.sky.as_deref(), player.place.as_deref());
    let skies = Pictures {
        title: words::SKY,
        open: words::USUAL_SKY,
        attribute: "data-sky",
        all: &words::SKIES,
        chosen: sky,
        status: words::sky(sky.unwrap_or(house)),
        choose: Command::ChooseSky,
    };
    skies.draw(parent, controls)?;
    let places = Pictures {
        title: words::PLACE,
        open: words::ANY_PLACE,
        attribute: "data-place",
        all: words::PLACES,
        chosen: place,
        status: words::place(place),
        choose: Command::ChoosePlace,
    };
    places.draw(parent, controls)
}

/// Who waits behind the fence. In free play you also choose the sky and the place there.
fn neighbour(
    parent: &Element,
    house: &HouseCard,
    content: &Content,
    controls: &mut Controls,
) -> Drawn {
    let says = add(parent, "div", "paper who")?;
    add_text(&says, "h2", "", &house.who)?;
    add_text(&says, "p", "quote", &text::says(&house.says))?;
    if let Some((id, name)) = &house.favourite {
        let line = add(&says, "p", "loves")?;
        goods::picture(&line, id, content.photos)?;
        add_text(&line, "span", "", &text::favourite(name))?;
    }
    offer(&says, house, controls)?;
    if content.is_free() {
        surroundings(&says, &house.id, content, controls)?;
    }
    Ok(())
}

/// A tool before a fight. The first click shows it close up, and a second one takes it along or
/// leaves it at home.
fn tile(
    parent: &Element,
    cell: &Cell,
    chosen: bool,
    content: &Content,
    controls: &mut Controls,
) -> Result<Element, JsValue> {
    let tile = goods::tile(parent, &cell.id, &cell.name, cell.role, content.photos)?;
    tile.set_attribute("aria-label", &words::cell(cell))?;
    mark_chosen(&tile, chosen)?;
    let state = match cell.state {
        CellState::Comes => "comes",
        CellState::Stays => "stays",
        CellState::NoPlace | CellState::NoGarden(_) => "no-room",
        _ => "always",
    };
    tile.set_attribute("data-state", state)?;
    if state != "always" {
        let comes = if state == "comes" { "true" } else { "false" };
        tile.set_attribute("aria-pressed", comes)?;
    }
    if let Some(key) = cell.key {
        add_text(&tile, "kbd", "", &content.key(key))?;
    }
    let control = match cell.command() {
        _ if !chosen => Control::Press(Command::LookAt(cell.id.clone())),
        Some(command) => Control::Press(command),
        None => Control::Blocked,
    };
    controls.attach(&tile, control)?;
    Ok(tile)
}

fn chosen_tool(parent: &Element, cell: &Cell, content: &Content, controls: &mut Controls) -> Drawn {
    let kind = cell.role.zip(cell.kind);
    let CloseUp { card, words } =
        goods::close_up(parent, &cell.id, &cell.name, kind, content.photos)?;
    add_text(&words, "p", "", &cell.about)?;
    add_text(&words, "p", "how", &content.with_keys(&cell.how))?;
    let label = match &cell.state {
        CellState::Comes => words::LEAVE.to_owned(),
        CellState::Stays => words::TAKE.to_owned(),
        state => words::state(state),
    };
    let button = goods::go(&card, "")?;
    add_text(&button, "span", "", &label)?;
    button.set_attribute("aria-label", &format!("{}: {label}", cell.name))?;
    let control = cell.command().map_or(Control::Blocked, Control::Press);
    controls.attach(&button, control)
}

/// Instead of a tool, for a player who has none.
fn no_tools(parent: &Element, content: &Content) -> Drawn {
    let CloseUp { words, .. } =
        goods::close_up(parent, "rocks", words::NO_TOOLS, None, content.photos)?;
    let progress = content.progress();
    let advice = if content.shop().first_choice(progress) {
        words::first_choice(progress.money)
    } else {
        words::EARN_FIRST.to_owned()
    };
    add_text(&words, "p", "", &advice)?;
    Ok(())
}

/// A tool in the window over a fight. It looks like the display of the fight, not like the menus.
fn thing(parent: &Element, cell: &Cell) -> Result<Element, JsValue> {
    let thing = add(parent, "button", "thing")?;
    thing.set_attribute("type", "button")?;
    pictures::icon(&thing, "icon", goods::icon(&cell.id))?;
    cell.role
        .map(|role| goods::sign(&thing, role))
        .transpose()?;
    add_text(&thing, "span", "name", &cell.name)?;
    Ok(thing)
}

/// The card of the window over a fight, and what it says about each thing.
pub(super) struct About {
    picture: Element,
    name: Element,
    line: Element,
    about: Element,
    how: Element,
    state: Element,
    /// The number of a control, and its cell. What it does with its keys is already in words.
    cells: Vec<(usize, Cell)>,
}

impl About {
    fn new(parent: &Element) -> Result<Self, JsValue> {
        let card = add(parent, "article", "about-tool")?;
        card.set_attribute("role", "status")?;
        let picture = add(&card, "div", "ground")?;
        let says = add(&card, "div", "says")?;
        let name = add(&says, "h2", "")?;
        let words = add(&says, "div", "words")?;
        let foot = add(&says, "div", "foot")?;
        Ok(Self {
            picture,
            name,
            line: add(&words, "p", "what-for")?,
            about: add(&words, "p", "")?,
            how: add(&words, "p", "how")?,
            state: add(&foot, "p", "state")?,
            cells: Vec::new(),
        })
    }

    /// Explains the thing of this control. Any other control leaves the card as it is.
    pub fn explain(&self, control: usize) -> Drawn {
        let Some((_, cell)) = self.cells.iter().find(|(number, _)| *number == control) else {
            return Ok(());
        };
        self.picture.set_text_content(None);
        pictures::icon(&self.picture, "icon", goods::icon(&cell.id))?;
        self.name.set_text_content(Some(&cell.name));
        self.line.set_text_content(None);
        if let Some((role, kind)) = cell.role.zip(cell.kind) {
            goods::sign(&self.line, role)?;
            add_text(&self.line, "span", "", &words::line(role, kind))?;
        }
        self.about.set_text_content(Some(&cell.about));
        self.how.set_text_content(Some(&cell.how));
        self.state
            .set_text_content(Some(&words::state(&cell.state)));
        self.state
            .toggle_attribute_with_force("data-trouble", words::is_trouble(&cell.state))?;
        Ok(())
    }
}

/// During a fight: every tool where it stands on the display anyway, and a card above them that
/// explains the one under the mouse or the focus.
pub(super) fn during_a_fight(
    parent: &Element,
    content: &Content,
    controls: &mut Controls,
) -> Drawn {
    let page = panel(parent, "tools-window", words::TITLE)?;
    let lower = add(&page, "div", "lower")?;
    let family = add(&lower, "div", "family")?;
    let middle = add(&lower, "div", "middle")?;
    let corner = add(&lower, "div", "corner")?;
    let sheet = add(&middle, "div", "panel sheet-of-tools")?;
    let row = add(&middle, "div", "panel row-of-tools")?;

    let (tools, planks) = (&content.arsenal, content.planks);
    let arsenal = Arsenal::in_a_fight(content.shop(), tools, planks, content.family);
    let mut cells = Vec::new();
    let mut know = |cell: &Cell, number: usize| {
        let how = content.with_keys(&cell.how);
        cells.push((
            number,
            Cell {
                how,
                ..cell.clone()
            },
        ));
    };
    let control = |cell: &Cell| cell.command().map_or(Control::Blocked, Control::Press);

    if !arsenal.others.is_empty() {
        let others = scroller(&sheet, "things")?;
        for cell in &arsenal.others {
            let tile = thing(&others, cell)?;
            tile.set_attribute("aria-label", &words::cell(cell))?;
            tile.toggle_attribute_with_force("data-in-use", cell.in_use())?;
            tile.toggle_attribute_with_force("data-trouble", words::is_trouble(&cell.state))?;
            know(cell, controls.list.len());
            controls.attach(&tile, control(cell))?;
        }
    }
    for cell in &arsenal.row {
        let CellState::Fight(values) = cell.state else {
            continue;
        };
        if values.in_use {
            controls.first = controls.list.len();
        }
        let key = values.key.map(|key| content.key(key));
        let place = Place::new(&row, "button")?;
        place.show(Some(values), None, key.as_deref(), cell.role)?;
        know(cell, controls.list.len());
        controls.attach(&place.root, control(cell))?;
    }
    let members = add(&family, "div", "members")?;
    for cell in &arsenal.family {
        let member = add(&members, "button", "member")?;
        member.set_attribute("type", "button")?;
        member.set_attribute("aria-label", &words::cell(cell))?;
        pictures::icon(&member, "icon", goods::icon(&cell.id))?;
        if let CellState::Helps(task) = cell.state {
            add(&member, "i", "waits")?;
            member.set_attribute("data-state", family_words::state(task))?;
        }
        if let Some(key) = cell.key {
            add_text(&member, "kbd", "", &content.key(key))?;
        }
        know(cell, controls.list.len());
        controls.attach(&member, control(cell))?;
    }
    if let (Some(cell), Some(count)) = (&arsenal.planks, planks) {
        let stock = add(&corner, "button", "panel stock")?;
        stock.set_attribute("type", "button")?;
        stock.set_attribute("aria-label", &words::cell(cell))?;
        let kind = add(&stock, "span", "supply")?;
        pictures::icon(&kind, "icon", pictures::PLANKS)?;
        add_text(&kind, "b", "", &count.to_string())?;
        know(cell, controls.list.len());
        controls.attach(&stock, control(cell))?;
    }

    let about = About::new(&sheet)?;

    let foot = about.state.parent_element();
    controls.about = Some(About { cells, ..about });
    if let Some(foot) = foot {
        controls.button(&foot, "sign small", words::CLOSE, Command::Back)?;
    }
    Ok(())
}
