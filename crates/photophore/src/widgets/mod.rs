//! The components: buttons, switches, sliders and the rest, each in the look Sagi chose,
//! drawn on the theme's surfaces so every scheme, finish, softness and mode applies.

mod control;
mod surface;

pub use control::{ControlSize, State, control, focus_ring, hollow, ring_colour};
pub use surface::Surface;
