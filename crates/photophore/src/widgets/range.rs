//! The range slider (Bar with values, row 52): the Bar with two handles and the fill between
//! them; while a handle is held (or has the keyboard) its value stands over it on a plate of
//! Ink. A press on the bar takes the nearer handle; the handles never cross. From the right
//! in Hebrew.

use std::ops::RangeInclusive;

use egui::{
    EventFilter, Id, Key, LayerId, Order, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget,
    WidgetInfo, pos2, vec2,
};

use super::button::strong;
use super::control::{hollow, ring_colour};
use crate::layout::Piece;
use crate::shape::{Softness, outline};
use crate::text::{install_fonts, set_line};

/// The bar: 32 high, radius 10; the fill 4 in from its top and bottom, radius 7.
const HIGH: f32 = 32.0;
const RADIUS: f32 = 10.0;
const FILL_IN: f32 = 4.0;
const FILL_RADIUS: f32 = 7.0;
/// A handle: 3 × 14, 7 in from its end of the fill; 24 wide to the keyboard's ring.
const HANDLE: Vec2 = vec2(3.0, 14.0);
const HANDLE_IN: f32 = 7.0;
/// The plate: 26 high, 52 wide at least, radius 8, its middle 22 over the bar.
const PLATE_HIGH: f32 = 26.0;
const PLATE_WIDE: f32 = 52.0;
const PLATE_UP: f32 = 22.0;

type Words<'a> = Box<dyn Fn(f32) -> String + 'a>;

/// `ui.add(RangeSlider::new(&mut from, &mut to, 0.0..=200.0).label("Price"))`.
pub struct RangeSlider<'a> {
    low: &'a mut f32,
    high: &'a mut f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    length: Option<f32>,
    label: &'a str,
    names: (&'a str, &'a str),
    words: Option<Words<'a>>,
}

#[derive(Clone, Copy, Default)]
struct Held {
    /// Which handle a press took: 0 the low, 1 the high.
    which: Option<usize>,
    /// How far its value stood from the pointer when it was taken (a handle taken by itself
    /// keeps its value; a press on the bar takes the nearer one to the pointer).
    offset: f32,
}

impl<'a> RangeSlider<'a> {
    pub fn new(low: &'a mut f32, high: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            low,
            high,
            range,
            step: None,
            length: None,
            label: "",
            names: ("Minimum", "Maximum"),
            words: None,
        }
    }
    /// The values move in steps of this size.
    pub fn step(self, step: f32) -> Self {
        Self {
            step: Some(step),
            ..self
        }
    }
    /// Its length (280 by default, or the room it is given).
    pub fn length(self, length: f32) -> Self {
        Self {
            length: Some(length),
            ..self
        }
    }
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    /// The handles' names for screen readers ("Minimum", "Maximum" by default).
    pub fn names(self, low: &'a str, high: &'a str) -> Self {
        Self {
            names: (low, high),
            ..self
        }
    }
    /// What the plate over a held handle says (the number, by default).
    pub fn value_text(self, words: impl Fn(f32) -> String + 'a) -> Self {
        Self {
            words: Some(Box::new(words)),
            ..self
        }
    }

    fn bounds(&self) -> (f32, f32) {
        let (a, b) = (*self.range.start(), *self.range.end());
        (a.min(b), a.max(b))
    }

    fn settle(&self, v: f32) -> f32 {
        let (lo, hi) = self.bounds();
        let v = match self.step.filter(|s| s.is_finite() && *s > 0.0) {
            Some(s) => lo + ((v - lo) / s).round() * s,
            None => v,
        };
        v.clamp(lo, hi)
    }

    fn said(&self, v: f32) -> String {
        match &self.words {
            Some(f) => f(v),
            None => format!("{v:.0}"),
        }
    }

    fn natural(&self, room: f32) -> Vec2 {
        let length = self.length.unwrap_or(280.0);
        let length = if room.is_finite() {
            length.min(room.max(0.0))
        } else {
            length
        };
        vec2(length, HIGH)
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let (lo, hi) = self.bounds();
        let span = (hi - lo).max(f32::EPSILON);
        // The values, held in the range and in order.
        let (mut a, mut b) = (self.settle(*self.low), self.settle(*self.high));
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        let before = (*self.low, *self.high);
        let x_of = |v: f32| {
            let f = (v - lo) / span;
            if rtl {
                rect.right() - f * rect.width()
            } else {
                rect.left() + f * rect.width()
            }
        };
        let v_of = |x: f32| {
            let f = (x - rect.left()) / rect.width().max(1.0);
            lo + span * if rtl { 1.0 - f } else { f }
        };
        // The fill between the values, never shorter than both handles' room and kept inside the
        // bar; each handle 7 inside its end of the fill, and its 24-wide place inside the bar.
        let geometry = |a: f32, b: f32| {
            let (xa, xb) = (x_of(a), x_of(b));
            let room = rect.shrink2(vec2(FILL_IN, 0.0));
            let least = (2.0 * HANDLE_IN + HANDLE.x).min(room.width());
            let (mut left, mut right) = (xa.min(xb), xa.max(xb));
            if right - left < least {
                let mid = (left + right) / 2.0;
                left = mid - least / 2.0;
                right = mid + least / 2.0;
            }
            let shift = (room.left() - left).max(0.0) - (right - room.right()).max(0.0);
            let (left, right) = (left + shift, right + shift);
            let fill =
                Rect::from_x_y_ranges(left..=right, rect.top() + FILL_IN..=rect.bottom() - FILL_IN);
            let (low, high) = if rtl {
                (right - HANDLE_IN, left + HANDLE_IN)
            } else {
                (left + HANDLE_IN, right - HANDLE_IN)
            };
            (fill, [low, high])
        };
        let place = |x: f32| {
            let half = 12.0f32.min(rect.width() / 2.0);
            let c = x.clamp(rect.left() + half, rect.right() - half);
            Rect::from_center_size(pos2(c, rect.center().y), vec2(2.0 * half, HIGH))
        };
        // The bar takes the presses; the handles take the keyboard.
        let mut response = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
        let ids = [
            id.with(("photophore-range", 0)),
            id.with(("photophore-range", 1)),
        ];
        let key = id.with("photophore-range-held");
        let mut held: Held = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
        let down = response.is_pointer_button_down_on();
        if !down {
            held.which = None;
        }
        if down && let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
            if held.which.is_none() {
                let (_, at) = geometry(a, b);
                let on = (0..2).find(|&k| place(at[k]).contains(p));
                let (which, offset) = match on {
                    // A handle taken by itself keeps its value under the pointer.
                    Some(k) => (k, if k == 0 { a } else { b } - v_of(p.x)),
                    None => {
                        let v = v_of(p.x);
                        // The nearer one; past the high one it is the high one.
                        let k = if (v - a).abs() < (v - b).abs() || v < a {
                            0
                        } else {
                            1
                        };
                        (k, 0.0)
                    }
                };
                held = Held {
                    which: Some(which),
                    offset,
                };
            }
            let which = held.which.unwrap_or(0);
            ctx.memory_mut(|m| m.request_focus(ids[which]));
            let v = self.settle(v_of(p.x) + held.offset);
            if which == 0 {
                a = v.min(b);
            } else {
                b = v.max(a);
            }
        }
        // The keyboard, on the handle that has it.
        let focused = ids.iter().position(|i| ctx.memory(|m| m.has_focus(*i)));
        if let Some(k) = focused {
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    ids[k],
                    EventFilter {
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
            let turn = if rtl { -1.0 } else { 1.0 };
            let mut v = if k == 0 { a } else { b };
            ctx.input(|i| {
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
            let v = self.settle(v);
            if k == 0 {
                a = v.min(b);
            } else {
                b = v.max(a);
            }
        }
        *self.low = a;
        *self.high = b;
        if (*self.low, *self.high) != before {
            response.mark_changed();
        }
        ctx.data_mut(|d| d.insert_temp(key, held));

        let (fill, handles) = geometry(a, b);
        let names = [self.names.0, self.names.1];
        for k in 0..2 {
            let h = ui.interact(place(handles[k]), ids[k], Sense::focusable_noninteractive());
            let (name, v) = (names[k].to_owned(), if k == 0 { a } else { b });
            h.widget_info(|| WidgetInfo::slider(true, v as f64, name.clone()));
            ctx.accesskit_node_builder(ids[k], |n| {
                n.set_min_numeric_value(lo as f64);
                n.set_max_numeric_value(hi as f64);
            });
        }
        if !self.label.is_empty() {
            let label = self.label.to_owned();
            response.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, label.clone()));
        }

        if ui.is_rect_visible(rect) {
            hollow(ui, &look, rect, RADIUS, t.well);
            ui.painter().add(Shape::convex_polygon(
                outline(fill, FILL_RADIUS, look.softness),
                t.accent,
                Stroke::NONE,
            ));
            for (k, x) in handles.iter().enumerate() {
                let r = Rect::from_center_size(pos2(*x, rect.center().y), HANDLE);
                ui.painter().add(Shape::convex_polygon(
                    outline(r, 1.5, Softness::Round),
                    t.on_accent,
                    Stroke::NONE,
                ));
                // (The keyboard's ring; not while the pointer holds it.)
                if focused == Some(k) && held.which.is_none() {
                    let ring = r.expand2(vec2(5.0, 5.0));
                    ui.painter().add(Shape::closed_line(
                        outline(ring, 5.0, look.softness),
                        Stroke::new(2.0, ring_colour(&look)),
                    ));
                }
            }
            // The plate over the held handle (or the one with the keyboard).
            if let Some(k) = held.which.or(focused) {
                let words = self.said(if k == 0 { a } else { b });
                let line = set_line(&ctx, &words, &strong(13.0), t.bg, None);
                let plate = Rect::from_center_size(
                    pos2(handles[k], rect.top() - PLATE_UP),
                    vec2((line.width + 16.0).max(PLATE_WIDE), PLATE_HIGH),
                );
                let painter = ctx.layer_painter(LayerId::new(
                    Order::Tooltip,
                    id.with("photophore-range-plate"),
                ));
                painter.add(Shape::convex_polygon(
                    outline(plate, 8.0, look.softness),
                    t.text,
                    Stroke::NONE,
                ));
                let (x, y) = (
                    plate.center().x - line.width / 2.0,
                    plate.center().y - line.height / 2.0,
                );
                for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                    painter.galley(pos2(x + dx, y), galley.clone(), t.bg);
                }
            }
        }
        response
    }
}

impl Widget for RangeSlider<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = self.natural(ui.available_width());
        let (id, rect) = super::control::place(ui, size);
        self.draw(ui, id, rect)
    }
}

impl Piece for RangeSlider<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        self.natural(max.x)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
