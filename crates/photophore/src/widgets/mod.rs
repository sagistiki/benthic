//! The components: buttons, switches, sliders and the rest, each in the look Sagi chose,
//! drawn on the theme's surfaces so every scheme, finish, softness and mode applies.

mod button;
mod control;
mod segmented;
mod slider;
mod surface;
mod toggle;

pub use button::{Button, ButtonRole, IconButton};
pub use control::{ControlSize, State, control, focus_ring, hollow, ring_colour};
pub use segmented::{Segment, Segmented, SegmentedLook, SegmentedSize};
pub use slider::Slider;
pub use surface::Surface;
pub use toggle::{Checkbox, Radio, Toggle, ToggleSize};
