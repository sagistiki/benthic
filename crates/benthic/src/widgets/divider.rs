//! Divider: a hairline in the line colour, at 70 % by default, inset from the scale.

use egui::{Id, Rect, Response, Sense, Stroke, Ui, Vec2, Widget, pos2, vec2};

use crate::layout::{Piece, Space};

/// A line between things: `ui.add(Divider::new())`, or upright with `Divider::vertical()`.
pub struct Divider {
    vertical: bool,
    inset: Space,
    strength: f32,
}

impl Divider {
    pub fn new() -> Self {
        Self {
            vertical: false,
            inset: Space::None,
            strength: 0.7,
        }
    }
    pub fn vertical() -> Self {
        Self {
            vertical: true,
            ..Self::new()
        }
    }
    /// Room left at each end.
    pub fn inset(self, inset: Space) -> Self {
        Self { inset, ..self }
    }
    /// How strong the line is: 0.7 inside cards and lists, 0.8 between groups, 1.0 at a column's edge.
    pub fn strength(self, strength: f32) -> Self {
        Self {
            strength: strength.clamp(0.0, 1.0),
            ..self
        }
    }
    fn paint(&self, ui: &Ui, rect: Rect) {
        let look = crate::look(ui);
        let colour = look.tokens.line.gamma_multiply(self.strength);
        let inset = self.inset.points();
        let stroke = Stroke::new(1.0, colour);
        if self.vertical {
            let x = rect.center().x;
            ui.painter().line_segment(
                [pos2(x, rect.top() + inset), pos2(x, rect.bottom() - inset)],
                stroke,
            );
        } else {
            let y = rect.center().y;
            ui.painter().line_segment(
                [pos2(rect.left() + inset, y), pos2(rect.right() - inset, y)],
                stroke,
            );
        }
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Divider {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = if self.vertical {
            vec2(1.0, 20.0)
        } else {
            vec2(ui.available_width().max(0.0), 1.0)
        };
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect);
        }
        response
    }
}

impl Piece for Divider {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let room = |v: f32, fallback: f32| if v.is_finite() { v.max(0.0) } else { fallback };
        if self.vertical {
            vec2(1.0, room(max.y, 20.0))
        } else {
            vec2(room(max.x, 0.0), 1.0)
        }
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        self.paint(ui, rect);
    }
}
