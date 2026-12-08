//! Text: Photophore's typefaces and their scale.

mod bidi;
mod date;
mod edit;
mod field;
mod hex;
mod label;
mod number;
mod runs;
mod search;
mod shortcut;
mod style;
mod tags;

pub use bidi::{VisualLine, joins_before, mirrored, steers, visual_map};
pub use date::{Calendar, Date, DatePicker, TimeField, days_in_month};
pub use edit::{Edit, Pin, Stop, Stops, beside, nearest, stops, wrap};
pub use field::TextField;
pub use hex::{HexField, HexResponse, hex_of, parse_hex};
pub use label::Text;
pub use number::{NumberField, StepperLook};
pub use runs::{DrawRun, SetLine, draw_runs, paint_text, set_line};
pub(crate) use runs::{paint_line, paint_line_centred, paint_line_in};
pub use search::SearchField;
pub use shortcut::ShortcutField;
pub(crate) use style::font_at;
pub use style::{TextStyle, install_fonts};
pub use tags::TagField;
