//! The loading wheel: Bars, moving in a Wave. Four bars, one wave passing through them,
//! four times in four seconds.

use egui::{
    Color32, Id, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo,
    pos2, vec2,
};

use crate::layout::Piece;
use crate::shape::{Softness, outline};

/// Paints the bars in a box `size` high centred on `centre`, at `time` seconds.
/// With reduced motion they move at a quarter of the speed.
pub fn paint_loader(
    painter: &Painter,
    centre: Pos2,
    size: f32,
    colour: Color32,
    time: f64,
    reduced: bool,
) {
    if !size.is_finite() || size <= 0.0 || !centre.x.is_finite() || !centre.y.is_finite() {
        return;
    }
    let size = size.min(512.0);
    let time = if time.is_finite() {
        time.rem_euclid(4.0)
    } else {
        0.0
    } as f32;
    let speed = if reduced { 0.25 } else { 1.0 };
    let (w, step) = (size * 0.14, size * 0.245);
    for k in 0..4 {
        let wave = 0.5 + 0.5 * (std::f32::consts::TAU * (time * speed - k as f32 * 0.21)).sin();
        let h = (size * (0.3 + 0.7 * wave)).max(w);
        let x = centre.x + (k as f32 - 1.5) * step;
        let bar = Rect::from_center_size(pos2(x, centre.y), vec2(w, h));
        painter.add(Shape::convex_polygon(
            outline(bar, w / 2.0, Softness::Round),
            colour,
            Stroke::NONE,
        ));
    }
}

/// The loading wheel as a widget: `ui.add(Loader::new())`.
pub struct Loader<'a> {
    size: f32,
    colour: Option<Color32>,
    label: &'a str,
}

impl<'a> Loader<'a> {
    pub fn new() -> Self {
        Self {
            size: 20.0,
            colour: None,
            label: "Loading",
        }
    }
    pub fn size(self, size: f32) -> Self {
        Self {
            size: if size.is_finite() {
                size.clamp(0.0, 512.0)
            } else {
                20.0
            },
            ..self
        }
    }
    /// The accent unless told otherwise.
    pub fn colour(self, colour: Color32) -> Self {
        Self {
            colour: Some(colour),
            ..self
        }
    }
    /// What is loading, read by screen readers and agents.
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    fn paint(&self, ui: &Ui, rect: Rect) {
        let look = crate::look(ui);
        let colour = self.colour.unwrap_or(look.tokens.accent);
        paint_loader(
            ui.painter(),
            rect.center(),
            self.size,
            colour,
            ui.input(|i| i.time),
            look.reduced_motion,
        );
        ui.ctx().request_repaint();
    }
}

impl Default for Loader<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Loader<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect);
        }
        let label = self.label.to_owned();
        response.widget_info(|| {
            WidgetInfo::labeled(egui::Role::ProgressIndicator, true, label.clone())
        });
        response
    }
}

impl Piece for Loader<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        Vec2::splat(self.size)
    }
    fn show(&mut self, ui: &mut Ui, _id: Id, rect: Rect) {
        self.paint(ui, rect);
    }
}
