//! Palettes planned from one colour.
//!
//! Colours are chosen in OKLCH, where equal steps look equal, and brought into
//! what a screen can show before they are used.

mod oklch;

pub use oklch::{colour_of, contrast, fit, mix, oklab_to_linear, oklch, to_oklch};
