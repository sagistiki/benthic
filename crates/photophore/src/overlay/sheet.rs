//! The sheet (Inset, row 47): a floating card from the reading end of the window, 12 off its
//! top, its bottom and that end, over the dimmed page. A title and a close button at its head;
//! what the app puts in it under them, scrolling when it is long. It slides in from the
//! reading end, and closes as a dialog does: Escape, a press on the dimmed page, its close
//! button. The focus stays inside while it is open.

use egui::{
    Align, Context, FontFamily, FontId, Id, Key, LayerId, Layout, Modifiers, Order, Rect, Sense,
    Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::dialog::paint_line;
use super::{Answer, Arrival, close, generation, is_open, show_floating_as};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, floating};
use crate::text::{install_fonts, set_line};
use crate::widgets::{Button, ControlSize};

/// Off the window's edges.
const INSET: f32 = 12.0;
const RADIUS: f32 = 22.0;
/// Inside: 18 from the sides, 16 from the top, 14 from the bottom.
const SIDE: f32 = 18.0;
const TOP: f32 = 16.0;
const BOTTOM: f32 = 14.0;
/// The title's middle under the inner top, and where what is in it starts.
const TITLE_MIDDLE: f32 = 10.0;
const BODY: f32 = 38.0;
const CLOSE: f32 = 30.0;

/// `if let Some(Answer::Cancel) = Sheet::new(id).title("Filters").show(ctx, |ui| { .. })`;
/// opened with `overlay::open(ctx, id)`.
pub struct Sheet<'a> {
    id: Id,
    title: &'a str,
    close_label: &'a str,
    confirm: Option<&'a str>,
    width: f32,
}

impl<'a> Sheet<'a> {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            title: "",
            close_label: "Close",
            confirm: None,
            width: 400.0,
        }
    }
    pub fn title(self, title: &'a str) -> Self {
        Self { title, ..self }
    }
    /// The close button's name for screen readers ("Close" by default).
    pub fn close_label(self, close_label: &'a str) -> Self {
        Self {
            close_label,
            ..self
        }
    }
    /// A button at its bottom end that answers `Answer::Confirm` ("Apply").
    pub fn confirm(self, label: &'a str) -> Self {
        Self {
            confirm: Some(label),
            ..self
        }
    }
    /// Its width (400 by default), held to the window's width less 24.
    pub fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    /// Draws it while it is open; `Some(Answer::Cancel)` on the frame it is closed.
    pub fn show(self, ctx: &Context, add: impl FnOnce(&mut Ui)) -> Option<Answer> {
        if !is_open(ctx, self.id) {
            return None;
        }
        install_fonts(ctx);
        let look = crate::theme::look_of(ctx);
        let t = look.tokens;
        let rtl = look.rtl;
        let screen = ctx.content_rect();
        let width = self.width.min(screen.width() - 2.0 * INSET).max(0.0);
        let (a, b) = if rtl {
            (screen.left() + INSET, screen.left() + INSET + width)
        } else {
            (screen.right() - INSET - width, screen.right() - INSET)
        };
        let rect = Rect::from_x_y_ranges(a..=b, screen.top() + INSET..=screen.bottom() - INSET);
        let from = (width + INSET) * if rtl { -1.0 } else { 1.0 };
        let fresh = generation(ctx, self.id);
        let focused_key = self.id.with("photophore-sheet-focused");
        let mut closed = false;
        let mut confirmed = false;
        let title = self.title.to_owned();
        let close_label = self.close_label.to_owned();
        show_floating_as(ctx, self.id, rect, true, Arrival::Slide(from), |ui| {
            let fill = floating(ui, &look, rect, RADIUS, Role::Surface, 1.2).fill;
            ui.interact(rect, self.id.with("photophore-sheet-panel"), Sense::hover())
                .widget_info(|| WidgetInfo::labeled(egui::Role::Dialog, true, title.clone()));
            let inner =
                Rect::from_min_max(rect.min + vec2(SIDE, TOP), rect.max - vec2(SIDE, BOTTOM));
            // The head: the title from the start, the close button at the end.
            let cy = inner.top() + TITLE_MIDDLE;
            let cx = if rtl {
                inner.left() + 9.0
            } else {
                inner.right() - 9.0
            };
            let button = Rect::from_center_size(pos2(cx, cy), Vec2::splat(CLOSE));
            let heading = FontId::new(18.0, FontFamily::Name("photophore-620".into()));
            let line = set_line(ui.ctx(), self.title, &heading, t.text, None);
            paint_line(
                ui,
                &line,
                if rtl { inner.right() } else { inner.left() },
                cy - line.height / 2.0,
                rtl,
                t.text,
                fill,
                18.0,
                true,
                (inner.width() - CLOSE - 8.0).max(0.0),
            );
            let x = ui.interact(
                button,
                self.id.with("photophore-sheet-close"),
                Sense::click(),
            );
            if x.hovered() {
                ui.painter().add(egui::Shape::convex_polygon(
                    outline(button, 9.0, look.softness),
                    mix(fill, t.text, 0.07),
                    egui::Stroke::NONE,
                ));
            }
            Icon::new("close").paint_on(
                ui.painter(),
                Rect::from_center_size(button.center(), Vec2::splat(18.0)),
                t.muted,
                false,
            );
            if x.has_focus() {
                crate::widgets::focus_ring(ui, &look, button, 9.0);
            }
            x.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, close_label.clone()));
            closed |= x.clicked();
            // On the first frame of each opening, the focus goes to the close button.
            if ctx.data(|d| d.get_temp::<u64>(focused_key)) != Some(fresh) {
                ui.memory_mut(|m| m.request_focus(x.id));
                ctx.data_mut(|d| d.insert_temp(focused_key, fresh));
            }
            // The answer that goes on, at the bottom end (Medium, 96 wide at least).
            let mut bottom = inner.bottom();
            if let Some(label) = self.confirm {
                let mut yes = Button::new(label).size(ControlSize::Medium).min_width(96.0);
                let w = yes.measure(ui, self.id, vec2(inner.width(), 38.0)).x;
                let (a, b) = if rtl {
                    (inner.left(), inner.left() + w)
                } else {
                    (inner.right() - w, inner.right())
                };
                let at = Rect::from_x_y_ranges(a..=b, inner.bottom() - 38.0..=inner.bottom());
                confirmed = ui.put(at, yes).clicked();
                bottom = at.top() - 16.0;
            }
            // What the app puts in it.
            let body = Rect::from_x_y_ranges(
                inner.x_range(),
                inner.top() + BODY..=bottom.max(inner.top() + BODY),
            );
            let layout = Layout::top_down(if rtl { Align::Max } else { Align::Min });
            let mut inside = ui.new_child(
                UiBuilder::new()
                    .id_salt("photophore-sheet-inside")
                    .max_rect(body)
                    .layout(layout),
            );
            egui::ScrollArea::vertical()
                .id_salt(self.id.with("photophore-sheet-scroll"))
                .auto_shrink([false, false])
                .show(&mut inside, |ui| {
                    ui.with_layout(layout, add);
                });
        });
        // As the dialog: only the one on top answers Escape; a press on its own dimmed page.
        let scrim = LayerId::new(Order::Foreground, self.id.with("photophore-scrim"));
        let on_top = ctx
            .memory(|m| m.top_modal_layer())
            .is_none_or(|top| top == scrim);
        let on_scrim = ctx
            .input(|i| i.pointer.press_origin().filter(|_| i.pointer.any_pressed()))
            .is_some_and(|p| ctx.layer_id_at(p) == Some(scrim));
        if confirmed {
            close(ctx, self.id);
            return Some(Answer::Confirm);
        }
        if closed
            || on_scrim
            || (on_top && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)))
        {
            close(ctx, self.id);
            return Some(Answer::Cancel);
        }
        None
    }
}
