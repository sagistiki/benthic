//! The number field: the inspector's small Well (a letter before the number, the number at the
//! far end), and with `.stepper(true)` the stepper Sagi picked: Stack (small up and down chevrons
//! at the far end of the Well, behind a thin line), or Ends (minus and plus inside the Well, one
//! at each end; row 51). Numbers read left to right in any language.

use std::ops::RangeInclusive;

use egui::{
    Color32, EventFilter, FontFamily, FontId, Id, Key, Modifiers, Rect, Response, Sense, Stroke,
    Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use super::{install_fonts, set_line};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, surface};

/// `ui.add(NumberField::new(&mut x).label("X").range(0.0..=100.0))`; `changed()` when it changes.
pub struct NumberField<'a> {
    value: &'a mut f64,
    label: &'a str,
    range: RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    unit: &'a str,
    width: Option<f32>,
    stepper: bool,
    stepper_look: StepperLook,
    names: (&'a str, &'a str),
}

/// How the stepper looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperLook {
    /// Small up and down chevrons at the far end, behind a thin line (the default).
    #[default]
    Stack,
    /// Minus and plus inside the Well, one at each end.
    Ends,
}

/// What it keeps while it is being typed into or dragged.
#[derive(Clone, Default)]
struct Kept {
    buffer: Option<String>,
    drag: f32,
}

fn font(size: f32, strong: bool) -> FontId {
    FontId::new(
        size,
        FontFamily::Name(
            if strong {
                "photophore-620"
            } else {
                "photophore-400"
            }
            .into(),
        ),
    )
}

impl<'a> NumberField<'a> {
    pub fn new(value: &'a mut f64) -> Self {
        Self {
            value,
            label: "",
            range: f64::NEG_INFINITY..=f64::INFINITY,
            step: 1.0,
            decimals: 0,
            unit: "",
            width: None,
            stepper: false,
            stepper_look: StepperLook::Stack,
            names: ("Less", "More"),
        }
    }
    /// The small word inside it ("X"), and its name for screen readers.
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    pub fn range(self, range: RangeInclusive<f64>) -> Self {
        Self { range, ..self }
    }
    pub fn step(self, step: f64) -> Self {
        Self {
            step: step.abs().max(f64::MIN_POSITIVE),
            ..self
        }
    }
    pub fn decimals(self, decimals: usize) -> Self {
        Self { decimals, ..self }
    }
    /// Shown after the number ("px").
    pub fn unit(self, unit: &'a str) -> Self {
        Self { unit, ..self }
    }
    pub fn width(self, width: f32) -> Self {
        Self {
            width: Some(width),
            ..self
        }
    }
    /// A stepper inside it: up and down chevrons at the far end (Stack), unless
    /// `.stepper_look(StepperLook::Ends)`.
    pub fn stepper(self, stepper: bool) -> Self {
        Self { stepper, ..self }
    }
    /// Which stepper: `StepperLook::Stack` (the default) or `StepperLook::Ends`.
    pub fn stepper_look(self, stepper_look: StepperLook) -> Self {
        Self {
            stepper_look,
            ..self
        }
    }
    /// The names of the minus and plus buttons ("Less", "More" by default).
    pub fn step_names(self, less: &'a str, more: &'a str) -> Self {
        Self {
            names: (less, more),
            ..self
        }
    }

    fn size(&self) -> Vec2 {
        if self.stepper {
            // (Stack is 48 high, so each half takes 24 to the pointer.)
            let high = match self.stepper_look {
                StepperLook::Stack => 48.0,
                StepperLook::Ends => 44.0,
            };
            vec2(self.width.unwrap_or(170.0), high)
        } else {
            vec2(self.width.unwrap_or(110.0), 32.0)
        }
    }

    /// The places it shows and keeps: its decimals, or more when the step is finer.
    fn places(&self) -> usize {
        let finer = (0..=6)
            .find(|&d| {
                let s = self.step * 10f64.powi(d);
                (s - s.round()).abs() < 1e-9
            })
            .unwrap_or(6) as usize;
        self.decimals.max(finer)
    }

    fn hold(&self, v: f64) -> f64 {
        let p = 10f64.powi(self.places() as i32);
        let v = (v * p).round() / p;
        v.clamp(*self.range.start(), *self.range.end())
    }

    fn shown(&self, v: f64) -> String {
        let n = format!("{:.*}", self.places(), v);
        if self.unit.is_empty() {
            n
        } else {
            format!("{n} {}", self.unit)
        }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let key = id.with("photophore-number");
        let mut kept: Kept = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_default();
        let mut response = ui.interact(rect, id, Sense::click_and_drag());
        // (egui gives no focus on a click; a click puts it in, for typing.)
        if response.clicked() {
            response.request_focus();
        }
        let focused = response.has_focus();
        let before = *self.value;
        let mut value = before;
        if focused {
            // It keeps the arrows and Escape while it has the focus.
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    EventFilter {
                        tab: false,
                        horizontal_arrows: false,
                        vertical_arrows: true,
                        escape: true,
                    },
                )
            });
            let (up, down, shift) = ui.input_mut(|i| {
                let shift = i.modifiers.shift;
                let up = i.consume_key(Modifiers::SHIFT, Key::ArrowUp)
                    || i.consume_key(Modifiers::NONE, Key::ArrowUp);
                let down = i.consume_key(Modifiers::SHIFT, Key::ArrowDown)
                    || i.consume_key(Modifiers::NONE, Key::ArrowDown);
                (up, down, shift)
            });
            let by = if shift { self.step * 10.0 } else { self.step };
            if up {
                kept.buffer = None;
                value = self.hold(value + by);
            } else if down {
                kept.buffer = None;
                value = self.hold(value - by);
            }
            // Typing: digits, a point, a minus.
            let typed: String = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            for c in typed
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
            {
                kept.buffer.get_or_insert_with(String::new).push(c);
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace)) {
                kept.buffer
                    .get_or_insert_with(|| format!("{:.*}", self.places(), value))
                    .pop();
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                kept.buffer = None;
                ui.memory_mut(|m| m.surrender_focus(id));
            }
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                if let Some(b) = kept.buffer.take() {
                    value = self.parse(&b).unwrap_or(value);
                }
                ui.memory_mut(|m| m.surrender_focus(id));
            }
        } else if let Some(b) = kept.buffer.take() {
            // Leaving it commits what was typed.
            value = self.parse(&b).unwrap_or(value);
        }
        // A drag sideways: a step for every 4 points (the other way in Hebrew).
        if response.dragged() {
            let dx = response.drag_delta().x * if rtl { -1.0 } else { 1.0 };
            kept.drag += dx;
            let steps = (kept.drag / 4.0).trunc();
            if steps != 0.0 {
                kept.drag -= steps * 4.0;
                value = self.hold(value + steps as f64 * self.step);
            }
        } else {
            kept.drag = 0.0;
        }
        // The stepper's minus and plus.
        let (at_min, at_max) = (value <= *self.range.start(), value >= *self.range.end());
        if self.stepper {
            for (k, (icon, name, off, sign)) in [
                ("minus", self.names.0, at_min, -1.0),
                ("plus", self.names.1, at_max, 1.0),
            ]
            .into_iter()
            .enumerate()
            {
                let b = match self.stepper_look {
                    StepperLook::Ends => {
                        let x = if (k == 0) != rtl {
                            rect.left() + 22.0
                        } else {
                            rect.right() - 22.0
                        };
                        Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(30.0))
                    }
                    // The far end, behind the line: the upper half more, the lower half less.
                    StepperLook::Stack => {
                        let (a, z) = if rtl {
                            (rect.left(), rect.left() + 36.0)
                        } else {
                            (rect.right() - 36.0, rect.right())
                        };
                        let (top, bottom) = if k == 1 {
                            (rect.top(), rect.center().y)
                        } else {
                            (rect.center().y, rect.bottom())
                        };
                        Rect::from_x_y_ranges(a..=z, top..=bottom)
                    }
                };
                let resp = ui.interact(
                    b,
                    id.with(("photophore-step", k)),
                    if off { Sense::hover() } else { Sense::click() },
                );
                if resp.clicked() {
                    kept.buffer = None;
                    value = self.hold(value + sign * self.step);
                }
                let name = name.to_owned();
                resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, !off, name.clone()));
                // (Painted below, over the Well.)
                ui.ctx().data_mut(|d| {
                    d.insert_temp(
                        id.with(("photophore-step-rect", k)),
                        (b, off, resp.hovered()),
                    )
                });
                let _ = icon;
            }
        }
        if value != before && value.is_finite() {
            *self.value = value;
            response.mark_changed();
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, kept.clone()));

        // Drawing.
        if ui.is_rect_visible(rect) {
            let radius = rect.height() * 0.30;
            surface(ui, &look, rect, radius, Role::Well, 0.0);
            if focused {
                let edge = mix(t.accent, mix(t.accent, Color32::WHITE, 0.28), look.night);
                ui.painter().add(egui::Shape::closed_line(
                    outline(rect.shrink(0.75), radius - 0.75, look.softness),
                    Stroke::new(1.5, edge),
                ));
            }
            let words = kept
                .buffer
                .clone()
                .unwrap_or_else(|| self.shown(*self.value));
            let size = if self.stepper { 14.0 } else { 13.0 };
            let line = set_line(ui.ctx(), &words, &font(size, false), t.text, Some(false));
            let top = rect.center().y - line.height / 2.0;
            let stack = self.stepper && self.stepper_look == StepperLook::Stack;
            let x = if stack {
                if rtl {
                    rect.right() - 14.0 - line.width
                } else {
                    rect.left() + 14.0
                }
            } else if self.stepper {
                rect.center().x - line.width / 2.0
            } else if rtl {
                rect.left() + 10.0
            } else {
                rect.right() - 10.0 - line.width
            };
            for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                ui.painter()
                    .galley(pos2(x + dx, top), galley.clone(), t.text);
            }
            crate::record::line(
                ui.ctx(),
                pos2(x, top),
                &line,
                t.text,
                Some(t.well),
                size,
                false,
                line.width,
            );
            if kept.buffer.is_some() {
                let cx = x + line.width + 1.5;
                ui.painter().line_segment(
                    [
                        pos2(cx, rect.center().y - 8.0),
                        pos2(cx, rect.center().y + 8.0),
                    ],
                    Stroke::new(1.5, t.accent),
                );
            }
            if !self.stepper && !self.label.is_empty() {
                // (By day `muted` on the Well reads 4.41:1; a touch deeper, it reads 4.5.)
                let faint = mix(t.muted, t.text, 0.15 * (1.0 - look.night));
                let l = set_line(ui.ctx(), self.label, &font(12.0, true), faint, None);
                let lx = if rtl {
                    rect.right() - 10.0 - l.width
                } else {
                    rect.left() + 10.0
                };
                let ltop = rect.center().y - l.height / 2.0;
                for (dx, galley) in l.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                    ui.painter()
                        .galley(pos2(lx + dx, ltop), galley.clone(), faint);
                }
                crate::record::line(
                    ui.ctx(),
                    pos2(lx, ltop),
                    &l,
                    faint,
                    Some(t.well),
                    12.0,
                    true,
                    l.width,
                );
            }
            if stack {
                let lx = if rtl {
                    rect.left() + 36.0
                } else {
                    rect.right() - 36.0
                };
                ui.painter().line_segment(
                    [pos2(lx, rect.top() + 8.0), pos2(lx, rect.bottom() - 8.0)],
                    Stroke::new(1.0, t.line),
                );
                let cx = if rtl {
                    rect.left() + 18.0
                } else {
                    rect.right() - 18.0
                };
                for (k, (icon, dy)) in [("chevron-down", 9.0), ("chevron-up", -9.0)]
                    .into_iter()
                    .enumerate()
                {
                    if let Some((_, off, hover)) = ui.ctx().data(|d| {
                        d.get_temp::<(Rect, bool, bool)>(id.with(("photophore-step-rect", k)))
                    }) {
                        let ink = if off {
                            mix(t.muted, t.well, 0.5)
                        } else if hover {
                            t.text
                        } else {
                            t.muted
                        };
                        Icon::new(icon).paint_on(
                            ui.painter(),
                            Rect::from_center_size(
                                pos2(cx, rect.center().y + dy),
                                Vec2::splat(13.0),
                            ),
                            ink,
                            false,
                        );
                    }
                }
            } else if self.stepper {
                for (k, icon) in ["minus", "plus"].into_iter().enumerate() {
                    if let Some((b, off, hover)) = ui.ctx().data(|d| {
                        d.get_temp::<(Rect, bool, bool)>(id.with(("photophore-step-rect", k)))
                    }) {
                        let fill = mix(t.well, t.text, if hover && !off { 0.13 } else { 0.08 });
                        ui.painter().add(egui::Shape::convex_polygon(
                            outline(b, 9.0, look.softness),
                            fill,
                            Stroke::NONE,
                        ));
                        let ink = if off {
                            mix(t.muted, t.well, 0.5)
                        } else {
                            t.text
                        };
                        Icon::new(icon).paint_on(
                            ui.painter(),
                            Rect::from_center_size(b.center(), Vec2::splat(16.0)),
                            ink,
                            false,
                        );
                    }
                }
            }
        }
        let (label, v) = (self.label.to_owned(), *self.value);
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::SpinButton, true, label.clone());
            info.value = Some(v);
            info
        });
        response
    }

    /// What was typed, as a number in range; nothing for text that is not a number.
    fn parse(&self, typed: &str) -> Option<f64> {
        let v: f64 = typed.trim().parse().ok()?;
        v.is_finite().then(|| self.hold(v))
    }
}

impl Widget for NumberField<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let (id, rect) = crate::widgets::place(ui, self.size());
        self.draw(ui, id, rect)
    }
}

impl Piece for NumberField<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let s = self.size();
        vec2(s.x.min(max.x.max(0.0)), s.y)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
