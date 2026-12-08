//! Stacks: children drawn one over the other.

use egui::{Id, Rect, Response, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use super::piece::{Align, Piece, SHADOW_ROOM, sane};
use super::space::Space;

/// Children drawn one over the other, in the order added. As big as its biggest
/// child, and its padding; each child placed by the stack's alignment.
pub struct Stack<'a> {
    children: Vec<Box<dyn Piece + 'a>>,
    align: (Align, Align),
    padding: Space,
}

impl<'a> Stack<'a> {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            align: (Align::Start, Align::Start),
            padding: Space::None,
        }
    }
    /// Across and down. `Start` across is the right when the interface reads from the right.
    pub fn align(mut self, across: Align, down: Align) -> Self {
        self.align = (across, down);
        self
    }
    pub fn padding(mut self, padding: Space) -> Self {
        self.padding = padding;
        self
    }
    // (`add` as egui's `ui.add`: a builder step, not the `+` operator.)
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, piece: impl Piece + 'a) -> Self {
        self.children.push(Box::new(piece));
        self
    }
    /// In a plain egui layout: takes the available width and the height it needs, and draws.
    pub fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.next_auto_id();
        let width = ui.available_width();
        let width = if width.is_finite() {
            width.max(0.0)
        } else {
            0.0
        };
        let size = Piece::measure(&mut self, ui, id, vec2(width, f32::INFINITY));
        let (rect, response) = ui.allocate_exact_size(vec2(width, size.y), Sense::hover());
        if ui.is_rect_visible(rect) {
            Piece::show(&mut self, ui, id, rect);
        }
        response
    }
}

impl Default for Stack<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Where a child of `size` stands in `room` along one axis.
fn place(align: Align, room: f32, size: f32) -> (f32, f32) {
    let size = size.min(room).max(0.0);
    match align {
        Align::Start => (0.0, size),
        Align::Center => ((room - size) / 2.0, size),
        Align::End => (room - size, size),
        Align::Stretch => (0.0, room),
    }
}

impl Piece for Stack<'_> {
    fn measure(&mut self, ui: &Ui, id: Id, max: Vec2) -> Vec2 {
        let pad = self.padding.points();
        let inner = vec2((max.x - 2.0 * pad).max(0.0), (max.y - 2.0 * pad).max(0.0));
        let biggest = self
            .children
            .iter_mut()
            .enumerate()
            .map(|(i, c)| sane(c.measure(ui, id.with(i), inner)))
            .fold(Vec2::ZERO, |a, b| a.max(b));
        sane(biggest + Vec2::splat(2.0 * pad))
    }

    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let finite = [rect.min.x, rect.min.y, rect.max.x, rect.max.y]
            .iter()
            .all(|v| v.is_finite());
        if !finite {
            return;
        }
        let inner = rect.shrink(self.padding.points());
        let room = sane(inner.size());
        let rtl = crate::look(ui).rtl;
        let clip = ui.clip_rect().intersect(rect.expand(SHADOW_ROOM));
        let exact = ui.clip_rect().intersect(rect);
        for (i, child) in self.children.iter_mut().enumerate() {
            let size = sane(child.measure(ui, id.with(i), room));
            let (x, w) = place(self.align.0, room.x, size.x);
            let (y, h) = place(self.align.1, room.y, size.y);
            let x = if rtl { room.x - x - w } else { x };
            let r = Rect::from_min_size(pos2(inner.left() + x, inner.top() + y), vec2(w, h));
            let mut child_ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt(i));
            child_ui.set_clip_rect(if rect.expand(0.5).contains_rect(r) {
                clip
            } else {
                exact
            });
            child.show(&mut child_ui, id.with(i), r);
        }
    }
}
