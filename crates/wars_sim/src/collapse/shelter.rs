//! A house under shelter: for a while nothing breaks it.

use wars_core::Owner;

use super::Collapse;

impl Collapse {
    /// Turns the shelter of a house on or off. Everything that waited goes on afterwards.
    pub fn shelter(&mut self, owner: Owner, on: bool) {
        let before = std::mem::replace(&mut self.sheltered[owner.index()], on);
        if before && !on {
            self.stir(owner.index());
            self.check_support = true;
        }
    }

    pub fn is_sheltered(&self, owner: Owner) -> bool {
        self.sheltered[owner.index()]
    }

    /// Whether a piece still stands and nothing may break it now.
    pub(super) fn safe(&self, piece: usize) -> bool {
        self.sheltered[self.house(piece)] && self.standing(piece)
    }
}
