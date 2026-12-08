//! The spacing scale.

/// The spacing scale. Gaps and padding take nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Space {
    #[default]
    None,
    S4,
    S8,
    S12,
    S16,
    S24,
    S32,
}

impl Space {
    /// The space in points.
    pub fn points(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::S4 => 4.0,
            Self::S8 => 8.0,
            Self::S12 => 12.0,
            Self::S16 => 16.0,
            Self::S24 => 24.0,
            Self::S32 => 32.0,
        }
    }
}
