//! The shortcut recorder (Keycaps, row 55): a Well with the keys as small raised keycaps,
//! read left to right in any language, from the reading start. A click (or Enter) makes it
//! listen: the next key with Command, Control or Option (or a function key alone) is recorded;
//! a bare letter is ignored; Escape stops listening and keeps the old one.

use egui::{
    Color32, EventFilter, FontFamily, FontId, Id, Key, KeyboardShortcut, Modifiers, Rect, Response,
    Sense, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use egui::os::OperatingSystem;

use super::set_line;
use super::style::{TextStyle, install_fonts};
use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, floating, surface};

const HIGH: f32 = 44.0;
const RADIUS: f32 = 13.2;
/// Keycaps: 26 high, radius 7, 6 apart, from 12 in; at least 26 wide, words + 14.
const CAP: f32 = 26.0;
const CAP_RADIUS: f32 = 7.0;
const CAP_GAP: f32 = 6.0;
const CAP_FROM: f32 = 12.0;
/// The clear mark: 14, centred 20 in from the end, a 24 × 24 button.
const CLEAR_IN: f32 = 20.0;

/// `ui.add(ShortcutField::new(&mut play).label("Play and pause").listening("Press keys…"))`.
pub struct ShortcutField<'a> {
    shortcut: &'a mut Option<KeyboardShortcut>,
    label: &'a str,
    listening: &'a str,
    width: f32,
}

/// What a keycap shows: the Mac's command as its sign, or words.
enum Cap {
    Command,
    Words(&'static str),
}

fn caps(s: &KeyboardShortcut, mac: bool) -> Vec<Cap> {
    let m = s.modifiers;
    let mut out = Vec::new();
    if mac {
        // (As the board: the command sign first.)
        if m.command || m.mac_cmd {
            out.push(Cap::Command);
        }
        if m.ctrl {
            out.push(Cap::Words("Control"));
        }
        if m.alt {
            out.push(Cap::Words("Option"));
        }
        if m.shift {
            out.push(Cap::Words("Shift"));
        }
    } else {
        if m.command || m.ctrl {
            out.push(Cap::Words("Ctrl"));
        }
        if m.alt {
            out.push(Cap::Words("Alt"));
        }
        if m.shift {
            out.push(Cap::Words("Shift"));
        }
    }
    out.push(Cap::Words(s.logical_key.name()));
    out
}

/// The keys as words, for screen readers (and tests): "⌘ Shift P".
fn said(s: &KeyboardShortcut, mac: bool) -> String {
    caps(s, mac)
        .iter()
        .map(|c| match c {
            Cap::Command => "⌘",
            Cap::Words(w) => w,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_function(key: Key) -> bool {
    matches!(
        key,
        Key::F1
            | Key::F2
            | Key::F3
            | Key::F4
            | Key::F5
            | Key::F6
            | Key::F7
            | Key::F8
            | Key::F9
            | Key::F10
            | Key::F11
            | Key::F12
            | Key::F13
            | Key::F14
            | Key::F15
            | Key::F16
            | Key::F17
            | Key::F18
            | Key::F19
            | Key::F20
    )
}

impl<'a> ShortcutField<'a> {
    pub fn new(shortcut: &'a mut Option<KeyboardShortcut>) -> Self {
        Self {
            shortcut,
            label: "",
            listening: "",
            width: 280.0,
        }
    }
    /// Its name for screen readers and tests.
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }
    /// The words while it listens.
    pub fn listening(self, words: &'a str) -> Self {
        Self {
            listening: words,
            ..self
        }
    }
    pub fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let mac = ctx.os() == OperatingSystem::Mac;
        let key = id.with("photophore-shortcut-listening");
        let mut listening: bool = ctx.data(|d| d.get_temp(key)).unwrap_or(false);
        let mut response = ui.interact(rect, id, Sense::click());
        if response.clicked() {
            response.request_focus();
            listening = true;
        }
        let focused = response.has_focus();
        if !focused {
            listening = false;
        }
        let before = *self.shortcut;
        if focused && listening {
            // It holds every key while it listens.
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    EventFilter {
                        tab: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                )
            });
            let pressed = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    _ => None,
                })
            });
            if let Some((k, m)) = pressed {
                ctx.input_mut(|i| i.consume_key(m, k));
                if k == Key::Escape && !m.any() {
                    listening = false;
                } else if m.command || m.mac_cmd || m.ctrl || m.alt || is_function(k) {
                    let command = m.command || m.mac_cmd || (!mac && m.ctrl);
                    let modifiers = Modifiers {
                        alt: m.alt,
                        ctrl: mac && m.ctrl,
                        shift: m.shift,
                        mac_cmd: false,
                        command,
                    };
                    *self.shortcut = Some(KeyboardShortcut::new(modifiers, k));
                    listening = false;
                }
            }
        } else if focused && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            listening = true;
        }
        // The clear mark, when there is something to clear.
        let end = |x: f32| {
            if rtl {
                rect.left() + x
            } else {
                rect.right() - x
            }
        };
        let mut shown_clear = None;
        if self.shortcut.is_some() && !listening {
            let r = Rect::from_center_size(pos2(end(CLEAR_IN), rect.center().y), Vec2::splat(24.0));
            let clear = ui.interact(r, id.with("photophore-shortcut-clear"), Sense::click());
            clear.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "Clear"));
            if clear.clicked() {
                *self.shortcut = None;
            }
            shown_clear = Some((r, clear));
        }
        ctx.data_mut(|d| d.insert_temp(key, listening));
        if *self.shortcut != before {
            response.mark_changed();
        }
        if ui.is_rect_visible(rect) {
            self.paint(ui, &look, rect, focused, listening, mac);
        }
        // The clear mark, over the Well.
        if let Some((r, clear)) = shown_clear {
            if clear.hovered() {
                ui.painter().add(egui::Shape::convex_polygon(
                    outline(r, 7.0, look.softness),
                    mix(t.well, t.text, 0.08),
                    Stroke::NONE,
                ));
            }
            Icon::new("close").paint_on(
                ui.painter(),
                Rect::from_center_size(r.center(), Vec2::splat(14.0)),
                t.muted,
                false,
            );
            if clear.has_focus() {
                crate::widgets::focus_ring(ui, &look, r, 7.0);
            }
        }
        let value = if listening {
            self.listening.to_owned()
        } else {
            self.shortcut.map(|s| said(&s, mac)).unwrap_or_default()
        };
        let label = self.label.to_owned();
        response.widget_info(|| {
            // (A field, as a system's shortcut recorders are, holding the keys as its value.)
            let mut info = WidgetInfo::labeled(egui::Role::TextInput, true, label.clone());
            info.current_text_value = Some(value.clone());
            info
        });
        response
    }

    fn paint(
        &self,
        ui: &Ui,
        look: &crate::theme::Look,
        rect: Rect,
        focused: bool,
        listening: bool,
        mac: bool,
    ) {
        let t = look.tokens;
        let rtl = look.rtl;
        surface(ui, look, rect, RADIUS, Role::Well, 0.0);
        if listening {
            ui.painter().add(egui::Shape::closed_line(
                outline(rect.shrink(0.75), RADIUS - 0.75, look.softness),
                Stroke::new(1.5, t.accent),
            ));
        } else if focused {
            crate::widgets::focus_ring(ui, look, rect, RADIUS);
        }
        let cy = rect.center().y;
        if listening {
            let ink = mix(t.muted, t.text, 0.15 * (1.0 - look.night));
            let style = TextStyle::Body;
            let line = set_line(ui.ctx(), self.listening, &style.font_id(), ink, None);
            let x = if rtl {
                rect.right() - 14.0 - line.width
            } else {
                rect.left() + 14.0
            };
            let top = cy - line.height / 2.0;
            for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                ui.painter().galley(pos2(x + dx, top), galley.clone(), ink);
            }
            crate::record::line(
                ui.ctx(),
                pos2(x, top),
                &line,
                ink,
                Some(t.well),
                style.size(),
                false,
                line.width,
            );
            return;
        }
        let Some(s) = self.shortcut.as_ref() else {
            return;
        };
        // The caps, left to right, the group standing at the reading start.
        let font = FontId::new(13.0, FontFamily::Name("photophore-620".into()));
        let shown: Vec<(Cap, f32)> = caps(s, mac)
            .into_iter()
            .map(|c| {
                let w = match &c {
                    Cap::Command => CAP,
                    Cap::Words(words) => {
                        (set_line(ui.ctx(), words, &font, Color32::WHITE, Some(false)).width + 14.0)
                            .max(CAP)
                    }
                };
                (c, w)
            })
            .collect();
        let total: f32 =
            shown.iter().map(|(_, w)| *w).sum::<f32>() + CAP_GAP * (shown.len().max(1) - 1) as f32;
        let mut x = if rtl {
            rect.right() - CAP_FROM - total
        } else {
            rect.left() + CAP_FROM
        };
        for (cap, w) in &shown {
            let r = Rect::from_min_size(pos2(x, cy - CAP / 2.0), vec2(*w, CAP));
            let fill = floating(ui, look, r, CAP_RADIUS, Role::Raised, 0.15).fill;
            match cap {
                Cap::Command => Icon::new("command").paint_on(
                    ui.painter(),
                    Rect::from_center_size(r.center(), Vec2::splat(13.0)),
                    t.text,
                    false,
                ),
                Cap::Words(words) => {
                    let line = set_line(ui.ctx(), words, &font, t.text, Some(false));
                    let at = pos2(r.center().x - line.width / 2.0, cy - line.height / 2.0);
                    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                        ui.painter()
                            .galley(pos2(at.x + dx, at.y), galley.clone(), t.text);
                    }
                    crate::record::line(
                        ui.ctx(),
                        at,
                        &line,
                        t.text,
                        Some(fill),
                        13.0,
                        true,
                        line.width,
                    );
                }
            }
            x += w + CAP_GAP;
        }
    }
}

impl Widget for ShortcutField<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let (id, rect) = crate::widgets::place(ui, vec2(self.width, HIGH));
        self.draw(ui, id, rect)
    }
}

impl Piece for ShortcutField<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        vec2(self.width.min(max.x.max(0.0)), HIGH)
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
