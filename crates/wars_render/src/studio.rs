//! What a picture for a menu needs and a fight does not. Without the feature `pictures` all of it is
//! fixed, so the game does not get larger.

/// Height of the picture as an angle.
const FIELD_OF_VIEW: f32 = 1.2;

/// How a picture differs from one of a fight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Studio {
    /// Height of the picture as an angle in radians, if not the usual one.
    #[cfg(feature = "pictures")]
    pub lens: Option<f32>,
    /// Shows only people, animals and tools, on a plain ground that is so bright, from 0 to 1. Two
    /// pictures on black and on white tell how clear each pixel is.
    #[cfg(feature = "pictures")]
    pub alone: Option<f32>,
}

#[cfg(feature = "pictures")]
impl Studio {
    pub(crate) fn lens(self) -> f32 {
        self.lens.unwrap_or(FIELD_OF_VIEW)
    }

    pub(crate) fn alone(self) -> Option<f32> {
        self.alone
    }
}

#[cfg(not(feature = "pictures"))]
#[expect(
    clippy::unused_self,
    reason = "the same calls as with the feature `pictures`"
)]
impl Studio {
    pub(crate) fn lens(self) -> f32 {
        FIELD_OF_VIEW
    }

    pub(crate) fn alone(self) -> Option<f32> {
        None
    }
}
