//! Text: Photophore's typefaces and their scale.

mod bidi;
mod label;
mod runs;
mod style;

pub use bidi::{VisualLine, joins_before, mirrored, steers, visual_map};
pub use label::Text;
pub use runs::{DrawRun, SetLine, draw_runs, paint_text, set_line};
pub use style::{TextStyle, install_fonts};
