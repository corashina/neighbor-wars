//! Signs and small pictures, drawn from code so nothing has to be downloaded.
//!
//! Shapes carry classes instead of colours; the stylesheet fills them in.

use super::build::{add_shape, add_svg};
pub(super) use super::tools::picture as tool;
use wars_core::RoomKind;
use wars_levels::Role;
use wasm_bindgen::JsValue;
use web_sys::Element;

/// Shapes in a 48 by 48 square: a class and a path each.
///
/// Classes: `p` paper, `a` accent, `y` yellow, `k` ink, `n` only a line, `w2` skin.
pub(super) type Icon = &'static [(&'static str, &'static str)];

pub(super) const COIN: Icon = &[
    (
        "y",
        "M24 4c12 0 19 8 20 19 0 12-8 21-20 21S4 36 4 24 12 4 24 4z",
    ),
    ("k", "M12 25 24 13l12 12h-3v10h-6v-6h-6v6h-6V25z"),
];
/// A house. Its roof, `roof`, has the colour of its side.
pub(super) const HOME: Icon = &[
    ("roof", "M2 25 24 5l22 20z"),
    ("p", "M8 24h32v20H8z"),
    ("s", "M20 31h9v13h-9z"),
];
pub(super) const LOCK: Icon = &[
    ("n", "M15 23v-8c0-12 19-12 19 0v8"),
    ("y", "M8 22l32-1 1 22-33 2z"),
    ("k", "M22 29h5v9h-5z"),
];
pub(super) const POTATO: Icon = &[
    (
        "light",
        "M8 27C6 14 18 6 30 8c12 2 14 14 9 24-5 9-26 14-31-5z",
    ),
    ("n", "M18 18l2 1M29 16l2 2M23 30h2"),
];
pub(super) const ROCK: Icon = &[
    ("stone", "M5 31 11 14 26 7l14 8 5 16-10 11-20 1z"),
    ("n", "M12 28l6-9 8-3"),
];
pub(super) const CATAPULT: Icon = &[
    ("light", "M3 34l40-3 1 7-41 2z"),
    ("p", "M12 47c-4 0-7-2-7-6s3-6 7-6 6 3 6 6-2 6-6 6z"),
    ("p", "M36 46c-4 0-6-2-6-6s2-6 6-6 7 2 7 6-3 6-7 6z"),
    ("light", "M20 33 31 9l5 2-10 23z"),
    ("stone", "M27 9c-2-5 3-9 8-7s7 6 4 10-10 2-12-3z"),
];
pub(super) const PLANKS: Icon = &[
    ("light", "M3 13l41-4 1 10-41 4z"),
    ("light", "M4 28l40-2 1 10-41 3z"),
    ("k", "M8 16h3v3H8zM38 12h3v3h-3zM9 31h3v3H9zM38 29h3v3h-3z"),
];
pub(super) const HAMMER: Icon = &[
    ("light", "M21 18l6-1 3 28-7 1z"),
    ("stone", "M8 6l29-3 4 7-3 9-28 1z"),
];
pub(super) const PIANO: Icon = &[
    ("k", "M5 41V12C5 3 24 2 26 12c1 8 6 9 13 10 5 1 6 5 6 10v9z"),
    ("p", "M5 28l39 1v7H5z"),
    ("n", "M12 29v6M19 29v6M26 29v6M33 29v6M39 29v6"),
];
/// It still has a dial.
pub(super) const PHONE: Icon = &[
    ("a", "M5 44l5-20h28l5 20z"),
    ("p", "M24 25a8 8 0 1 0 .1 0z"),
    ("stone", "M3 20C3 2 45 2 45 20l-2 5-11-1-1-8H17l-1 8-11 1z"),
];
/// On a house that lies flat.
pub(super) const FLAG: Icon = &[("n", "M12 45V4"), ("p", "M13 5 42 14 13 25z")];
pub(super) const STAR: Icon = &[("y", "M24 3l6 14 15 1-12 10 4 16-13-9-14 9 5-16L3 18l15-1z")];

pub(super) const ARROW_LEFT: Icon = &[("a", "M5 24 24 7v11h19v12H24v11z")];

/// The sign of a room that matters: a pot, a sofa, a tap and a bed. They are drawn large and simple,
/// because they are the smallest pictures on the display.
pub(super) fn room(kind: RoomKind) -> Icon {
    match kind {
        RoomKind::Kitchen => &[
            ("n", "M8 26H1M40 26h7"),
            ("stone", "M8 21h32v17c0 4-2 6-6 6H14c-4 0-6-2-6-6z"),
            ("a", "M5 21c2-13 36-13 38 0z"),
            ("k", "M20 4h8v7h-8z"),
        ],
        RoomKind::Living => &[
            ("k", "M8 38h6v7H8zM34 38h6v7h-6z"),
            ("a", "M9 28V13c0-4 2-6 6-6h18c4 0 6 2 6 6v15z"),
            ("n", "M24 8v17"),
            ("a", "M2 22c5-4 10-1 10 6h24c0-7 5-10 10-6v18H2z"),
        ],
        RoomKind::Bathroom => &[
            ("k", "M10 2h18v6h-6v7h-6V8h-6z"),
            ("stone", "M2 14h27c9 0 14 5 14 15H31c0-3-1-4-4-4H2z"),
            ("glass", "M37 32c4 5 6 7 6 10a6 6 0 0 1-12 0c0-3 2-5 6-10z"),
        ],
        RoomKind::Bedroom => &[
            ("light", "M2 8h6v36H2z"),
            ("light", "M8 34h38v10h-6v-4H8z"),
            ("p", "M8 34V24c0-5 13-5 13 0v10z"),
            ("glass", "M17 34v-8c0-3 2-5 5-5h16c5 0 8 3 8 8v5z"),
        ],
    }
}

/// The sign for what a tool is for. They differ in shape, not only in colour.
pub(super) fn role(role: Role) -> Icon {
    match role {
        Role::Attack => &[(
            "attack",
            "M24 2l5 12 12-6-5 12 11 5-11 5 5 12-12-5-5 11-5-11-12 5 5-12L1 25l11-5L7 8l12 6z",
        )],
        Role::Defence => &[(
            "defence",
            "M24 3l18 6v14c0 11-8 18-18 22C14 41 6 34 6 23V9z",
        )],
        Role::Support => &[("support", "M17 4h14v13h13v14H31v13H17V31H4V17h13z")],
    }
}

/// Adds an icon.
pub(super) fn icon(parent: &Element, class: &str, icon: Icon) -> Result<Element, JsValue> {
    let svg = add_svg(parent, class, "-2 -2 52 52")?;
    shapes(&svg, icon)?;
    Ok(svg)
}

fn shapes(parent: &Element, icon: Icon) -> Result<(), JsValue> {
    for (class, path) in icon {
        add_shape(parent, "path", &[("class", class), ("d", path)])?;
    }
    Ok(())
}
