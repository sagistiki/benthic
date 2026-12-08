//! Progress bars: six, each for its own case, in the way of the Bar slider (a hollow that fills).
//! Fill and Tall for a known amount; Sweep for no known end; Shimmer for a known amount that is
//! still working; Steps for a known number of steps; Ring where there is no room for a bar.

use egui::{
    Color32, Id, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use super::sheen::sheen;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::{Softness, outline};
use crate::text::{install_fonts, set_line};
use crate::theme::Look;
use crate::widgets::hollow;

/// Which bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProgressKind {
    Fill,
    Tall,
    Sweep,
    Shimmer,
    /// A known number of steps.
    Steps(u32),
    Ring,
}

/// A progress bar: `ui.add(Progress::fill(0.62).label("Uploading").detail("62%"))`.
pub struct Progress<'a> {
    kind: ProgressKind,
    value: f32,
    label: Option<&'a str>,
    detail: Option<&'a str>,
    width: Option<f32>,
}

const THIN: f32 = 8.0;
const TALL: f32 = 22.0;
const RING: f32 = 46.0;

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl<'a> Progress<'a> {
    fn of(kind: ProgressKind, value: f32) -> Self {
        let value = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else if value == f32::INFINITY {
            1.0
        } else {
            0.0
        };
        Self {
            kind,
            value,
            label: None,
            detail: None,
            width: None,
        }
    }
    /// A thin hollow that fills: a known amount.
    pub fn fill(value: f32) -> Self {
        Self::of(ProgressKind::Fill, value)
    }
    /// The Bar slider's own shape, filling.
    pub fn tall(value: f32) -> Self {
        Self::of(ProgressKind::Tall, value)
    }
    /// No known end: a piece crossing the hollow again and again.
    pub fn sweep() -> Self {
        Self::of(ProgressKind::Sweep, 0.0)
    }
    /// A known amount that is still working: the Soft sheen crossing the fill.
    pub fn shimmer(value: f32) -> Self {
        Self::of(ProgressKind::Shimmer, value)
    }
    /// `done` of `of` steps.
    pub fn steps(done: u32, of: u32) -> Self {
        // (The amount is the real one; how many cells are drawn is decided when painting.)
        let of = of.max(1);
        Self::of(ProgressKind::Steps(of), done.min(of) as f32 / of as f32)
    }
    /// A ring that knows how far it is, where there is no room for a bar.
    pub fn ring(value: f32) -> Self {
        Self::of(ProgressKind::Ring, value)
    }
    /// What is going on, at the line's start.
    pub fn label(self, label: &'a str) -> Self {
        Self {
            label: Some(label),
            ..self
        }
    }
    /// How far, at the line's far end ("62%", "Step 2 of 5").
    pub fn detail(self, detail: &'a str) -> Self {
        Self {
            detail: Some(detail),
            ..self
        }
    }
    pub fn width(self, width: f32) -> Self {
        Self {
            width: Some(width),
            ..self
        }
    }

    fn has_words(&self) -> bool {
        self.label.is_some() || self.detail.is_some()
    }

    fn height(&self) -> f32 {
        match self.kind {
            ProgressKind::Ring => RING,
            ProgressKind::Tall | ProgressKind::Shimmer => {
                TALL + if self.has_words() { 24.0 } else { 0.0 }
            }
            _ => THIN + if self.has_words() { 30.0 } else { 0.0 },
        }
    }

    fn natural(&self, room: f32) -> Vec2 {
        let room = if room.is_finite() {
            room.max(0.0)
        } else {
            240.0
        };
        let w = self
            .width
            .filter(|w| w.is_finite())
            .map_or(room, |w| w.max(0.0).min(room.max(w.min(room))));
        vec2(w.min(room), self.height())
    }

    fn paint(&self, ui: &Ui, rect: Rect) {
        let look = crate::look(ui);
        let t = &look.tokens;
        let time = ui.input(|i| i.time);
        let time = if time.is_finite() { time } else { 0.0 };
        install_fonts(ui.ctx());
        let strong = crate::text::TextStyle::Label.font_id();
        let words = |at: Rect, left: Option<&str>, right: Option<&str>, top: f32| {
            let font = egui::FontId::new(12.5, strong.family.clone());
            let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(at));
            let (start, end) = if look.rtl {
                (at.right(), at.left())
            } else {
                (at.left(), at.right())
            };
            for (text, colour, from_start) in [(left, t.text, true), (right, t.muted, false)] {
                let Some(text) = text else { continue };
                let line = set_line(ui.ctx(), text, &font, colour, None);
                let edge = if from_start { start } else { end };
                // (The start of the line is at the start side; the far end's text ends at the far edge.)
                let x = if from_start != look.rtl {
                    edge
                } else {
                    edge - line.width
                };
                for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                    painter.galley(pos2(x + dx, top), galley.clone(), colour);
                }
                crate::record::line(
                    ui.ctx(),
                    pos2(x, top),
                    &line,
                    colour,
                    None,
                    12.5,
                    true,
                    at.width(),
                );
            }
        };
        match self.kind {
            ProgressKind::Ring => {
                let c = if look.rtl {
                    pos2(rect.right() - 24.0, rect.top() + 23.0)
                } else {
                    pos2(rect.left() + 24.0, rect.top() + 23.0)
                };
                let faint = mix(t.line, t.muted, 0.3 + 0.2 * look.night);
                ui.painter()
                    .circle_stroke(c, 20.0, Stroke::new(6.0, t.well));
                ui.painter().circle_stroke(c, 23.0, Stroke::new(1.0, faint));
                ui.painter().circle_stroke(c, 17.0, Stroke::new(1.0, faint));
                if self.value > 0.01 {
                    let colour = mix(t.accent, mix(t.accent, Color32::WHITE, 0.18), look.night);
                    let steps = (64.0 * self.value).ceil().max(2.0) as usize;
                    let points: Vec<_> = (0..=steps)
                        .map(|i| {
                            let a =
                                (-90.0 + 360.0 * self.value * i as f32 / steps as f32).to_radians();
                            pos2(c.x + 20.0 * a.cos(), c.y + 20.0 * a.sin())
                        })
                        .collect();
                    for end in [points[0], points[points.len() - 1]] {
                        ui.painter().circle_filled(end, 2.0, colour);
                    }
                    ui.painter()
                        .add(Shape::line(points, Stroke::new(4.0, colour)));
                }
                let number = format!("{:.0}", self.value * 100.0);
                let line = set_line(
                    ui.ctx(),
                    &number,
                    &egui::FontId::new(11.5, strong.family.clone()),
                    t.text,
                    None,
                );
                for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                    ui.painter().galley(
                        pos2(c.x - line.width / 2.0 + dx, c.y - line.height / 2.0),
                        galley.clone(),
                        t.text,
                    );
                }
                let side = if look.rtl {
                    Rect::from_min_max(rect.min, pos2(rect.right() - 62.0, rect.bottom()))
                } else {
                    Rect::from_min_max(pos2(rect.left() + 62.0, rect.top()), rect.max)
                };
                // The ring's words stand one over the other beside it.
                words(side, self.label, None, rect.top() + 8.0);
                if let Some(detail) = self.detail {
                    let font = crate::text::TextStyle::Body.font_id();
                    let line = set_line(
                        ui.ctx(),
                        detail,
                        &egui::FontId::new(11.5, font.family),
                        t.muted,
                        None,
                    );
                    let x = if look.rtl {
                        side.right() - line.width
                    } else {
                        side.left()
                    };
                    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(side));
                    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                        painter.galley(pos2(x + dx, rect.top() + 27.0), galley.clone(), t.muted);
                    }
                }
            }
            _ => {
                if self.has_words() {
                    words(rect, self.label, self.detail, rect.top());
                }
                let tall = matches!(self.kind, ProgressKind::Tall | ProgressKind::Shimmer);
                let h = if tall { TALL } else { THIN };
                let bar = Rect::from_min_size(
                    pos2(rect.left(), rect.bottom() - h),
                    vec2(rect.width(), h),
                );
                match self.kind {
                    ProgressKind::Steps(n) => {
                        let n = n.max(1);
                        let gap = 6.0;
                        let w = (bar.width() - gap * (n - 1) as f32) / n as f32;
                        // (Too many steps for cells of their own: the bar fills as one.)
                        if w < 6.0 {
                            track(ui, &look, bar, 0.0, self.value, false);
                            return;
                        }
                        let done = (self.value * n as f32).round() as u32;
                        for i in 0..n {
                            let slot = if look.rtl { n - 1 - i } else { i };
                            let cell = Rect::from_min_size(
                                pos2(bar.left() + slot as f32 * (w + gap), bar.top()),
                                vec2(w, h),
                            );
                            track(
                                ui,
                                &look,
                                cell,
                                0.0,
                                if i < done { 1.0 } else { 0.0 },
                                false,
                            );
                        }
                    }
                    ProgressKind::Sweep => {
                        let reduced = crate::theme(ui.ctx()).reduced_motion;
                        if reduced {
                            // (Without travel: the whole hollow breathes.)
                            let glow =
                                0.35 + 0.25 * (std::f64::consts::TAU * time / 2.4).sin() as f32;
                            track(ui, &look, bar, 0.0, 1.0, false);
                            ui.painter().add(Shape::convex_polygon(
                                outline(bar, h / 2.0, Softness::Round),
                                t.well.gamma_multiply(1.0 - glow),
                                Stroke::NONE,
                            ));
                        } else {
                            let u = ((time * 3.0 / 4.0).rem_euclid(1.0)) as f32;
                            let at = -0.35 + 1.35 * ease(u);
                            track(ui, &look, bar, at.max(0.0), (at + 0.35).min(1.0), false);
                        }
                        ui.ctx().request_repaint();
                    }
                    _ => {
                        track(ui, &look, bar, 0.0, self.value, tall);
                        if self.kind == ProgressKind::Shimmer && self.value > 0.0 {
                            let inner = bar.shrink(3.0);
                            let len = (inner.width() * self.value).max(inner.height());
                            let over = if look.rtl {
                                Rect::from_min_max(
                                    pos2(inner.right() - len, inner.top()),
                                    inner.max,
                                )
                            } else {
                                Rect::from_min_size(inner.min, vec2(len, inner.height()))
                            };
                            sheen(
                                ui.painter(),
                                over,
                                time,
                                crate::theme(ui.ctx()).reduced_motion,
                            );
                            ui.ctx().request_repaint();
                        }
                    }
                }
            }
        }
    }
}

/// A hollow and its fill from `from` to `to` (0..1, from the reading start).
fn track(ui: &Ui, look: &Look, rect: Rect, from: f32, to: f32, tall: bool) {
    let t = &look.tokens;
    let radius = if tall {
        rect.height() * 0.32
    } else {
        rect.height() / 2.0
    };
    let shaped = Look {
        softness: if tall { look.softness } else { Softness::Round },
        ..*look
    };
    hollow(ui, &shaped, rect, radius, t.well);
    let inner = if tall { rect.shrink(3.0) } else { rect };
    let (from, to) = (from.clamp(0.0, 1.0), to.clamp(0.0, 1.0));
    let (a, b) = (inner.width() * from, inner.width() * to);
    if b - a <= inner.height() * 0.6 {
        return;
    }
    let b = b.max(a + inner.height()).min(inner.width());
    let fill = if look.rtl {
        Rect::from_min_max(
            pos2(inner.right() - b, inner.top()),
            pos2(inner.right() - a, inner.bottom()),
        )
    } else {
        Rect::from_min_max(
            pos2(inner.left() + a, inner.top()),
            pos2(inner.left() + b, inner.bottom()),
        )
    };
    let fill_radius = if tall {
        fill.height() * 0.32
    } else {
        fill.height() / 2.0
    };
    ui.painter().add(Shape::convex_polygon(
        outline(fill, fill_radius, shaped.softness),
        t.accent,
        Stroke::NONE,
    ));
}

impl Widget for Progress<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.natural(ui.available_width());
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect);
        }
        let (label, value) = (
            self.label.unwrap_or("Progress").to_owned(),
            (!matches!(self.kind, ProgressKind::Sweep)).then_some(self.value as f64),
        );
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::ProgressIndicator, true, label.clone());
            info.value = value;
            info
        });
        response
    }
}

impl Piece for Progress<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        self.natural(max.x)
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        self.paint(ui, rect);
    }
}
