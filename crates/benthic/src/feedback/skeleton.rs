//! The skeleton, as Wash: what waits for its content is drawn as blocks in a soft grey, and one
//! slow band of light crosses all of them together, from where reading starts.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget, pos2, vec2};

use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::{Softness, outline};
use crate::text::{TextStyle, install_fonts};

/// Half the band's width.
const HALF: f32 = 72.0;
/// The brightest the band gets.
const PEAK: f32 = 0.30;
/// A crossing of the window takes 1.6 s, then the band rests for 0.8 s.
const CYCLE: f64 = 2.4;
const CROSS: f64 = 1.6;
/// The last lines of a paragraph, as parts of its width.
const TAIL: [f32; 3] = [0.9, 0.75, 0.6];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Text(usize),
    Circle(f32),
    Block(f32),
}

/// A place that waits for its content: `ui.add(Skeleton::text(3))`, or a piece in a layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skeleton {
    kind: Kind,
    width: Option<f32>,
}

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Skeleton {
    /// Lines of text, each a Body row high; the last ones grow shorter.
    pub fn text(lines: usize) -> Self {
        Self {
            kind: Kind::Text(lines.max(1)),
            width: None,
        }
    }
    /// A round picture (an avatar) `size` points across.
    pub fn circle(size: f32) -> Self {
        Self {
            kind: Kind::Circle(size.max(0.0)),
            width: None,
        }
    }
    /// A block (a picture, a card) `height` points high, as wide as its room.
    pub fn block(height: f32) -> Self {
        Self {
            kind: Kind::Block(height.max(0.0)),
            width: None,
        }
    }
    /// Its own width, rather than all of its room.
    pub fn width(self, width: f32) -> Self {
        Self {
            width: Some(width.max(0.0)),
            ..self
        }
    }

    fn row(ui: &Ui) -> f32 {
        install_fonts(ui.ctx());
        ui.fonts_mut(|f| f.row_height(&TextStyle::Body.font_id()))
    }

    fn size(&self, ui: &Ui, room: f32) -> Vec2 {
        let room = if room.is_finite() {
            room.max(0.0)
        } else {
            240.0
        };
        let width = self.width.map_or(room, |w| w.min(room));
        match self.kind {
            Kind::Text(n) => vec2(width, n as f32 * Self::row(ui)),
            Kind::Circle(d) => Vec2::splat(d),
            Kind::Block(h) => vec2(width, h),
        }
    }

    /// Its blocks in `rect`, each with its corner radius and softness.
    fn blocks(&self, ui: &Ui, rect: Rect, rtl: bool) -> Vec<(Rect, f32, Option<Softness>)> {
        match self.kind {
            Kind::Circle(_) => {
                // (Given less room one way, it stays round: the most that fits, centred.)
                let d = rect.width().min(rect.height());
                let round = Rect::from_center_size(rect.center(), Vec2::splat(d));
                vec![(round, d / 2.0, Some(Softness::Round))]
            }
            Kind::Block(_) => vec![(rect, 14.0f32.min(rect.height() / 2.0), None)],
            Kind::Text(n) => {
                let row = Self::row(ui);
                let bar = (row * 0.5).round();
                (0..n)
                    .map(|k| {
                        let from_end = n - 1 - k;
                        let part = if from_end < TAIL.len() {
                            TAIL[TAIL.len() - 1 - from_end]
                        } else {
                            1.0
                        };
                        let w = rect.width() * part;
                        let left = if rtl { rect.right() - w } else { rect.left() };
                        let y = rect.top() + k as f32 * row + (row - bar) / 2.0;
                        (
                            Rect::from_min_size(pos2(left, y), vec2(w, bar)),
                            bar / 2.0,
                            None,
                        )
                    })
                    .collect()
            }
        }
    }

    fn paint(&self, ui: &Ui, rect: Rect) {
        if !ui.is_rect_visible(rect) {
            return;
        }
        let look = crate::look(ui);
        let t = &look.tokens;
        let grey = mix(t.surface, t.text, 0.08);
        let blocks = self.blocks(ui, rect, look.rtl);
        let mut outlines = Vec::with_capacity(blocks.len());
        for (r, radius, softness) in blocks {
            if r.width() < 0.5 || r.height() < 0.5 {
                continue;
            }
            let points = outline(r, radius, softness.unwrap_or(look.softness));
            ui.painter()
                .add(Shape::convex_polygon(points.clone(), grey, Stroke::NONE));
            outlines.push(points);
        }
        if look.reduced_motion {
            return;
        }
        // One band for the whole window, so every block is crossed at once.
        let span = ui.ctx().content_rect();
        let time = ui.input(|i| i.time);
        ui.ctx().request_repaint();
        let u = (time.rem_euclid(CYCLE) / CROSS) as f32;
        if u >= 1.0 {
            return;
        }
        let travelled = (span.width() + 2.0 * HALF) * smooth(u);
        let at = if look.rtl {
            span.right() + HALF - travelled
        } else {
            span.left() - HALF + travelled
        };
        for points in &outlines {
            band(ui, points, at);
        }
    }
}

/// Where a convex outline is, top and bottom, at `x`.
fn across(points: &[Pos2], x: f32) -> Option<(f32, f32)> {
    let mut range: Option<(f32, f32)> = None;
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let (lo, hi) = if a.x <= b.x { (*a, b) } else { (b, *a) };
        if x < lo.x || x > hi.x {
            continue;
        }
        let y = if hi.x - lo.x < 1e-4 {
            lo.y
        } else {
            lo.y + (hi.y - lo.y) * (x - lo.x) / (hi.x - lo.x)
        };
        range = Some(range.map_or((y, y), |(t, b)| (t.min(y), b.max(y))));
    }
    range
}

/// The band of light centred at `at`, laid over one block inside its edge.
fn band(ui: &Ui, points: &[Pos2], at: f32) {
    let (left, right, top, bottom) = points.iter().fold(
        (
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ),
        |(l, r, t, b), p| (l.min(p.x), r.max(p.x), t.min(p.y), b.max(p.y)),
    );
    let half_height = ((bottom - top) * 0.5).max(1.0);
    let (from, to) = (left + 0.5, right - 0.5);
    let (start, end) = ((at - HALF).max(from), (at + HALF).min(to));
    if end - start < 1.0 {
        return;
    }
    let columns = 17;
    let mut xs: Vec<f32> = (0..columns)
        .map(|i| at - HALF + 2.0 * HALF * i as f32 / (columns - 1) as f32)
        .filter(|x| *x > start && *x < end)
        .collect();
    xs.insert(0, start);
    xs.push(end);
    let mut mesh = Mesh::default();
    for x in xs {
        let Some((top, bottom)) = across(points, x) else {
            continue;
        };
        let (top, bottom) = (top + 0.5, bottom - 0.5);
        if bottom <= top {
            continue;
        }
        let f = (x - (at - HALF)) / (2.0 * HALF);
        // (Dimmed toward both ends of the block, as the Soft sheen is, so it never cuts off.)
        let edge = smooth((x - from).min(to - x) / half_height);
        let alpha = PEAK * (std::f32::consts::PI * f).sin().powi(2) * edge;
        let colour = Color32::WHITE.gamma_multiply(alpha.clamp(0.0, 1.0));
        let base = mesh.vertices.len() as u32;
        for y in [top, bottom] {
            mesh.vertices.push(Vertex {
                pos: pos2(x, y),
                uv: WHITE_UV,
                color: colour,
            });
        }
        if base > 0 {
            mesh.add_triangle(base - 2, base - 1, base);
            mesh.add_triangle(base - 1, base, base + 1);
        }
    }
    if mesh.vertices.len() >= 4 {
        ui.painter().add(Shape::mesh(mesh));
    }
}

impl Widget for Skeleton {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.size(ui, ui.available_width());
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        self.paint(ui, rect);
        response
    }
}

impl Piece for Skeleton {
    fn measure(&mut self, ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        self.size(ui, max.x)
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        self.paint(ui, rect);
    }
}
