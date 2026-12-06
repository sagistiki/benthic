//! Palettes planned from one colour.
//!
//! Colours are chosen in OKLCH, where equal steps look equal, and brought into
//! what a screen can show before they are used.

mod oklch;
mod scheme;
mod tokens;
mod tones;

pub use oklch::{colour_of, contrast, fit, mix, oklab_to_linear, oklch, to_oklch};
pub use scheme::{deepen, Scheme, DAY_PAGE};
pub use tokens::Tokens;
pub use tones::{own_step, tones, Strength, TONE_LIGHTNESS, TONE_STEPS};
