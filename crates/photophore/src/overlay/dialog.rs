//! The dialog, as Leading (row 29): an icon and the title from the reading side, the words
//! under them, small buttons at the far end; the same surface as a card, floating on a wide
//! shadow over a dimmed page.

use egui::{
    Color32, Context, FontFamily, FontId, Id, Key, LayerId, Modifiers, Order, Rect, Sense, Ui,
    Vec2, WidgetInfo, pos2, vec2,
};

use super::{close, generation, is_open, show_floating};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::surface::{Role, floating};
use crate::text::{SetLine, install_fonts, set_line};
use crate::theme::Look;
use crate::widgets::{Button, ButtonRole, ControlSize};

const PAD: f32 = 20.0;
const RADIUS: f32 = 22.0;
const HEAD: f32 = 26.0;
const LINE: f32 = 19.0;
const BUTTON_GAP: f32 = 12.0;
const RED: Color32 = Color32::from_rgb(0xee, 0x60, 0x55);

/// How a dialog was answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The answer that goes on.
    Confirm,
    /// The safe one: the cancel button, Escape, or a click on the dimmed page.
    Cancel,
}

/// A question that must be answered. Open it with `overlay::open_from(ctx, id, button.id)`;
/// `show` draws it while it is open and returns the answer on the frame it is given.
pub struct Dialog<'a> {
    id: Id,
    icon: Option<&'static str>,
    title: &'a str,
    text: Vec<&'a str>,
    danger: bool,
    confirm: &'a str,
    cancel: &'a str,
    width: f32,
    content: Option<Box<dyn Piece + 'a>>,
}

impl<'a> Dialog<'a> {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            icon: None,
            title: "",
            text: Vec::new(),
            danger: false,
            confirm: "OK",
            cancel: "Cancel",
            width: 420.0,
            content: None,
        }
    }
    pub fn icon(self, name: &'static str) -> Self {
        Self {
            icon: Some(name),
            ..self
        }
    }
    pub fn title(self, title: &'a str) -> Self {
        Self { title, ..self }
    }
    /// A paragraph under the title; call again for another.
    pub fn text(mut self, text: &'a str) -> Self {
        self.text.push(text);
        self
    }
    /// The answer that goes on cannot be undone: it is the red button.
    pub fn danger(self, danger: bool) -> Self {
        Self { danger, ..self }
    }
    pub fn confirm(self, label: &'a str) -> Self {
        Self {
            confirm: label,
            ..self
        }
    }
    pub fn cancel(self, label: &'a str) -> Self {
        Self {
            cancel: label,
            ..self
        }
    }
    pub fn width(self, width: f32) -> Self {
        Self {
            width: width.max(200.0),
            ..self
        }
    }
    /// Something under the words: a text field, a choice.
    pub fn content(self, piece: impl Piece + 'a) -> Self {
        Self {
            content: Some(Box::new(piece)),
            ..self
        }
    }

    /// Draws it while it is open; returns the answer on the frame it is given.
    pub fn show(mut self, ctx: &Context) -> Option<Answer> {
        if !is_open(ctx, self.id) {
            return None;
        }
        install_fonts(ctx);
        let look = crate::theme::look_of(ctx);
        let screen = ctx.content_rect();
        let width = self.width.min(screen.width() - 32.0).max(0.0);
        let height_key = self.id.with("photophore-dialog-height");
        let height = ctx.data(|d| d.get_temp::<f32>(height_key)).unwrap_or(200.0);
        let rect = Rect::from_center_size(screen.center(), vec2(width, height));
        let rect = rect.translate(vec2(0.0, (screen.top() + 16.0 - rect.top()).max(0.0)));
        let mut answer = None;
        let fresh = generation(ctx, self.id);
        let focused_key = self.id.with("photophore-dialog-focused");
        let shown = show_floating(ctx, self.id, rect, true, |ui| {
            let (h, a) = self.draw(ui, &look, rect.min, width);
            ctx.data_mut(|d| d.insert_temp(height_key, h));
            answer = a.0;
            // On the first frame of each opening, the focus goes to the safe answer.
            if ctx.data(|d| d.get_temp::<u64>(focused_key)) != Some(fresh) {
                ui.memory_mut(|m| m.request_focus(a.1));
                ctx.data_mut(|d| d.insert_temp(focused_key, fresh));
            }
        });
        // Only the dialog on top answers Escape, and only a press on its own dimmed page
        // answers Cancel (not one on a menu or list it opened, which may hang over its edge).
        let scrim = LayerId::new(Order::Foreground, self.id.with("photophore-scrim"));
        let on_top = ctx
            .memory(|m| m.top_modal_layer())
            .is_none_or(|top| top == scrim);
        let on_scrim = ctx
            .input(|i| i.pointer.press_origin().filter(|_| i.pointer.any_pressed()))
            .is_some_and(|p| ctx.layer_id_at(p) == Some(scrim));
        let _ = shown;
        if answer.is_none()
            && (on_scrim
                || (on_top && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))))
        {
            answer = Some(Answer::Cancel);
        }
        if answer.is_some() {
            close(ctx, self.id);
        }
        answer
    }

    /// Draws the panel from `top_left`; returns its height, an answer, and the cancel's id.
    fn draw(
        &mut self,
        ui: &mut Ui,
        look: &Look,
        top_left: egui::Pos2,
        width: f32,
    ) -> (f32, (Option<Answer>, Id)) {
        let ctx = ui.ctx().clone();
        let t = &look.tokens;
        let rtl = look.rtl;
        let inner = width - 2.0 * PAD;
        let body = FontId::new(13.5, FontFamily::Name("photophore-400".into()));
        let strong = FontId::new(17.0, FontFamily::Name("photophore-620".into()));
        let mut lines: Vec<SetLine> = Vec::new();
        for paragraph in &self.text {
            for line in wrap(&ctx, paragraph, &body, inner) {
                lines.push(set_line(&ctx, &line, &body, t.muted, None));
            }
        }
        let content_id = self.id.with("photophore-dialog-content");
        let content_size = self
            .content
            .as_mut()
            .map(|c| c.measure(ui, content_id, vec2(inner, f32::INFINITY)));
        // The buttons, at their own widths.
        let role = if self.danger {
            ButtonRole::Danger
        } else {
            ButtonRole::Primary
        };
        let mut yes = Button::new(self.confirm)
            .role(role)
            .size(ControlSize::Medium)
            .min_width(86.0);
        let mut no = Button::secondary(self.cancel)
            .size(ControlSize::Medium)
            .min_width(86.0);
        let yes_w = yes.measure(ui, self.id, vec2(inner, 38.0)).x;
        let no_w = no.measure(ui, self.id, vec2(inner, 38.0)).x;
        // Too narrow for both side by side, they stand one over the other, each full width.
        let stacked = yes_w + BUTTON_GAP + no_w > inner;
        let height = PAD
            + HEAD
            + 8.0
            + lines.len() as f32 * LINE
            + content_size.map_or(0.0, |s| 14.0 + s.y)
            + 20.0
            + if stacked {
                38.0 + BUTTON_GAP + 38.0
            } else {
                38.0
            }
            + PAD;
        let panel = Rect::from_min_size(top_left, vec2(width, height));
        floating(ui, look, panel, RADIUS, Role::Surface, 1.4);
        let title = self.title.to_owned();
        ui.interact(
            panel,
            self.id.with("photophore-dialog-panel"),
            Sense::hover(),
        )
        .widget_info(|| WidgetInfo::labeled(egui::Role::Dialog, true, title.clone()));
        let (l, r) = (panel.left() + PAD, panel.right() - PAD);
        let from_start = |x: f32, w: f32| if rtl { r - x - w } else { l + x };
        let mut y = panel.top() + PAD;
        // The head: the icon, then the title.
        let hue = if self.danger { RED } else { t.accent };
        let hue_text = mix(
            mix(hue, Color32::BLACK, 0.22),
            mix(hue, Color32::WHITE, if self.danger { 0.18 } else { 0.48 }),
            look.night,
        );
        let mut title_from = 0.0;
        if let Some(name) = self.icon {
            Icon::new(name).paint_on(
                ui.painter(),
                Rect::from_min_size(pos2(from_start(0.0, 20.0), y + 1.0), Vec2::splat(20.0)),
                hue_text,
                false,
            );
            title_from = 28.0;
        }
        let head = set_line(&ctx, self.title, &strong, t.text, None);
        let room = (inner - title_from).max(0.0);
        let start = if rtl { r - title_from } else { l + title_from };
        paint_line(
            ui,
            &head,
            start,
            y + (HEAD - head.height) / 2.0 - 2.0,
            rtl,
            t.text,
            t.surface,
            17.0,
            true,
            room,
        );
        y += HEAD + 8.0;
        for line in &lines {
            paint_line(
                ui,
                line,
                if rtl { r } else { l },
                y + (LINE - line.height) / 2.0,
                rtl,
                t.muted,
                t.surface,
                13.5,
                false,
                inner,
            );
            y += LINE;
        }
        if let (Some(content), Some(size)) = (self.content.as_mut(), content_size) {
            y += 14.0;
            let at = Rect::from_min_size(pos2(from_start(0.0, size.x), y), size);
            content.show(ui, content_id, at);
            y += size.y;
        }
        y += 20.0;
        // The answer that goes on at the far end; the cancel beside it.
        let (yes_rect, no_rect) = if stacked {
            (
                Rect::from_min_size(pos2(l, y), vec2(inner, 38.0)),
                Rect::from_min_size(pos2(l, y + 38.0 + BUTTON_GAP), vec2(inner, 38.0)),
            )
        } else if rtl {
            let yes_rect = Rect::from_min_size(pos2(l, y), vec2(yes_w, 38.0));
            let no_rect =
                Rect::from_min_size(pos2(yes_rect.right() + BUTTON_GAP, y), vec2(no_w, 38.0));
            (yes_rect, no_rect)
        } else {
            let yes_rect = Rect::from_min_size(pos2(r - yes_w, y), vec2(yes_w, 38.0));
            let no_rect = Rect::from_min_size(
                pos2(yes_rect.left() - BUTTON_GAP - no_w, y),
                vec2(no_w, 38.0),
            );
            (yes_rect, no_rect)
        };
        let cancel = ui.put(no_rect, no);
        let confirm = ui.put(yes_rect, yes);
        let answer = if confirm.clicked() {
            Some(Answer::Confirm)
        } else if cancel.clicked() {
            Some(Answer::Cancel)
        } else {
            None
        };
        (height, (answer, cancel.id))
    }
}

/// Paints a set line from `start` (its reading side: the right in Hebrew) at `top`, cut at
/// its far end to `room`, and records it.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_line(
    ui: &Ui,
    line: &SetLine,
    start: f32,
    top: f32,
    rtl: bool,
    ink: Color32,
    under: Color32,
    size: f32,
    strong: bool,
    room: f32,
) {
    let (x, clip_left) = if rtl {
        (start - line.width, start - room)
    } else {
        (start, start)
    };
    let at = pos2(x, top);
    let clip = Rect::from_min_size(pos2(clip_left, top), vec2(room, line.height.max(1.0)));
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(clip));
    for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        painter.galley(pos2(at.x + x, at.y), galley.clone(), ink);
    }
    crate::record::line(ui.ctx(), at, line, ink, Some(under), size, strong, room);
}

/// Breaks `text` into lines no wider than `width`, at spaces (a word longer than a line
/// stands alone and is cut).
fn wrap(ctx: &Context, text: &str, font: &FontId, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if current.is_empty()
            || set_line(ctx, &candidate, font, Color32::WHITE, None).width <= width
        {
            current = candidate;
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_owned();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
