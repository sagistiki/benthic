//! The toolbar: Plain by default (part of the page, a fine line under it; Sagi's choice of
//! 7.12, row 57), Floating as the option (raised cards over the work, row 35). In them, tools
//! are icons; the one in use is tinted with the accent, the one under the pointer washed.

use egui::{Color32, Id, Rect, Response, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

/// How a toolbar stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToolbarLook {
    /// Part of the page, a fine line under it; its pieces 24 in from each end.
    #[default]
    Plain,
    /// A raised card floating over the work; its pieces 8 in.
    Floating,
}

/// The ground a toolbar's tools stand on, while it draws them.
fn ground_key() -> Id {
    Id::unique("photophore-tool-ground")
}

use crate::icon::Icon;
use crate::layout::{Align, Piece, Row, Space};
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, floating};
use crate::widgets::{control, focus_ring, tooltip};

/// A bar across the work: `Toolbar::new().add(..).add(Spacer::grow()).add(..).show(ui, rect)`.
/// Plain by default (24 in from each end), Floating as the option (8 in); its pieces stand in a
/// row from the reading side, on its middle line.
pub struct Toolbar<'a> {
    row: Row<'a>,
    height: f32,
    look: ToolbarLook,
    inset: f32,
    title_bar: bool,
    captions: [&'a str; 4],
}

impl Default for Toolbar<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Toolbar<'a> {
    pub fn new() -> Self {
        Self {
            row: Row::new()
                .padding_xy(Space::S24, Space::None)
                .align(Align::Center),
            height: 48.0,
            look: ToolbarLook::Plain,
            inset: 24.0,
            title_bar: false,
            captions: ["Minimize", "Maximize", "Restore", "Close"],
        }
    }
    #[allow(clippy::should_implement_trait)]
    pub fn add(self, piece: impl Piece + 'a) -> Self {
        Self {
            row: self.row.add(piece),
            ..self
        }
    }
    /// Plain (the default) or Floating.
    pub fn look(self, look: ToolbarLook) -> Self {
        let inset = match look {
            ToolbarLook::Plain => Space::S24,
            ToolbarLook::Floating => Space::S8,
        };
        Self {
            row: self.row.padding_xy(inset, Space::None),
            look,
            inset: inset.points(),
            ..self
        }
    }
    /// The window's title bar (Unified): it drags the window, a double click maximises it; at
    /// the window's top-left on a Mac it leaves the lights their room, and at its far top
    /// corner elsewhere it holds the window's buttons.
    pub fn title_bar(self, title_bar: bool) -> Self {
        Self { title_bar, ..self }
    }
    /// The names of the window's buttons it holds ("Minimize", "Maximize", "Restore", "Close").
    pub fn caption_labels(
        self,
        minimize: &'a str,
        maximize: &'a str,
        restore: &'a str,
        close: &'a str,
    ) -> Self {
        Self {
            captions: [minimize, maximize, restore, close],
            ..self
        }
    }
    /// Its height: 48 by default (52 for a plain bar of the page), 46 for a bar of tools.
    pub fn height(self, height: f32) -> Self {
        Self { height, ..self }
    }
    /// Draws it in `rect`.
    pub fn show(mut self, ui: &mut Ui, rect: Rect) {
        let id = ui.auto_id_with("photophore-toolbar");
        Piece::show(&mut self, ui, id, rect);
    }
}

impl Piece for Toolbar<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(if max.x.is_finite() { max.x } else { 480.0 }, self.height)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let look = crate::look(ui);
        let t = look.tokens;
        let ground = match self.look {
            ToolbarLook::Plain => {
                ui.painter().rect_filled(rect, 0.0, t.bg);
                ui.painter().line_segment(
                    [
                        pos2(rect.left(), rect.bottom() - 0.5),
                        pos2(rect.right(), rect.bottom() - 0.5),
                    ],
                    Stroke::new(1.0, t.line),
                );
                t.bg
            }
            ToolbarLook::Floating => {
                let radius = if rect.height() <= 46.5 { 15.0 } else { 16.0 };
                floating(ui, &look, rect, radius, Role::Surface, 0.6).fill
            }
        };
        // The title bar: the drag behind the pieces, and room for the window's buttons.
        let mut room = rect;
        let mut captions = false;
        let slack = crate::window::CORNER_SLACK;
        let screen = ui.ctx().content_rect();
        let at_top = rect.top() <= screen.top() + slack;
        if self.title_bar && at_top {
            // (Only a bar at the window's top moves it.)
            crate::window::drag_area(ui, rect);
            let lights = crate::window::lights_room(ui.ctx());
            if at_top && lights > 0.0 && rect.left() < screen.left() + lights {
                // (The lights at the window's left in any language; the row's own inset
                // stands after them.)
                room.min.x = room.min.x.max(screen.left() + lights - self.inset);
            }
            let far = if look.rtl {
                rect.left() <= screen.left() + slack
            } else {
                rect.right() >= screen.right() - slack
            };
            if at_top && lights == 0.0 && far {
                captions = true;
                if look.rtl {
                    room.min.x += CAPTIONS;
                } else {
                    room.max.x -= CAPTIONS;
                }
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(ground_key(), ground));
        Piece::show(&mut self.row, ui, id.with("photophore-toolbar-row"), room);
        ui.ctx().data_mut(|d| d.remove::<Color32>(ground_key()));
        if captions {
            let [a, b, c, d] = self.captions;
            crate::window::Captions::new()
                .labels(a, b, c, d)
                .show(ui, rect);
        }
    }
}

/// Windows' three buttons at the far edge of a title bar.
const CAPTIONS: f32 = 3.0 * 46.0;

/// A tool as an icon: `ToolButton::new("cursor", "Select").chosen(true)`. Its label is its name
/// for screen readers and its tooltip.
pub struct ToolButton<'a> {
    icon: &'static str,
    label: &'a str,
    chosen: bool,
    enabled: bool,
    clicked: Option<&'a mut bool>,
}

/// A tool's hit area: tools touch, each drawn 30 wide.
const CELL: f32 = 32.0;

impl<'a> ToolButton<'a> {
    pub fn new(icon: &'static str, label: &'a str) -> Self {
        Self {
            icon,
            label,
            chosen: false,
            enabled: true,
            clicked: None,
        }
    }
    /// Set to true on the frame it is clicked, where it stands in a toolbar (as a piece).
    pub fn clicked(self, clicked: &'a mut bool) -> Self {
        Self {
            clicked: Some(clicked),
            ..self
        }
    }
    /// The tool in use: tinted with the accent.
    pub fn chosen(self, chosen: bool) -> Self {
        Self { chosen, ..self }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    fn draw(&self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let (response, state) = control(ui, id, rect, self.enabled);
        if ui.is_rect_visible(rect) {
            let look = crate::look(ui);
            let t = &look.tokens;
            let cell = rect.shrink(1.0);
            let ground = ui
                .ctx()
                .data(|d| d.get_temp::<Color32>(ground_key()))
                .unwrap_or(t.surface);
            let (behind, ink) = if self.chosen {
                (
                    Some(mix(ground, t.accent, 0.16 + (0.26 - 0.16) * look.night)),
                    mix(
                        mix(t.accent, Color32::BLACK, 0.2),
                        mix(t.accent, Color32::WHITE, 0.5),
                        look.night,
                    ),
                )
            } else if state.hover > 0.01 {
                (
                    Some(mix(ground, t.text, 0.08 * state.hover)),
                    mix(t.muted, t.text, state.hover),
                )
            } else {
                (None, t.muted)
            };
            let ink = if self.enabled {
                ink
            } else {
                mix(t.muted, ground, 0.5)
            };
            if let Some(fill) = behind {
                ui.painter().add(egui::Shape::convex_polygon(
                    outline(cell, 9.0, look.softness),
                    fill,
                    Stroke::NONE,
                ));
            }
            Icon::new(self.icon).paint_on(
                ui.painter(),
                Rect::from_center_size(cell.center(), Vec2::splat(18.0)),
                ink,
                look.rtl,
            );
            if state.focus {
                focus_ring(ui, &look, cell, 9.0);
            }
        }
        tooltip(&response, self.label, None);
        let (enabled, chosen, label) = (self.enabled, self.chosen, self.label.to_owned());
        response.widget_info(|| {
            WidgetInfo::selected(egui::Role::Button, enabled, chosen, label.clone())
        });
        response
    }
}

impl Widget for ToolButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (id, rect) = crate::widgets::place(ui, Vec2::splat(CELL));
        self.draw(ui, id, rect)
    }
}

impl Piece for ToolButton<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        Vec2::splat(CELL)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let rect = Rect::from_center_size(rect.center(), Vec2::splat(CELL));
        let response = self.draw(ui, id, rect);
        if response.clicked()
            && let Some(slot) = self.clicked.as_deref_mut()
        {
            *slot = true;
        }
    }
}

/// A fine upright line between groups of tools, in a 12-wide slot.
pub struct ToolSeparator;

impl Piece for ToolSeparator {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        vec2(12.0, 20.0)
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        let look = crate::look(ui);
        let x = rect.center().x;
        let cy = rect.center().y;
        ui.painter().line_segment(
            [pos2(x, cy - 10.0), pos2(x, cy + 10.0)],
            Stroke::new(1.0, look.tokens.line),
        );
    }
}
