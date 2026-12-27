//! Splits a house into rooms. A house breaks room by room, so each room falls as one section.

use wars_core::RoomKind;

use crate::{model::House, plan::planned_rooms};

/// A box from the middle of one wall to the middle of the next, and from the underside of its
/// floor to the underside of the floor or roof above. The rooms of a storey cover its whole block.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    /// Starts with the id of its block or chimney and a dot, like the parts that belong to it.
    pub id: String,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// What a room of this kind is called in the houses, the best name first.
fn names(kind: RoomKind) -> &'static [&'static str] {
    match kind {
        RoomKind::Kitchen => &["kitchen", "galley"],
        RoomKind::Living => &["living", "lounge", "salon", "parlour", "den", "spinning"],
        RoomKind::Bathroom => &["bathroom", "washroom"],
        RoomKind::Bedroom => &["bedroom", "bunks"],
    }
}

impl House {
    /// The id of the room in the house itself that counts as this kind, as in [`House::rooms`]. An
    /// annex never has one. If no name fits, which the tests rule out, it is the first room.
    #[must_use]
    pub fn key_room(&self, kind: RoomKind) -> String {
        let rooms = planned_rooms(self.main());
        let named = |name: &&str| {
            let is_it = |id: &&str| id.rsplit('.').next() == Some(name);
            rooms.iter().map(|room| room.id.as_str()).find(is_it)
        };
        let found = names(kind).iter().find_map(named);
        let first = rooms.first().map(|room| room.id.as_str());
        found.or(first).unwrap_or_default().to_owned()
    }

    /// Every room of the house, in a fixed order. A chimney counts as a room of its own.
    #[must_use]
    pub fn rooms(&self) -> Vec<Room> {
        let chimneys = self.chimneys.iter().map(|c| Room {
            id: format!("{}.stack", c.id),
            min: [c.at[0] - c.size[0] / 2.0, 0.0, c.at[1] - c.size[1] / 2.0],
            max: [
                c.at[0] + c.size[0] / 2.0,
                c.height,
                c.at[1] + c.size[1] / 2.0,
            ],
        });
        let blocks = self.blocks.iter().flat_map(planned_rooms);
        blocks.chain(chimneys).collect()
    }
}
