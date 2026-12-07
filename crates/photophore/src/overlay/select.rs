//! The select field: one value of a few. A Well (as the text field) with the chosen label and
//! two chevrons; it opens a Wash list as wide as itself, a check beside what is chosen.

use egui::{
    Color32, Id, Key, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2,
    vec2,
};

use super::{Menu, MenuItem, Side, close, is_open, open_menu, show_menu};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, surface};
use crate::text::{TextStyle, install_fonts, set_line};
use crate::widgets::focus_ring;

const HEIGHT: f32 = 44.0;
const RADIUS: f32 = 13.2;

/// A select field: `ui.add(Select::new(&mut gradient).option(Gradient::Mesh, "Mesh"))`.
/// Its response is `changed()` on the frame a new value is picked.
pub struct Select<'a, T: PartialEq + Clone> {
    selected: &'a mut T,
    options: Vec<(T, String)>,
    label: String,
    width: f32,
}

impl<'a, T: PartialEq + Clone> Select<'a, T> {
    pub fn new(selected: &'a mut T) -> Self {
        Self {
            selected,
            options: Vec::new(),
            label: String::new(),
            width: 240.0,
        }
    }
    pub fn option(mut self, value: T, label: impl Into<String>) -> Self {
        self.options.push((value, label.into()));
        self
    }
    /// Its name for screen readers and tests.
    pub fn label(self, label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..self
        }
    }
    pub fn width(self, width: f32) -> Self {
        Self {
            width: width.max(HEIGHT),
            ..self
        }
    }

    fn chosen(&self) -> Option<usize> {
        self.options.iter().position(|(v, _)| v == &*self.selected)
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        let ctx = ui.ctx().clone();
        let mut response = ui.interact(rect, id, Sense::click());
        let menu_id = id.with("photophore-select-menu");
        let open = is_open(&ctx, menu_id);
        let chosen = self.chosen();
        let by_pointer = ctx.input(|i| i.pointer.any_click());
        let by_keys = response.has_focus()
            && ctx.input(|i| {
                i.key_pressed(Key::Enter)
                    || i.key_pressed(Key::Space)
                    || i.key_pressed(Key::ArrowDown)
            });
        if open && response.clicked() && by_pointer {
            close(&ctx, menu_id);
        } else if !open && (response.clicked() || by_keys) {
            open_menu(&ctx, menu_id, id, if by_pointer { None } else { chosen });
        }
        let look = crate::look(ui);
        if ui.is_rect_visible(rect) {
            let t = &look.tokens;
            surface(ui, &look, rect, RADIUS, Role::Well, 0.0);
            if is_open(&ctx, menu_id) {
                // Open, it has the Well's edge of focus.
                let edge = mix(t.accent, mix(t.accent, Color32::WHITE, 0.28), look.night);
                ui.painter().add(Shape::closed_line(
                    outline(rect.shrink(0.75), RADIUS - 0.75, look.softness),
                    Stroke::new(1.5, edge),
                ));
            } else if response.has_focus() {
                focus_ring(ui, &look, rect, RADIUS);
            }
            // The chevrons at the end, 23 in; the chosen label from the start, 14 in.
            let cx = if look.rtl {
                rect.left() + 23.0
            } else {
                rect.right() - 23.0
            };
            Icon::new("chevrons-vertical").paint_on(
                ui.painter(),
                Rect::from_center_size(pos2(cx, rect.center().y), Vec2::splat(18.0)),
                t.muted,
                false,
            );
            if let Some(i) = chosen {
                install_fonts(&ctx);
                let style = TextStyle::Body;
                let line = set_line(&ctx, &self.options[i].1, &style.font_id(), t.text, None);
                let room = (rect.width() - 14.0 - 46.0).max(0.0);
                let left = if look.rtl {
                    rect.right() - 14.0 - line.width.min(room) - (line.width - line.width.min(room))
                } else {
                    rect.left() + 14.0
                };
                let area = if look.rtl {
                    Rect::from_min_max(
                        pos2(rect.right() - 14.0 - room, rect.top()),
                        pos2(rect.right() - 14.0, rect.bottom()),
                    )
                } else {
                    Rect::from_min_max(
                        pos2(rect.left() + 14.0, rect.top()),
                        pos2(rect.left() + 14.0 + room, rect.bottom()),
                    )
                };
                let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(area));
                let top = rect.center().y - line.height / 2.0;
                for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                    painter.galley(pos2(left + x, top), galley.clone(), t.text);
                }
                crate::record::line(
                    &ctx,
                    pos2(left, top),
                    &line,
                    t.text,
                    Some(t.well),
                    style.size(),
                    false,
                    room,
                );
            }
        }
        let mut menu = Menu::new();
        for (i, (_, label)) in self.options.iter().enumerate() {
            menu = menu.item(
                MenuItem::new(label.clone())
                    .id(i.to_string())
                    .checked(chosen == Some(i)),
            );
        }
        if let Some(picked) = show_menu(
            &ctx,
            menu_id,
            rect,
            Side::Below,
            8.0,
            &menu,
            Some(rect.width()),
        ) && let Some((value, _)) = picked
            .parse::<usize>()
            .ok()
            .and_then(|i| self.options.get(i))
        {
            if *value != *self.selected {
                *self.selected = value.clone();
                response.mark_changed();
            }
        }
        let (label, value) = (
            self.label.clone(),
            self.chosen()
                .map(|i| self.options[i].1.clone())
                .unwrap_or_default(),
        );
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(egui::Role::ComboBox, true, label.clone());
            info.current_text_value = Some(value.clone());
            info
        });
        response
    }
}

impl<T: PartialEq + Clone> Widget for Select<'_, T> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let (id, rect) = crate::widgets::place(ui, vec2(self.width, HEIGHT));
        self.draw(ui, id, rect)
    }
}

impl<T: PartialEq + Clone> Piece for Select<'_, T> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(self.width.min(max.x.max(0.0)), HEIGHT)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
