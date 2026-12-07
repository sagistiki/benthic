//! A label in the text scale.

use egui::{Align2, Color32, Response, Sense, Ui, Widget, WidgetInfo};

use super::runs::{measure, paint_text_as};
use super::style::{TextStyle, install_fonts};

/// A label in the text scale, in the theme's text colour unless told otherwise.
/// Publishes its text as its name.
#[derive(Clone, Copy)]
pub struct Text<'a> {
    text: &'a str,
    style: TextStyle,
    colour: Option<Color32>,
}

impl<'a> Text<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            style: TextStyle::Body,
            colour: None,
        }
    }

    pub fn style(self, style: TextStyle) -> Self {
        Self { style, ..self }
    }

    pub fn colour(self, colour: Color32) -> Self {
        Self {
            colour: Some(colour),
            ..self
        }
    }
}

impl Widget for Text<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        install_fonts(ui.ctx());
        let (size, from_right) = measure(ui.ctx(), self.text, self.style);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            let colour = self.colour.unwrap_or_else(|| crate::look(ui).tokens.text);
            // A line set from the right starts at the right.
            let (at, anchor) = if from_right {
                (rect.right_top(), Align2::RIGHT_TOP)
            } else {
                (rect.left_top(), Align2::LEFT_TOP)
            };
            paint_text_as(
                ui.painter(),
                at,
                anchor,
                self.text,
                self.style,
                colour,
                false,
            );
            // (What of it the clip leaves in sight: the rest is cut.)
            let seen = rect.intersect(ui.clip_rect());
            crate::record::push(
                ui.ctx(),
                crate::record::TextRecord {
                    rect,
                    ink: colour,
                    under: None,
                    size: self.style.size(),
                    strong: self.style.weight() >= 600,
                    cut: (rect.width() - seen.width().max(0.0)).max(0.0),
                    text: self.text.to_owned(),
                    inactive: false,
                    clip: ui.clip_rect(),
                },
            );
        }
        let text = self.text.to_owned();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, text.clone()));
        response
    }
}

impl crate::layout::Piece for Text<'_> {
    fn measure(&mut self, ui: &Ui, _id: egui::Id, max: egui::Vec2) -> egui::Vec2 {
        install_fonts(ui.ctx());
        let (size, _) = measure(ui.ctx(), self.text, self.style);
        egui::vec2(size.x.min(max.x.max(0.0)), size.y)
    }
    fn show(&mut self, ui: &mut Ui, _id: egui::Id, rect: egui::Rect) {
        // (Given more room than it needs, it stands on the side its own text is read from.)
        let (_, from_right) = measure(ui.ctx(), self.text, self.style);
        let layout = if from_right {
            egui::Layout::right_to_left(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Min)
        };
        let text = *self;
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(layout), |ui| {
            // (Squeezed, it is cut at its own edge, never drawn over the piece beside it.)
            ui.set_clip_rect(ui.clip_rect().intersect(rect));
            ui.add(text);
        });
    }
}
