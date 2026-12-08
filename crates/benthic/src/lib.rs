//! Benthic: a design and motion system for Rust interfaces, as a layer on egui.
//!
//! Work in progress: the foundations (colour, shape, motion, theme) come first.

pub mod catalogue;
pub mod data;
pub mod feedback;
pub mod glass;
pub mod graph;
pub mod icon;
pub mod layout;
pub mod motion;
pub mod navigation;
pub mod overlay;
pub mod palette;
pub mod preset;
pub use preset::Preset;
pub mod people;
pub mod record;
pub mod shape;
pub mod surface;
pub mod text;
pub mod theme;
pub mod widgets;
pub mod window;

use theme::{Look, Theme};

/// Sets the theme and adds Benthic's fonts. Safe to call every frame.
pub fn install(ctx: &egui::Context, theme: Theme) {
    text::install_fonts(ctx);
    theme::install(ctx, theme);
}

/// What was installed, or `Theme::default()`.
pub fn theme(ctx: &egui::Context) -> Theme {
    theme::installed(ctx)
}

/// The theme as it is on screen this frame, gliding toward the installed one.
/// Call it once per frame per place that draws.
pub fn look(ui: &egui::Ui) -> Look {
    theme::look(ui)
}
