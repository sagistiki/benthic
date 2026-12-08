//! The site's builder (decision 78): a calm panel of choices (the look first, the rest folded)
//! beside the Studio bento, which every choice changes at once. Its code is what
//! `benthic init --preset` takes.

use benthic::Preset;
use benthic::data::TableLook;
use benthic::motion::Character;
use benthic::navigation::ToolbarLook;
use benthic::palette::Scheme;
use benthic::shape::Softness;
use benthic::surface::{Role, surface};
use benthic::text::{Text, TextStyle};
use benthic::theme::{Direction, Finish, Mode};
use benthic::widgets::{Segmented, SegmentedLook, Swatches, Toggle};
use eframe::egui::{Align, Color32, Layout, Rect, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::bento::studio_bento;

/// The size the builder is laid out at. A smaller canvas shows it whole, scaled down
/// (`fit_zoom`), rather than squeezing the bento's cards until their content is cut.
pub const SIZE: Vec2 = vec2(1360.0, 860.0);

/// The zoom that fits the builder in a canvas of `native` points (at zoom 1): 1 when it fits,
/// smaller when the canvas is narrower or shorter than `SIZE`, never under a half.
pub fn fit_zoom(native: Vec2) -> f32 {
    (native.x / SIZE.x).min(native.y / SIZE.y).clamp(0.5, 1.0)
}

const PANEL: f32 = 330.0;
const GAP: f32 = 28.0;
/// A width the swatches fill six to a row (`Swatches::per_row`: 152 to 177).
const SWATCH_ROW: f32 = 176.0;

/// The builder's state: the preset being made, and whether the folded choices are open.
pub struct Builder {
    pub preset: Preset,
    more: bool,
}

impl Default for Builder {
    fn default() -> Builder {
        Builder::new()
    }
}

fn names() -> Vec<&'static str> {
    Scheme::ALL.iter().map(|(n, _)| *n).collect()
}

fn colours() -> Vec<Color32> {
    Scheme::ALL.iter().map(|(_, s)| s.colour()).collect()
}

impl Builder {
    pub fn new() -> Builder {
        Builder {
            preset: Preset::default(),
            more: false,
        }
    }

    /// The code of the look as it is now.
    pub fn code(&self) -> String {
        self.preset.code()
    }

    /// The panel and the live bento, filling `ui`, at `time` seconds.
    pub fn ui(&mut self, ui: &mut Ui, time: f64) {
        benthic::install(ui.ctx(), self.preset.theme);
        let look = benthic::look(ui);
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, look.tokens.bg);
        let area = full.shrink2(vec2(40.0, 24.0));
        let (panel, stage) = if look.rtl {
            (
                Rect::from_min_max(pos2(area.right() - PANEL, area.top()), area.max),
                Rect::from_min_max(area.min, pos2(area.right() - PANEL - GAP, area.bottom())),
            )
        } else {
            (
                Rect::from_min_max(area.min, pos2(area.left() + PANEL, area.bottom())),
                Rect::from_min_max(pos2(area.left() + PANEL + GAP, area.top()), area.max),
            )
        };
        surface(ui, &look, panel, 24.0, Role::Surface, 0.2);
        let mut p = ui.new_child(
            UiBuilder::new()
                .id_salt("builder-panel")
                .max_rect(panel.shrink(24.0))
                .layout(Layout::top_down(if look.rtl {
                    Align::Max
                } else {
                    Align::Min
                })),
        );
        p.spacing_mut().item_spacing = vec2(10.0, 10.0);
        self.panel(&mut p);

        // The stage: its heading, then the bento under it.
        let head = Rect::from_min_size(stage.min, vec2(stage.width(), 40.0));
        let mut h = ui.new_child(
            UiBuilder::new()
                .id_salt("builder-head")
                .max_rect(head)
                .layout(Layout::top_down(if look.rtl {
                    Align::Max
                } else {
                    Align::Min
                })),
        );
        h.add(Text::new("Your look, in a real screen").style(TextStyle::Title));
        let rest = Rect::from_min_max(pos2(stage.left(), stage.top() + 56.0), stage.max);
        let mut b = ui.new_child(UiBuilder::new().id_salt("builder-stage").max_rect(rest));
        studio_bento(&mut b, &self.preset, time);
    }

    fn panel(&mut self, ui: &mut Ui) {
        let muted = benthic::look(ui).tokens.muted;
        let label = |ui: &mut Ui, words: &str| {
            ui.add_space(6.0);
            ui.add(Text::new(words).style(TextStyle::Caption).colour(muted));
        };
        let t = &mut self.preset.theme;
        ui.add(Text::new("Your look").style(TextStyle::Heading));
        let width = ui.available_width();

        label(ui, "Colour set");
        let names = names();
        let colours = colours();
        let mut chosen = Scheme::ALL
            .iter()
            .position(|(_, s)| *s == t.scheme)
            .unwrap_or(0);
        // Six to a row, as the mockup sets them.
        ui.allocate_ui(vec2(SWATCH_ROW, 80.0), |ui| {
            ui.add(Swatches::new(&mut chosen, &colours).names(&names));
        });
        t.scheme = Scheme::ALL[chosen].1;

        label(ui, "Light");
        ui.add(
            Segmented::new(&mut t.mode)
                .width(width)
                .item(Mode::Dark, "Night")
                .item(Mode::Light, "Day")
                .item(Mode::System, "System"),
        );
        label(ui, "Finish");
        ui.add(
            Segmented::new(&mut t.finish)
                .width(width)
                .item(Finish::Soft, "Soft")
                .item(Finish::Satin, "Satin")
                .item(Finish::Clay, "Clay"),
        );
        label(ui, "Softness");
        ui.add(
            Segmented::new(&mut t.softness)
                .width(width)
                .item(Softness::Crisp, "Crisp")
                .item(Softness::Soft, "Soft")
                .item(Softness::Softer, "Softer")
                .item(Softness::Round, "Round"),
        );
        label(ui, "Motion");
        ui.add(
            Segmented::new(&mut t.character)
                .width(width)
                .item(Character::Snappy, "Snappy")
                .item(Character::Bouncy, "Bouncy")
                .item(Character::Crisp, "Crisp"),
        );

        // The rest, folded at the foot.
        ui.add_space(14.0);
        let mut glass = t.floating_finish == Some(Finish::Glass);
        ui.add(Toggle::new(&mut glass).label("Glass on floating surfaces"));
        t.floating_finish = glass.then_some(Finish::Glass);
        let mut rtl = t.direction == Direction::Rtl;
        ui.add(Toggle::new(&mut rtl).label("Right to left (עברית)"));
        t.direction = if rtl { Direction::Rtl } else { Direction::Auto };
        ui.add(Toggle::new(&mut self.more).label("Segmented, table, toolbar looks"));
        if self.more {
            ui.add(
                Segmented::new(&mut self.preset.segmented)
                    .width(width)
                    .item(SegmentedLook::Raised, "Raised")
                    .item(SegmentedLook::Block, "Block"),
            );
            ui.add(
                Segmented::new(&mut self.preset.table)
                    .width(width)
                    .item(TableLook::Lines, "Lines")
                    .item(TableLook::Hollow, "Hollow"),
            );
            ui.add(
                Segmented::new(&mut self.preset.toolbar)
                    .width(width)
                    .item(ToolbarLook::Plain, "Plain")
                    .item(ToolbarLook::Floating, "Floating"),
            );
        }
    }
}
