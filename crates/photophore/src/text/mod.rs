//! Text: Photophore's typefaces and their scale.

mod bidi;
mod style;

pub use bidi::{VisualLine, joins_before, mirrored, steers, visual_map};
pub use style::{TextStyle, install_fonts};
