//! Text: Photophore's typefaces and their scale.

mod bidi;
mod edit;
mod field;
mod label;
mod number;
mod runs;
mod search;
mod style;

pub use bidi::{VisualLine, joins_before, mirrored, steers, visual_map};
pub use edit::{Edit, Pin, Stop, Stops, beside, nearest, stops, wrap};
pub use field::TextField;
pub use label::Text;
pub use number::NumberField;
pub use runs::{DrawRun, SetLine, draw_runs, paint_text, set_line};
pub use search::SearchField;
pub use style::{TextStyle, install_fonts};
