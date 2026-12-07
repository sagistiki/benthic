//! The empty state (the board "What follows", row 39): what would be here, and the one thing
//! to do about it, on a raised card.

use egui::{Color32, Rect, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use crate::palette::mix;
use crate::surface::{Role, surface};
use crate::text::paint_line_in;
use crate::widgets::{Button, ControlSize};

/// `if EmptyState::new("layers", "No shows yet").detail("…").action("New show", "plus").show(ui) { .. }`.
pub struct EmptyState<'a> {
    icon: &'a str,
    title: &'a str,
    detail: Option<&'a str>,
    action: Option<(&'a str, &'a str)>,
    card: bool,
    ground: Option<egui::Color32>,
}

impl<'a> EmptyState<'a> {
    pub fn new(icon: &'a str, title: &'a str) -> Self {
        Self {
            icon,
            title,
            detail: None,
            action: None,
            card: true,
            ground: None,
        }
    }
    /// One line on what would be here.
    pub fn detail(self, detail: &'a str) -> Self {
        Self {
            detail: Some(detail),
            ..self
        }
    }
    /// The one thing to do: a primary button with its label and icon.
    pub fn action(self, label: &'a str, icon: &'a str) -> Self {
        Self {
            action: Some((label, icon)),
            ..self
        }
    }
    /// On a raised card (the default), or straight on what is around it.
    pub fn card(self, card: bool) -> Self {
        Self { card, ..self }
    }
    /// What it sits on without a card (the page by default; a panel's or card's colour).
    pub fn on(self, ground: egui::Color32) -> Self {
        Self {
            ground: Some(ground),
            ..self
        }
    }

    /// Draws it across the width there is; true when its action was pressed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let look = crate::look(ui);
        let t = look.tokens;
        let night = look.night;
        // The board: the tile's middle at 50, the title at 96, the line at 118, the button's
        // middle 42 below the last words, 16 under the button.
        let last_words = if self.detail.is_some() { 118.0 } else { 96.0 };
        let button_middle = last_words + 42.0;
        let height = match self.action {
            Some(_) => button_middle + 20.0 + 16.0,
            None => last_words + 30.0,
        };
        let (rect, own) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let ground = if self.card {
            surface(ui, &look, rect, 20.0, Role::Raised, 0.3);
            t.surface
        } else {
            self.ground.unwrap_or(t.bg)
        };
        let c = rect.center().x;
        let tile = Rect::from_center_size(pos2(c, rect.top() + 50.0), Vec2::splat(52.0));
        let painter = ui.painter();
        painter.add(egui::Shape::convex_polygon(
            crate::shape::outline(tile, 15.6, look.softness),
            mix(ground, t.accent, 0.15 + 0.11 * night),
            egui::Stroke::NONE,
        ));
        let mark = mix(
            mix(t.accent, Color32::BLACK, 0.2),
            mix(t.accent, Color32::WHITE, 0.5),
            night,
        );
        crate::icon::Icon::new(self.icon).paint(
            ui,
            Rect::from_center_size(tile.center(), Vec2::splat(26.0)),
            mark,
        );
        // The words, each a line in the middle, read aloud.
        // Each line within the card, less 24 at either side: what is wider is cut there, and
        // the check is told.
        let inner = rect.shrink2(vec2(24.0, 0.0));
        let words = |y: f32, text: &str, size: f32, weight: u16, colour: Color32, salt: &str| {
            let painter = ui.painter().with_clip_rect(inner.intersect(ui.clip_rect()));
            let at = paint_line_in(
                &painter,
                pos2(c, rect.top() + y),
                egui::Align2::CENTER_CENTER,
                text,
                size,
                weight,
                colour,
                Some(ground),
                inner.width(),
            );
            let text = text.to_owned();
            ui.interact(
                at.intersect(inner),
                own.id.with(("photophore-empty", salt)),
                Sense::hover(),
            )
            .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, text.clone()));
        };
        words(96.0, self.title, 16.0, 700, t.text, "title");
        if let Some(detail) = self.detail {
            words(118.0, detail, 13.0, 400, t.muted, "detail");
        }
        let Some((label, icon)) = self.action else {
            return false;
        };
        let button = Rect::from_center_size(
            pos2(c, rect.top() + button_middle),
            vec2(126.0, ControlSize::Medium.height()),
        );
        ui.put(
            button,
            Button::new(label)
                .icon(icon)
                .size(ControlSize::Medium)
                .min_width(126.0),
        )
        .clicked()
    }
}
