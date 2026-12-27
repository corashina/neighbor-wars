//! The pictures of the menus, which the game has drawn itself: see `cargo xtask pictures`.
//!
//! Each one is a file, so a screen that opens would be empty for a moment. That is why all of them
//! load behind the first screen, one after the other.

use super::build::add;
use crate::screens::HouseCard;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Event, HtmlImageElement};

/// The player with a rock, and as they stand before a fight.
pub(super) const YOU: &str = "you";
pub(super) const YOU_READY: &str = "you-ready";

/// The kinds of pictures. Each has a folder of its own.
#[derive(Debug, Clone, Copy)]
pub(super) enum Kind {
    /// A house under its sky.
    House,
    /// The same house in ruins.
    Ruin,
    /// Whoever lives in a house has its id.
    Person,
    /// Anything from the shop.
    Tool,
}

/// Hears that a picture is there, or that it can't be shown.
type Step = Closure<dyn FnMut(Event)>;

fn file(kind: Kind, id: &str) -> String {
    let folder = match kind {
        Kind::House => "houses",
        Kind::Ruin => "ruins",
        Kind::Person => "people",
        Kind::Tool => "tools",
    };
    format!("pictures/{folder}/{id}.avif")
}

/// Adds a picture. It says nothing that is not also in words.
pub(super) fn photo(parent: &Element, class: &str, kind: Kind, id: &str) -> Result<(), JsValue> {
    let image = add(parent, "img", class)?;
    image.set_attribute("alt", "")?;
    image.set_attribute("draggable", "false")?;
    // A screen that is drawn again must not show without its pictures for a moment.
    image.set_attribute("decoding", "sync")?;
    image.set_attribute("src", &file(kind, id))
}

/// Everything that the menus show, in the order in which the player may see it.
pub(super) fn all(houses: &[HouseCard], next: usize, tools: &[String]) -> Vec<String> {
    let mut all = vec![file(Kind::House, "yours"), file(Kind::Person, YOU)];
    let mut both = |house: &HouseCard| {
        all.extend([Kind::House, Kind::Person].map(|kind| file(kind, &house.id)));
    };
    houses.get(next).into_iter().for_each(&mut both);
    let others = houses
        .iter()
        .enumerate()
        .filter(|(place, _)| *place != next);
    others.for_each(|(_, house)| both(house));
    all.push(file(Kind::Person, YOU_READY));
    all.extend(tools.iter().map(|id| file(Kind::Tool, id)));
    all.push(file(Kind::Tool, "rocks"));
    all.extend(houses.iter().map(|house| file(Kind::Ruin, &house.id)));
    all
}

/// Loads the pictures one after the other and keeps them. `failed` hears about it if the browser
/// can't show the first one.
pub(super) fn load(files: Vec<String>, failed: impl Fn() + 'static) -> Result<(), JsValue> {
    let kept: Rc<RefCell<Vec<HtmlImageElement>>> = Rc::default();
    let mut files = files.into_iter();
    let first = next(&mut files)?;
    let Some(first) = first else {
        return Ok(());
    };
    let on: Rc<RefCell<Option<Step>>> = Rc::default();
    let again = on.clone();
    let mut any = false;
    let step = Step::new(move |event: Event| {
        if event.type_() == "load" {
            any = true;
        } else if !any {
            failed();
            return;
        }
        if let (Ok(Some(image)), Some(step)) = (next(&mut files), again.borrow().as_ref()) {
            listen(&image, step);
            kept.borrow_mut().push(image);
        }
    });
    listen(&first, &step);
    // It lives as long as the page, like the pictures.
    *on.borrow_mut() = Some(step);
    std::mem::forget((on, first));
    Ok(())
}

fn next(files: &mut impl Iterator<Item = String>) -> Result<Option<HtmlImageElement>, JsValue> {
    let Some(file) = files.next() else {
        return Ok(None);
    };
    let image = HtmlImageElement::new()?;
    // The game itself comes first.
    image.set_attribute("fetchpriority", "low")?;
    image.set_src(&file);
    Ok(Some(image))
}

fn listen(image: &HtmlImageElement, step: &Step) {
    let step = step.as_ref().unchecked_ref();
    image.set_onload(Some(step));
    image.set_onerror(Some(step));
}
