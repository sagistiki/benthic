//! `Surface`: a plate of the theme holding one piece, with padding.

use egui::{Id, Rect, Response, Sense, Ui, UiBuilder, Vec2, Widget, vec2};

use crate::layout::{Piece, Space};
use crate::surface::{Role, surface};

/// A plate of a role, in the theme's finish, holding one piece:
/// `Surface::new(Role::Raised).padding(Space::S16).add(..)`.
pub struct Surface<'a> {
    role: Role,
    lift: f32,
    radius: f32,
    padding: Space,
    child: Option<Box<dyn Piece + 'a>>,
}

impl<'a> Surface<'a> {
    /// A card: radius 20, resting a little above the page (lift 0.3).
    pub fn new(role: Role) -> Self {
        Self {
            role,
            lift: 0.3,
            radius: 20.0,
            padding: Space::S16,
            child: None,
        }
    }
    pub fn lift(self, lift: f32) -> Self {
        Self { lift, ..self }
    }
    pub fn radius(self, radius: f32) -> Self {
        Self { radius, ..self }
    }
    pub fn padding(self, padding: Space) -> Self {
        Self { padding, ..self }
    }
    // (`add` as egui's `ui.add`: a builder step, not the `+` operator.)
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, piece: impl Piece + 'a) -> Self {
        self.child = Some(Box::new(piece));
        self
    }
}

impl Piece for Surface<'_> {
    fn measure(&mut self, ui: &Ui, id: Id, max: Vec2) -> Vec2 {
        let pad = self.padding.points();
        let inner = vec2((max.x - 2.0 * pad).max(0.0), (max.y - 2.0 * pad).max(0.0));
        let child = self.child.as_mut().map_or(Vec2::ZERO, |c| {
            crate::layout::sane_size(c.measure(ui, id.with(0), inner))
        });
        child + Vec2::splat(2.0 * pad)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let finite = [rect.min.x, rect.min.y, rect.max.x, rect.max.y]
            .iter()
            .all(|v| v.is_finite());
        if !finite {
            return;
        }
        let look = crate::look(ui);
        surface(ui, &look, rect, self.radius, self.role, self.lift);
        if let Some(child) = self.child.as_mut() {
            let inner = rect.shrink(self.padding.points());
            let mut child_ui = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(0));
            child_ui.set_clip_rect(
                ui.clip_rect()
                    .intersect(rect.expand(crate::layout::SHADOW_ROOM)),
            );
            child.show(&mut child_ui, id.with(0), inner);
        }
    }
}

impl Widget for Surface<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let id = ui.next_auto_id();
        let size = self.measure(ui, id, vec2(ui.available_width(), f32::INFINITY));
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            self.show(ui, id, rect);
        }
        response
    }
}
