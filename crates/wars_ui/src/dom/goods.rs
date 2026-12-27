//! A tool on a menu: small, as a tile, or close up, with everything there is to know about it. The
//! shop and the screen before a fight show them the same way.

use super::album::{Kind, photo};
use super::build::{add, add_text};
use super::pictures::{self, Icon};
use crate::arsenal::PLANKS;
use crate::text::arsenal as text;
use wars_levels::{GoodsKind, Role};
use wasm_bindgen::JsValue;
use web_sys::Element;

/// The picture of anything that the player can have.
pub(super) fn icon(id: &str) -> Icon {
    match id {
        PLANKS => pictures::PLANKS,
        _ => pictures::tool(id),
    }
}

/// The same, drawn by the game. Without its pictures the old sign has to do.
pub(super) fn picture(parent: &Element, id: &str, photos: bool) -> Result<(), JsValue> {
    if photos {
        return photo(parent, "icon", Kind::Tool, id);
    }
    pictures::icon(parent, "icon", icon(id)).map(|_| ())
}

/// The sign that says what a tool is for.
pub(super) fn sign(parent: &Element, role: Role) -> Result<Element, JsValue> {
    pictures::icon(parent, "icon role", pictures::role(role))
}

/// A button with a picture, a sign and a name. The caller says what it does.
pub(super) fn tile(
    parent: &Element,
    id: &str,
    name: &str,
    role: Option<Role>,
    photos: bool,
) -> Result<Element, JsValue> {
    let tile = add(parent, "button", "tile")?;
    tile.set_attribute("type", "button")?;
    tile.set_attribute("data-id", id)?;
    picture(&tile, id, photos)?;
    if let Some(role) = role {
        sign(&tile, role)?;
        tile.set_attribute("data-role", role_name(role))?;
    }
    add_text(&tile, "span", "name", name)?;
    Ok(tile)
}

/// What the stylesheet calls a role.
fn role_name(role: Role) -> &'static str {
    match role {
        Role::Attack => "attack",
        Role::Defence => "defence",
        Role::Support => "support",
    }
}

/// The signs with their words, once for the whole screen.
pub(super) fn legend(parent: &Element) -> Result<(), JsValue> {
    let legend = add(parent, "p", "legend")?;
    for role in [Role::Attack, Role::Defence, Role::Support] {
        let one = add(&legend, "span", "")?;
        sign(&one, role)?;
        add_text(&one, "span", "", text::role(role))?;
    }
    Ok(())
}

/// A card with one tool on it.
pub(super) struct CloseUp {
    pub card: Element,
    /// The caller adds what else there is to say here. It scrolls, so that the button stays in sight.
    pub words: Element,
}

pub(super) fn close_up(
    parent: &Element,
    id: &str,
    name: &str,
    kind: Option<(Role, GoodsKind)>,
    photos: bool,
) -> Result<CloseUp, JsValue> {
    let card = add(parent, "article", "close-up")?;
    let ground = add(&card, "div", "ground")?;
    picture(&ground, id, photos)?;
    if let Some((role, _)) = kind {
        card.set_attribute("data-role", role_name(role))?;
    }
    let board = add(&card, "div", "paper board")?;
    add_text(&board, "h2", "", name)?;
    let words = add(&board, "div", "words")?;
    if let Some((role, kind)) = kind {
        let line = add(&words, "p", "what-for")?;
        sign(&line, role)?;
        add_text(&line, "span", "", &text::line(role, kind))?;
    }
    Ok(CloseUp { card, words })
}

/// The button at the bottom of a [`CloseUp`]. The focus stays on it when the screen is drawn again.
pub(super) fn go(card: &Element, class: &str) -> Result<Element, JsValue> {
    let button = add(card, "button", &format!("button go {class}"))?;
    button.set_attribute("type", "button")?;
    button.set_attribute("data-id", "go")?;
    Ok(button)
}
