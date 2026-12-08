//! The components: buttons, switches, sliders and the rest, each in the look Sagi chose,
//! drawn on the theme's surfaces so every scheme, finish, softness and mode applies.

mod badge;
mod button;
mod control;
mod divider;
mod drop;
mod range;
mod segmented;
mod slider;
mod surface;
mod swatches;
mod toggle;
mod tooltip;

pub use badge::{Badge, Chip, ChipResponse, Tone, count_on, tone_colours};
pub use button::{Button, ButtonRole, IconButton};
pub use control::{ControlSize, State, control, focus_ring, hollow, ring_colour};
pub(crate) use control::{piece_in_hollow, place};
pub use divider::Divider;
pub use drop::{Dropped, FileDrop};
pub use range::RangeSlider;
pub use segmented::{Segment, Segmented, SegmentedLook, SegmentedSize};
pub use slider::Slider;
pub use surface::Surface;
pub use swatches::Swatches;
pub use toggle::{Checkbox, Radio, Toggle, ToggleSize};
pub use tooltip::{paint_tooltip, tooltip};
