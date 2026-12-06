//! egui widgets inside a Photophore layout.

use egui::{Id, Rect, Ui, UiBuilder, Vec2, vec2};

use super::piece::{Piece, sane};

/// An egui widget (or several) inside a Photophore container. It is measured by the
/// size it took last frame; when that changes, the frame is thrown away and drawn again.
pub struct Egui<'a> {
    add: Option<Add<'a>>,
}

/// What an `Egui` piece draws.
type Add<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

impl<'a> Egui<'a> {
    pub fn new(add: impl FnOnce(&mut Ui) + 'a) -> Self {
        Self {
            add: Some(Box::new(add)),
        }
    }
}

/// The last two sizes a widget took: a widget that flips between two sizes is not
/// thrown away over and over.
#[derive(Clone, Copy, Default)]
struct Sizes {
    last: Option<Vec2>,
    before: Option<Vec2>,
}

fn sizes_id(id: Id) -> Id {
    id.with("photophore-egui-size")
}

impl Piece for Egui<'_> {
    fn measure(&mut self, ui: &Ui, id: Id, max: Vec2) -> Vec2 {
        let sizes: Sizes = ui
            .ctx()
            .data(|d| d.get_temp(sizes_id(id)))
            .unwrap_or_default();
        let size = sizes.last.unwrap_or(vec2(max.x.min(120.0), 24.0));
        sane(vec2(size.x.min(max.x), size.y))
    }

    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let Some(add) = self.add.take() else {
            return;
        };
        let mut child = ui.new_child(UiBuilder::new().scope_id(id).max_rect(rect));
        // (Plain egui content that does not fit is cut at its own edge, not over its neighbour.)
        child.set_clip_rect(ui.clip_rect().intersect(rect));
        add(&mut child);
        let size = child.min_rect().size();
        let near = |a: Option<Vec2>| a.is_some_and(|a| (a - size).length() <= 0.5);
        let mut sizes: Sizes = ui
            .ctx()
            .data(|d| d.get_temp(sizes_id(id)))
            .unwrap_or_default();
        if near(sizes.last) {
            return;
        }
        // (A size seen the frame before last is a widget flipping: it is taken, not thrown away again.)
        if !near(sizes.before) {
            ui.ctx()
                .request_discard("photophore: a widget changed size");
        }
        sizes = Sizes {
            last: Some(size),
            before: sizes.last,
        };
        ui.ctx().data_mut(|d| d.insert_temp(sizes_id(id), sizes));
    }
}
