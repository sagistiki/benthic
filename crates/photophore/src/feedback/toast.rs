//! Toasts: Card. A raised card at the bottom corner where the line ends; only the icon carries
//! the colour of what happened. Four kinds; an action as quiet text at the far end, before the
//! close mark; a job shows a thin line filling along the bottom.

use std::sync::{Arc, Mutex};

use egui::{
    Area, Color32, Context, Id, Order, Rect, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::icon::Icon;
use crate::motion::spring_from;
use crate::palette::mix;
use crate::shape::{Softness, outline};
use crate::surface::{Role, floating};
use crate::text::{TextStyle, install_fonts, set_line};
use crate::theme::Look;
use crate::widgets::{control, focus_ring};

/// What happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToastKind {
    #[default]
    Info,
    Good,
    Care,
    Bad,
}

/// A message that comes and goes by itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub kind: ToastKind,
    pub title: String,
    pub text: String,
    pub action: Option<String>,
    /// How far along a job is; while under 1 the toast stays.
    pub done: Option<f32>,
    /// How long it stays, in seconds; 0 stays until closed.
    pub seconds: f32,
}

impl Toast {
    fn of(kind: ToastKind, title: impl Into<String>) -> Self {
        let seconds = if kind == ToastKind::Bad { 7.0 } else { 4.0 };
        Self {
            kind,
            title: title.into(),
            text: String::new(),
            action: None,
            done: None,
            seconds,
        }
    }
    pub fn info(title: impl Into<String>) -> Self {
        Self::of(ToastKind::Info, title)
    }
    pub fn good(title: impl Into<String>) -> Self {
        Self::of(ToastKind::Good, title)
    }
    pub fn care(title: impl Into<String>) -> Self {
        Self::of(ToastKind::Care, title)
    }
    pub fn bad(title: impl Into<String>) -> Self {
        Self::of(ToastKind::Bad, title)
    }
    /// A second line, under the title.
    pub fn text(self, text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..self
        }
    }
    /// A quiet action at the far end ("Undo"); `Toasts::show` returns the toast's id when it is taken.
    pub fn action(self, action: impl Into<String>) -> Self {
        Self {
            action: Some(action.into()),
            ..self
        }
    }
    /// A job: a thin line filling along the bottom. The toast stays until it is 1.
    pub fn done(self, done: f32) -> Self {
        Self {
            done: Some(if done.is_finite() {
                done.clamp(0.0, 1.0)
            } else {
                0.0
            }),
            ..self
        }
    }
    pub fn seconds(self, seconds: f32) -> Self {
        Self {
            seconds: if seconds.is_finite() {
                seconds.max(0.0)
            } else {
                4.0
            },
            ..self
        }
    }
}

struct Entry {
    id: u64,
    toast: Toast,
    remaining: f32,
    last: Option<f64>,
    leaving: Option<f64>,
}

#[derive(Default)]
struct Queue {
    entries: Vec<Entry>,
    next: u64,
}

type Shared = Arc<Mutex<Queue>>;

fn queue(ctx: &Context) -> Shared {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Shared>(Id::unique("photophore-toasts"))
            .clone()
    })
}

/// Most toasts shown at once; the rest wait their turn.
const SHOWN: usize = 4;
/// How long a toast takes to fade away.
const FADE: f64 = 0.3;

/// The toasts of an app.
pub struct Toasts;

impl Toasts {
    /// Adds a toast; returns its id.
    pub fn push(ctx: &Context, toast: Toast) -> u64 {
        let shared = queue(ctx);
        let Ok(mut q) = shared.lock() else { return 0 };
        q.next += 1;
        let id = q.next;
        let remaining = if toast.seconds > 0.0 {
            toast.seconds
        } else {
            f32::INFINITY
        };
        q.entries.push(Entry {
            id,
            toast,
            remaining,
            last: None,
            leaving: None,
        });
        ctx.request_repaint();
        id
    }

    /// Changes a toast in place: a job's progress, its text.
    pub fn update(ctx: &Context, id: u64, f: impl FnOnce(&mut Toast)) {
        // (The closure runs with the queue let go, so it may push, update or dismiss toasts itself.)
        let shared = queue(ctx);
        let Some(mut toast) = shared.lock().ok().and_then(|q| {
            q.entries
                .iter()
                .find(|e| e.id == id)
                .map(|e| e.toast.clone())
        }) else {
            return;
        };
        f(&mut toast);
        if let Ok(mut q) = shared.lock()
            && let Some(e) = q.entries.iter_mut().find(|e| e.id == id)
        {
            e.toast = toast;
        }
        ctx.request_repaint();
    }

    /// Sends a toast away.
    pub fn dismiss(ctx: &Context, id: u64) {
        let now = ctx.input(|i| i.time);
        if let Ok(mut q) = queue(ctx).lock()
            && let Some(e) = q.entries.iter_mut().find(|e| e.id == id)
        {
            e.leaving.get_or_insert(now);
        }
    }

    /// Draws the toasts; call once a frame. Returns the ids whose action was taken.
    pub fn show(ctx: &Context) -> Vec<u64> {
        let now = ctx.input(|i| i.time);
        let now = if now.is_finite() { now } else { 0.0 };
        let shared = queue(ctx);
        let Ok(mut q) = shared.lock() else {
            return Vec::new();
        };
        q.entries
            .retain(|e| e.leaving.is_none_or(|t| now - t < FADE && now >= t));
        if q.entries.is_empty() {
            return Vec::new();
        }
        install_fonts(ctx);
        let look = crate::theme::look_of(ctx);
        let screen = ctx.content_rect();
        let width = (screen.width() - 32.0).clamp(0.0, 360.0);
        // Where each shown toast stands: the newest at the bottom, 14 apart.
        // As many as fit on the screen (at least one), at most four; the rest wait.
        let room = (screen.height() - 32.0).max(0.0);
        let mut shown = 0;
        let mut used = 0.0;
        for e in q.entries.iter().take(SHOWN) {
            let h = height(&e.toast) + if shown > 0 { 14.0 } else { 0.0 };
            if shown > 0 && used + h > room {
                break;
            }
            used += h;
            shown += 1;
        }
        let mut rects = vec![Rect::NOTHING; shown];
        let mut bottom = screen.bottom() - 16.0;
        for i in (0..shown).rev() {
            let h = height(&q.entries[i].toast);
            let left = if look.rtl {
                screen.left() + 16.0
            } else {
                screen.right() - 16.0 - width
            };
            rects[i] = Rect::from_min_size(pos2(left, bottom - h), vec2(width, h));
            bottom -= h + 14.0;
        }
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let held = pointer.is_some_and(|p| rects.iter().any(|r| r.contains(p)));
        let mut taken = Vec::new();
        let mut gone = Vec::new();
        for (i, rect) in rects.into_iter().enumerate() {
            let e = &mut q.entries[i];
            let dt = e.last.map_or(0.0, |l| (now - l).clamp(0.0, 0.5) as f32);
            e.last = Some(now);
            let working = e.toast.done.is_some_and(|d| d < 1.0);
            if !held && !working && e.leaving.is_none() {
                e.remaining -= dt;
                if e.remaining <= 0.0 {
                    e.leaving = Some(now);
                }
            }
            let fade = e
                .leaving
                .map_or(1.0, |t| (1.0 - (now - t) / FADE).clamp(0.0, 1.0) as f32);
            let id = e.id;
            let toast = e.toast.clone();
            // (One layer per place, not per toast: a long-running app keeps four, not thousands.)
            let area = Area::new(Id::unique(("photophore-toast-place", i)))
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .interactable(true);
            area.show(ctx, |ui| {
                let (action, closed) = card(ui, &look, rect, id, &toast, fade);
                if action {
                    taken.push(id);
                }
                if closed {
                    gone.push(id);
                }
            });
        }
        for id in gone {
            if let Some(e) = q.entries.iter_mut().find(|e| e.id == id) {
                e.leaving.get_or_insert(now);
            }
        }
        // Frames only while something moves: a toast counting down (until its time is up) or fading.
        let counting = q
            .entries
            .iter()
            .take(shown)
            .filter(|e| {
                e.leaving.is_none()
                    && e.remaining.is_finite()
                    && !e.toast.done.is_some_and(|d| d < 1.0)
            })
            .map(|e| e.remaining)
            .fold(f32::INFINITY, f32::min);
        if !held && counting.is_finite() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f32(counting.clamp(0.0, 0.4)));
        }
        if q.entries.iter().any(|e| e.leaving.is_some()) {
            ctx.request_repaint();
        }
        taken
    }
}

fn height(t: &Toast) -> f32 {
    (if t.text.is_empty() { 50.0 } else { 66.0 }) + if t.done.is_some() { 8.0 } else { 0.0 }
}

const RED: Color32 = Color32::from_rgb(0xee, 0x60, 0x55);

/// The kind's colour as something to read on a surface: lighter by night, deeper by day.
fn readable(look: &Look, kind: ToastKind) -> (Color32, &'static str) {
    let (hue, icon, night, day) = match kind {
        ToastKind::Info => (look.tokens.accent, "info", 0.45, 0.2),
        ToastKind::Good => (Color32::from_rgb(0x60, 0xd3, 0x94), "success", 0.1, 0.42),
        ToastKind::Care => (Color32::from_rgb(0xff, 0xd9, 0x7d), "warning", 0.1, 0.5),
        ToastKind::Bad => (RED, "error", 0.1, 0.2),
    };
    (
        mix(
            mix(hue, Color32::BLACK, day),
            mix(hue, Color32::WHITE, night),
            look.night,
        ),
        icon,
    )
}

/// One toast's card; returns whether its action was taken and whether it was closed.
fn card(ui: &mut Ui, look: &Look, rect: Rect, id: u64, toast: &Toast, fade: f32) -> (bool, bool) {
    let t = &look.tokens;
    let key = Id::unique(("photophore-toast-card", id));
    // Coming in: rising 12 points and growing clear; with reduced motion only growing clear.
    let arrive =
        spring_from(ui, key.with("arrive"), 0.0, 1.0, look.character.arrive()).clamp(0.0, 1.2);
    let rise = if look.reduced_motion {
        0.0
    } else {
        12.0 * (1.0 - arrive.min(1.0))
    };
    let rect = rect.translate(vec2(0.0, rise));
    ui.multiply_opacity((arrive.min(1.0) * fade).clamp(0.0, 1.0));
    let card = ui.interact(rect, key, Sense::hover());
    let summary = if toast.text.is_empty() {
        toast.title.clone()
    } else {
        format!("{}. {}", toast.title, toast.text)
    };
    card.widget_info(|| WidgetInfo::labeled(egui::Role::Alert, true, summary.clone()));
    let card_fill = floating(ui, look, rect, 16.0, Role::Surface, 0.8).fill;
    let (mark, icon) = readable(look, toast.kind);
    let job = if toast.done.is_some() { 8.0 } else { 0.0 };
    let mid = rect.top() + (rect.height() - job) / 2.0;
    let dir = if look.rtl { -1.0 } else { 1.0 };
    let (start, end) = if look.rtl {
        (rect.right(), rect.left())
    } else {
        (rect.left(), rect.right())
    };
    Icon::new(icon).paint(
        ui,
        Rect::from_center_size(pos2(start + dir * 26.0, mid), Vec2::splat(20.0)),
        mark,
    );
    // The far end: the close mark, then (before it) the action.
    let close_at = pos2(end - dir * 20.0, mid);
    let close = Rect::from_center_size(close_at, Vec2::splat(28.0));
    let mut far = 36.0;
    let mut taken = false;
    if let Some(action) = &toast.action {
        let accent_text = mix(
            mix(t.accent, Color32::BLACK, 0.2),
            mix(t.accent, Color32::WHITE, 0.48),
            look.night,
        );
        let line = set_line(
            ui.ctx(),
            action,
            &egui::FontId::new(13.0, TextStyle::Label.font_id().family),
            accent_text,
            None,
        );
        let edge = end - dir * 40.0;
        let x = if look.rtl { edge } else { edge - line.width };
        let hit = Rect::from_min_size(pos2(x - 6.0, mid - 14.0), vec2(line.width + 12.0, 28.0));
        let (r, state) = control(ui, key.with("action"), hit, true);
        if state.hover > 0.01 {
            ui.painter().add(Shape::convex_polygon(
                outline(hit, 8.0, look.softness),
                mix(t.surface, t.text, 0.07 * state.hover),
                Stroke::NONE,
            ));
        }
        for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
            ui.painter().galley(
                pos2(x + dx, mid - line.height / 2.0),
                galley.clone(),
                accent_text,
            );
        }
        if state.focus {
            focus_ring(ui, look, hit, 8.0);
        }
        taken = r.clicked();
        let name = action.clone();
        r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
        far = 40.0 + line.width + 12.0;
    }
    let (r, state) = control(ui, key.with("close"), close, true);
    Icon::new("close").paint(
        ui,
        Rect::from_center_size(close_at, Vec2::splat(15.0)),
        t.muted,
    );
    if state.focus {
        focus_ring(ui, look, close.shrink(2.0), 10.0);
    }
    let closed = r.clicked();
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "Close"));
    // The words, between the icon and the far end, cut at their room.
    let words = if look.rtl {
        Rect::from_min_max(
            pos2(rect.left() + far, rect.top()),
            pos2(rect.right() - 46.0, rect.bottom()),
        )
    } else {
        Rect::from_min_max(
            pos2(rect.left() + 46.0, rect.top()),
            pos2(rect.right() - far, rect.bottom()),
        )
    };
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(words));
    let put = |text: &str, font: egui::FontId, colour: Color32, y: f32| {
        if text.is_empty() {
            return;
        }
        let line = set_line(ui.ctx(), text, &font, colour, None);
        let x = if look.rtl {
            words.right() - line.width
        } else {
            words.left()
        };
        for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
            painter.galley(pos2(x + dx, y - line.height / 2.0), galley.clone(), colour);
        }
        let (size, strong) = crate::record::font_of(&line);
        crate::record::line(
            ui.ctx(),
            pos2(x, y - line.height / 2.0),
            &line,
            colour,
            Some(card_fill),
            size,
            strong,
            words.width(),
        );
    };
    let strong = TextStyle::Label.font_id().family;
    let body = TextStyle::Body.font_id().family;
    if toast.text.is_empty() {
        put(&toast.title, egui::FontId::new(13.5, strong), t.text, mid);
    } else {
        put(
            &toast.title,
            egui::FontId::new(13.5, strong),
            t.text,
            mid - 9.0,
        );
        put(
            &toast.text,
            egui::FontId::new(12.0, body),
            t.muted,
            mid + 9.0,
        );
    }
    if let Some(done) = toast.done {
        let track = Rect::from_min_size(
            pos2(rect.left() + 16.0, rect.bottom() - 13.0),
            vec2(rect.width() - 32.0, 4.0),
        );
        ui.painter().add(Shape::convex_polygon(
            outline(track, 2.0, Softness::Round),
            mix(t.surface, t.text, 0.14),
            Stroke::NONE,
        ));
        let len = track.width() * done.clamp(0.0, 1.0);
        if len > 4.0 {
            let fill = if look.rtl {
                Rect::from_min_max(pos2(track.right() - len, track.top()), track.max)
            } else {
                Rect::from_min_size(track.min, vec2(len, 4.0))
            };
            ui.painter().add(Shape::convex_polygon(
                outline(fill, 2.0, Softness::Round),
                mark,
                Stroke::NONE,
            ));
        }
    }

    (taken, closed)
}
