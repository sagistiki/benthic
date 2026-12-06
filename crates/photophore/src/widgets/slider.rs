//! Slider: Bar. A tall hollow that fills like a bar, with a small handle inside it.

use std::ops::RangeInclusive;

use egui::{
    Color32, Id, Key, LayerId, Order, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget,
    WidgetInfo, pos2, vec2,
};

use super::button::strong;
use super::control::{State, control_with, hollow, ring_colour};
use crate::layout::Piece;
use crate::motion::spring;
use crate::palette::mix;
use crate::shape::{Softness, outline};
use crate::text::{install_fonts, set_line};
use crate::theme::Look;

/// A value in a range: `ui.add(Slider::new(&mut level, 0.0..=1.0).label("Level"))`.
pub struct Slider<'a> {
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    ticks: usize,
    vertical: bool,
    length: Option<f32>,
    label: &'a str,
    enabled: bool,
}

/// The bar at rest, and while held.
const THICK: f32 = 28.0;
const HELD: f32 = 32.0;

impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            value,
            range,
            step: None,
            ticks: 0,
            vertical: false,
            length: None,
            label: "",
            enabled: true,
        }
    }
    /// The value moves in steps of this size.
    pub fn step(self, step: f32) -> Self {
        Self {
            step: Some(step),
            ..self
        }
    }
    /// Dots along the bar, evenly, ends included.
    pub fn ticks(self, n: usize) -> Self {
        Self { ticks: n, ..self }
    }
    /// Upright: a fader, more toward the top.
    pub fn vertical(self) -> Self {
        Self {
            vertical: true,
            ..self
        }
    }
    /// Its length in points; otherwise the room it is given (or 200, or 96 upright).
    pub fn length(self, points: f32) -> Self {
        Self {
            length: Some(points),
            ..self
        }
    }
    /// The name read by screen readers and agents.
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    /// The range made sane: finite, low end first.
    fn bounds(&self) -> (f32, f32) {
        let (a, b) = (*self.range.start(), *self.range.end());
        let (a, b) = if a.is_finite() && b.is_finite() {
            (a, b)
        } else {
            (0.0, 1.0)
        };
        (a.min(b), a.max(b))
    }

    /// A value made sane: in range, on a step.
    fn settle(&self, v: f32) -> f32 {
        let (lo, hi) = self.bounds();
        let v = if v.is_finite() { v.clamp(lo, hi) } else { lo };
        match self.step.filter(|s| s.is_finite() && *s > 0.0) {
            Some(step) => (lo + ((v - lo) / step).round() * step).clamp(lo, hi),
            None => v,
        }
    }

    fn natural(&self, max: Vec2) -> Vec2 {
        let room = if self.vertical { max.y } else { max.x };
        let default = if self.vertical { 96.0 } else { 200.0 };
        let length = self
            .length
            .or_else(|| room.is_finite().then_some(room))
            .unwrap_or(default)
            .max(HELD);
        let length = if room.is_finite() {
            length.min(room.max(0.0))
        } else {
            length
        };
        if self.vertical {
            vec2(HELD, length)
        } else {
            vec2(length, HELD)
        }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let (lo, hi) = self.bounds();
        let span = hi - lo;
        let settled = self.settle(*self.value);
        if settled != *self.value {
            *self.value = settled;
        }
        let (mut response, state) =
            control_with(ui, id, rect, self.enabled, Sense::click_and_drag());
        let look = crate::look(ui);
        // Along the bar, 0 at its start and 1 at its end: from the right, the start is at the right.
        let along = |p: Pos2| -> f32 {
            let t = if self.vertical {
                (rect.bottom() - p.y) / rect.height().max(1.0)
            } else {
                (p.x - rect.left()) / rect.width().max(1.0)
            };
            let t = if look.rtl && !self.vertical {
                1.0 - t
            } else {
                t
            };
            t.clamp(0.0, 1.0)
        };
        let before = *self.value;
        if state.enabled
            && response.is_pointer_button_down_on()
            && let Some(p) = ui.input(|i| i.pointer.interact_pos())
        {
            *self.value = self.settle(lo + along(p) * span);
        }
        if state.focus {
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
            let small = self
                .step
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or(span / 100.0);
            let turn = if look.rtl { -1.0 } else { 1.0 };
            let mut v = *self.value;
            ui.input(|i| {
                for e in &i.events {
                    if let egui::Event::Key {
                        key, pressed: true, ..
                    } = e
                    {
                        match key {
                            Key::ArrowRight => v += small * turn,
                            Key::ArrowLeft => v -= small * turn,
                            Key::ArrowUp => v += small,
                            Key::ArrowDown => v -= small,
                            Key::PageUp => v += span / 10.0,
                            Key::PageDown => v -= span / 10.0,
                            Key::Home => v = lo,
                            Key::End => v = hi,
                            _ => {}
                        }
                    }
                }
            });
            *self.value = self.settle(v);
        }
        if *self.value != before {
            response.mark_changed();
        }
        let held = state.enabled && response.is_pointer_button_down_on();
        let grow = spring(
            ui,
            id.with("photophore-held"),
            f32::from(u8::from(held)),
            look.character.touch(),
        );
        if ui.is_rect_visible(rect) {
            let t = if span > 0.0 {
                (*self.value - lo) / span
            } else {
                0.0
            };
            self.paint(ui, id, &look, rect, t, grow.clamp(0.0, 1.2), state, held);
        }
        let (enabled, value, label) = (self.enabled, *self.value as f64, self.label.to_owned());
        response.widget_info(|| WidgetInfo::slider(enabled, value, label.clone()));
        let step = self.step;
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_min_numeric_value(lo as f64);
            node.set_max_numeric_value(hi as f64);
            if let Some(step) = step.filter(|s| s.is_finite() && *s > 0.0) {
                node.set_numeric_value_step(step as f64);
            }
        });
        response
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        ui: &Ui,
        id: Id,
        look: &Look,
        rect: Rect,
        t: f32,
        grow: f32,
        state: State,
        held: bool,
    ) {
        let tk = &look.tokens;
        let thick = THICK + (HELD - THICK) * grow;
        let length = if self.vertical {
            rect.height()
        } else {
            rect.width()
        };
        // A span of the bar, from `a` to `b` along it (0 at its start), as a rect across `across`.
        let span = |a: f32, b: f32, across: f32| -> Rect {
            if self.vertical {
                Rect::from_min_max(
                    pos2(rect.center().x - across / 2.0, rect.bottom() - b),
                    pos2(rect.center().x + across / 2.0, rect.bottom() - a),
                )
            } else if look.rtl {
                Rect::from_min_max(
                    pos2(rect.right() - b, rect.center().y - across / 2.0),
                    pos2(rect.right() - a, rect.center().y + across / 2.0),
                )
            } else {
                Rect::from_min_max(
                    pos2(rect.left() + a, rect.center().y - across / 2.0),
                    pos2(rect.left() + b, rect.center().y + across / 2.0),
                )
            }
        };
        let track = span(0.0, length, thick);
        if state.enabled {
            hollow(ui, look, track, 9.0, tk.well);
        } else {
            ui.painter().add(Shape::convex_polygon(
                outline(track, 9.0, look.softness),
                mix(tk.bg, tk.text, 0.06),
                Stroke::NONE,
            ));
        }
        let accent = if state.enabled {
            mix(tk.accent, Color32::WHITE, 0.10 * state.hover)
        } else {
            mix(tk.bg, tk.text, 0.22)
        };
        // The fill: 3 in from the track, never shorter than its own width, so it is never a sliver.
        let to = t * length;
        let fill = span(0.0, to.max(thick - 6.0), thick).shrink(3.0);
        ui.painter().add(Shape::convex_polygon(
            outline(fill, 6.5, look.softness),
            accent,
            Stroke::NONE,
        ));
        if self.ticks >= 2 {
            for i in 0..self.ticks {
                let d = (i as f32 / (self.ticks - 1) as f32 * length).clamp(9.0, length - 9.0);
                let inside = d <= to.max(thick - 6.0);
                let colour = if inside {
                    tk.on_accent.gamma_multiply(0.75)
                } else {
                    tk.muted.gamma_multiply(0.7)
                };
                ui.painter()
                    .circle_filled(span(d, d, 0.0).center(), 1.5, colour);
            }
        }
        // The handle: a small pill 9 back from the fill's end.
        let at = (to.max(thick - 6.0) - 9.0).max(7.0);
        let handle = if self.vertical {
            span(at - 1.5, at + 1.5, 0.0)
        } else {
            span(at - 1.5, at + 1.5, 0.0)
        };
        let tall = thick - 16.0;
        let handle = if self.vertical {
            Rect::from_center_size(handle.center(), vec2(tall, 3.0))
        } else {
            Rect::from_center_size(handle.center(), vec2(3.0, tall))
        };
        let handle_colour = if state.enabled {
            tk.on_accent
        } else {
            mix(tk.bg, tk.text, 0.4)
        };
        ui.painter().add(Shape::convex_polygon(
            outline(handle, 1.5, Softness::Round),
            handle_colour,
            Stroke::NONE,
        ));
        if state.focus {
            let ring = outline(track.expand(3.5), 11.0, look.softness);
            ui.painter().add(Shape::closed_line(
                ring,
                Stroke::new(2.0, ring_colour(look)),
            ));
        }
        // Held: the value on a small plate of ink above the fill's end.
        if held {
            install_fonts(ui.ctx());
            let decimals = self
                .step
                .filter(|s| s.is_finite() && *s > 0.0)
                .map_or(2, |s| {
                    if s >= 1.0 {
                        0
                    } else if s >= 0.1 {
                        1
                    } else {
                        2
                    }
                });
            let text = format!("{:.*}", decimals, *self.value);
            let line = set_line(ui.ctx(), &text, &strong(12.0), tk.bg, None);
            let end = span(to.max(thick - 6.0), to.max(thick - 6.0), 0.0).center();
            let plate = Rect::from_center_size(
                end - vec2(0.0, 32.0),
                vec2((line.width + 16.0).max(38.0), 24.0),
            );
            let painter = ui.ctx().layer_painter(LayerId::new(
                Order::Tooltip,
                id.with("photophore-slider-plate"),
            ));
            painter.add(Shape::convex_polygon(
                outline(plate, 8.0, look.softness),
                tk.text,
                Stroke::NONE,
            ));
            let left = plate.center().x - line.width / 2.0;
            let top = plate.center().y - line.height / 2.0;
            for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                painter.galley(pos2(left + x, top), galley.clone(), tk.bg);
            }
        }
    }
}

impl Widget for Slider<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = self.natural(vec2(ui.available_width(), ui.available_height()));
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let id =
            ui.next_auto_id()
                .with(("photophore slider", rect.min.x as i32, rect.min.y as i32));
        self.draw(ui, id, rect)
    }
}

impl Piece for Slider<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        self.natural(max)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
