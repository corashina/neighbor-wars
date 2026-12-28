/// The four rooms of each house that its owner misses for a while after they have fallen.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RoomKind {
    Kitchen,
    Living,
    Bathroom,
    Bedroom,
}

impl RoomKind {
    /// In the order of [`RoomKind::index`] and of the signs on the display.
    pub const ALL: [Self; 4] = [Self::Kitchen, Self::Living, Self::Bathroom, Self::Bedroom];

    /// 0 to 3, for lists with something for each of them.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }
}
