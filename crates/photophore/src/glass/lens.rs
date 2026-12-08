//! The lens (Sagi's pick 5.4, Clear): a disc of clear glass that is all rim, dragged over
//! what is beneath it, bending and magnifying it toward its edge.

use egui::{Key, Pos2, Rect, Response, Sense, Ui, Vec2, WidgetInfo};

use crate::shape::Softness;
use crate::theme::Look;

/// A lens the user drags: `Lens::new(&mut at).name("Magnifier").show(ui)`. Its middle is kept
/// inside `within` (the ui's room by default); the arrows move it a point, a Shift ten.
pub struct Lens<'a> {
    at: &'a mut Pos2,
    radius: f32,
    within: Option<Rect>,
    name: String,
}

impl<'a> Lens<'a> {
    pub fn new(at: &'a mut Pos2) -> Lens<'a> {
        Lens {
            at,
            radius: 50.0,
            within: None,
            name: String::new(),
        }
    }

    /// Its radius (50 by default, as on the board).
    pub fn radius(self, radius: f32) -> Lens<'a> {
        Lens {
            radius: radius.max(4.0),
            ..self
        }
    }

    /// Where it may go: the whole disc stays inside.
    pub fn within(self, within: Rect) -> Lens<'a> {
        Lens {
            within: Some(within),
            ..self
        }
    }

    /// Its name, for screen readers, in the app's words.
    pub fn name(self, name: impl Into<String>) -> Lens<'a> {
        Lens {
            name: name.into(),
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let look = crate::look(ui);
        let room = self.within.unwrap_or_else(|| ui.max_rect());
        let r = self.radius;
        let keep = |p: Pos2| {
            let inner = room.shrink(r);
            if inner.is_positive() {
                inner.clamp(p)
            } else {
                room.center()
            }
        };
        *self.at = keep(*self.at);
        let disc = Rect::from_center_size(*self.at, Vec2::splat(2.0 * r));
        let id = ui.next_auto_id().with("photophore-lens");
        let response = ui.interact(disc, id, Sense::click_and_drag());
        if response.dragged() {
            *self.at = keep(*self.at + response.drag_delta());
        }
        if response.has_focus() {
            // It keeps the arrows while it has the focus (egui would move the focus on); egui
            // takes the filter from the frame after it gains the focus, so one more frame.
            if !ui.memory(|m| m.had_focus_last_frame(id)) {
                ui.ctx().request_repaint();
            }
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
            let step = if ui.input(|i| i.modifiers.shift) {
                10.0
            } else {
                1.0
            };
            let d = ui.input(|i| {
                let mut d = Vec2::ZERO;
                if i.key_pressed(Key::ArrowLeft) {
                    d.x -= step;
                }
                if i.key_pressed(Key::ArrowRight) {
                    d.x += step;
                }
                if i.key_pressed(Key::ArrowUp) {
                    d.y -= step;
                }
                if i.key_pressed(Key::ArrowDown) {
                    d.y += step;
                }
                d
            });
            if d != Vec2::ZERO {
                *self.at = keep(*self.at + d);
            }
        }
        let name = self.name.clone();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
        let disc = Rect::from_center_size(*self.at, Vec2::splat(2.0 * r));
        if ui.is_rect_visible(disc) {
            let round = Look {
                softness: Softness::Round,
                ..look
            };
            #[cfg(feature = "glass")]
            let drawn = if super::installed(ui.ctx()) {
                super::paint_pane(
                    ui.painter(),
                    &round,
                    disc,
                    r,
                    super::GlassLook::lens(),
                    1.0,
                    None,
                );
                true
            } else {
                false
            };
            #[cfg(not(feature = "glass"))]
            let drawn = false;
            if !drawn {
                ui.painter().circle_stroke(
                    *self.at,
                    r - 0.75,
                    egui::Stroke::new(1.5, look.tokens.line),
                );
            }
            if response.has_focus() {
                crate::widgets::focus_ring(ui, &round, disc, r);
            }
        }
        response
    }
}
