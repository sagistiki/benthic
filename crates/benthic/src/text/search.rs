//! The search field: the sidebar's small Well, a search mark at its start, a clear mark at its
//! end while it holds text; Escape clears it. Built on `TextField`, so it reads from the right
//! where the text does.

use egui::{Id, Rect, Response, Ui, Vec2, Widget};

use super::TextField;
use crate::layout::Piece;

/// `ui.add(SearchField::new(&mut query).hint("Search"))`; `changed()` when the query changes.
pub struct SearchField<'a> {
    query: &'a mut String,
    hint: &'a str,
    label: &'a str,
    width: f32,
}

impl<'a> SearchField<'a> {
    pub fn new(query: &'a mut String) -> Self {
        Self {
            query,
            hint: "",
            label: "",
            width: 240.0,
        }
    }
    pub fn hint(self, hint: &'a str) -> Self {
        Self { hint, ..self }
    }
    /// Its name for screen readers (the hint, if not given).
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    pub fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    fn field(&mut self) -> TextField<'_> {
        let name = if self.label.is_empty() {
            self.hint
        } else {
            self.label
        };
        TextField::singleline(&mut *self.query)
            .height(34.0)
            .leading_icon("search")
            .clearable(true)
            .hint_text(self.hint)
            .label(name)
            .style(super::TextStyle::Label)
            .desired_width(self.width)
    }
}

impl Widget for SearchField<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        ui.add(self.field())
    }
}

impl Piece for SearchField<'_> {
    fn measure(&mut self, ui: &Ui, id: Id, max: Vec2) -> Vec2 {
        self.field().measure(ui, id, max)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        self.field().show(ui, id, rect);
    }
}
