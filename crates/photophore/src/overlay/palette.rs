//! The command palette, as Bare (row 36): what you type is written large on the panel itself,
//! with a line under it; results are washed rows with plain icons; key hints at the foot. It
//! floats over the dimmed page and opens on Cmd+K (Ctrl+K off the Mac).

use egui::{
    Context, FontFamily, FontId, Id, Key, LayerId, Modifiers, Order, Rect, Sense, Stroke, Vec2,
    WidgetInfo, pos2, vec2,
};

use super::{close, generation, is_open, open, open_floating_but, show_floating};
use crate::icon::Icon;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, floating};
use crate::text::{SetLine, install_fonts, set_line};

const HEAD: f32 = 54.0;
const ROW: f32 = 40.0;
/// A group's title between commands: 32, on the scale (the board's 28).
const TITLE: f32 = 32.0;
const FOOT: f32 = 38.0;
const RADIUS: f32 = 20.0;

/// One command: `Command::new("save", "Save show").icon("check").shortcut("S").group("Actions")`.
#[derive(Clone, Copy, Debug)]
pub struct Command<'a> {
    id: &'a str,
    label: &'a str,
    icon: Option<&'static str>,
    shortcut: Option<&'a str>,
    group: &'a str,
}

impl<'a> Command<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            icon: None,
            shortcut: None,
            group: "",
        }
    }
    pub fn icon(self, icon: &'static str) -> Self {
        Self {
            icon: Some(icon),
            ..self
        }
    }
    /// The letter after the command key; it reads left to right in any language.
    pub fn shortcut(self, letter: &'a str) -> Self {
        Self {
            shortcut: Some(letter),
            ..self
        }
    }
    pub fn group(self, group: &'a str) -> Self {
        Self { group, ..self }
    }
}

/// The palette: `CommandPalette::new(id).command(..).show(ctx)` every frame returns the id of
/// the command picked. It opens itself on Cmd+K, or by `overlay::open(ctx, id)`.
pub struct CommandPalette<'a> {
    id: Id,
    commands: Vec<Command<'a>>,
    hints: (&'a str, &'a str, &'a str),
    empty: &'a str,
    label: &'a str,
}

#[derive(Clone, Default)]
struct State {
    query: String,
    active: usize,
    scroll: f32,
    generation: u64,
    /// What had the focus when it opened: it goes back there when it closes.
    back: Option<Id>,
}

fn font(size: f32, strong: bool) -> FontId {
    FontId::new(
        size,
        FontFamily::Name(
            if strong {
                "photophore-620"
            } else {
                "photophore-400"
            }
            .into(),
        ),
    )
}

/// Where `query` falls in `label`: 0 at its start, 1 at a word's start, 2 its letters in order;
/// nothing when they are not all there.
pub(super) fn rank(label: &str, query: &str) -> Option<u8> {
    if query.is_empty() {
        return Some(0);
    }
    let l = label.to_lowercase();
    let q = query.to_lowercase();
    if l.starts_with(&q) {
        return Some(0);
    }
    if l.split_whitespace().any(|w| w.starts_with(&q)) {
        return Some(1);
    }
    let mut letters = l.chars();
    q.chars().all(|c| letters.any(|x| x == c)).then_some(2)
}

enum Line<'c> {
    Title(&'c str),
    Command(usize),
    Empty,
}

impl<'a> CommandPalette<'a> {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            commands: Vec::new(),
            hints: ("Move", "Open", "Close"),
            empty: "Nothing found",
            label: "Commands",
        }
    }
    pub fn command(mut self, command: Command<'a>) -> Self {
        self.commands.push(command);
        self
    }
    /// The words of the key hints at its foot.
    pub fn hints(self, move_: &'a str, open: &'a str, close: &'a str) -> Self {
        Self {
            hints: (move_, open, close),
            ..self
        }
    }
    /// The line shown when nothing is found.
    pub fn empty(self, empty: &'a str) -> Self {
        Self { empty, ..self }
    }
    /// Its name for screen readers.
    pub fn label(self, label: &'a str) -> Self {
        Self { label, ..self }
    }

    pub fn show(self, ctx: &Context) -> Option<String> {
        let id = self.id;
        let key = id.with("photophore-palette");
        // Closing gives the focus back to what had it when it opened, on the next frame (on
        // this one the dimmed page still holds the modal layer, and egui would drop it).
        let give_back = id.with("photophore-palette-give-back");
        let shut_it = |ctx: &Context| {
            close(ctx, id);
            let back = ctx.data(|d| d.get_temp::<State>(key)).and_then(|s| s.back);
            if let Some(back) = back {
                ctx.data_mut(|d| d.insert_temp(give_back, back));
            }
        };
        if !is_open(ctx, id)
            && let Some(back) = ctx.data(|d| d.get_temp::<Id>(give_back))
        {
            ctx.data_mut(|d| d.remove::<Id>(give_back));
            ctx.memory_mut(|m| m.request_focus(back));
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            if is_open(ctx, id) {
                shut_it(ctx);
                return None;
            }
            open(ctx, id);
        }
        if !is_open(ctx, id) {
            return None;
        }
        install_fonts(ctx);
        let look = crate::theme::look_of(ctx);
        let t = look.tokens;
        let rtl = look.rtl;
        let mut st: State = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
        let fresh = generation(ctx, id);
        // A fresh opening (by Cmd+K or by the app): what floats under it closes, and the keys
        // of this frame (the Enter on a button that opened it) are not its own.
        let opening = st.generation != fresh;
        if opening {
            st = State {
                generation: fresh,
                back: ctx.memory(|m| m.focused()),
                ..State::default()
            };
            for other in open_floating_but(ctx, id) {
                close(ctx, other);
            }
        }
        // Typing.
        let typed: String = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Text(t) => Some(t.clone()),
                    _ => None,
                })
                .collect()
        });
        let typed: String = if opening {
            String::new()
        } else {
            typed.chars().filter(|c| !c.is_control()).collect()
        };
        if !typed.is_empty() {
            st.query.push_str(&typed);
            st.active = 0;
            st.scroll = 0.0;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace))
            && st.query.pop().is_some()
        {
            st.active = 0;
            st.scroll = 0.0;
        }
        // What is found, in its groups.
        let mut found: Vec<(usize, u8)> = self
            .commands
            .iter()
            .enumerate()
            .filter_map(|(i, c)| rank(c.label, &st.query).map(|r| (i, r)))
            .collect();
        let mut groups: Vec<&str> = Vec::new();
        for c in &self.commands {
            if !groups.contains(&c.group) {
                groups.push(c.group);
            }
        }
        found.sort_by_key(|(i, r)| {
            (
                groups.iter().position(|g| *g == self.commands[*i].group),
                *r,
                *i,
            )
        });
        let order: Vec<usize> = found.iter().map(|(i, _)| *i).collect();
        let mut lines: Vec<Line<'_>> = Vec::new();
        let mut last_group: Option<&str> = None;
        for &i in &order {
            let g = self.commands[i].group;
            if last_group != Some(g) {
                if !g.is_empty() {
                    lines.push(Line::Title(g));
                }
                last_group = Some(g);
            }
            lines.push(Line::Command(i));
        }
        if order.is_empty() {
            lines.push(Line::Empty);
        }
        // The keyboard.
        let mut pick: Option<usize> = None;
        if opening {
            // (Left for the frame after.)
        } else if !order.is_empty() {
            st.active = st.active.min(order.len() - 1);
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                st.active = (st.active + 1) % order.len();
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                st.active = (st.active + order.len() - 1) % order.len();
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                pick = Some(order[st.active]);
            }
        } else {
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        }
        let mut shut = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        // Where it stands: a fifth of the way down, as wide as 600 at most.
        let screen = ctx.content_rect();
        let width = 600.0f32.min(screen.width() - 32.0).max(0.0);
        let body: f32 = lines
            .iter()
            .map(|l| match l {
                Line::Title(_) => TITLE,
                _ => ROW,
            })
            .sum();
        let top = screen.top() + screen.height() / 5.0;
        let room = (screen.bottom() - 16.0 - top - HEAD - 12.0 - FOOT).max(ROW);
        let shown_body = body.min(room);
        let height = HEAD + 6.0 + shown_body + 6.0 + FOOT;
        let panel = Rect::from_min_size(
            pos2(screen.center().x - width / 2.0, top),
            vec2(width, height),
        );
        let list = Rect::from_min_max(
            pos2(panel.left(), panel.top() + HEAD + 6.0),
            pos2(panel.right(), panel.top() + HEAD + 6.0 + shown_body),
        );
        // Keep the active row in view.
        let most = (body - shown_body).max(0.0);
        let mut y = 0.0;
        let mut k = 0;
        for l in &lines {
            let h = if matches!(l, Line::Title(_)) {
                TITLE
            } else {
                ROW
            };
            if let Line::Command(_) = l {
                if k == st.active {
                    if y + h - st.scroll > shown_body {
                        st.scroll = y + h - shown_body;
                    } else if y < st.scroll {
                        st.scroll = y;
                    }
                }
                k += 1;
            }
            y += h;
        }
        st.scroll = st.scroll.clamp(0.0, most);
        let (start, end) = if rtl {
            (panel.right(), panel.left())
        } else {
            (panel.left(), panel.right())
        };
        let dir = if rtl { -1.0 } else { 1.0 };
        let mut hovered_row: Option<usize> = None;
        show_floating(ctx, id, panel, true, |ui| {
            let fill = floating(ui, &look, panel, RADIUS, Role::Surface, 1.4).fill;
            let name = self.label.to_owned();
            ui.interact(panel, id.with("photophore-palette-panel"), Sense::hover())
                .widget_info(|| WidgetInfo::labeled(egui::Role::Dialog, true, name.clone()));
            // Where you type: a search for screen readers, holding what was typed.
            let cy = panel.top() + HEAD / 2.0;
            let (heard, typed) = (self.label.to_owned(), st.query.clone());
            // It takes the focus, and keeps Tab, the arrows and Escape while it is open.
            let query_id = id.with("photophore-palette-query");
            let query = ui.interact(
                Rect::from_x_y_ranges(panel.x_range(), panel.top()..=panel.top() + HEAD),
                query_id,
                Sense::focusable_noninteractive(),
            );
            if !query.has_focus() {
                ui.memory_mut(|m| m.request_focus(query_id));
            }
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    query_id,
                    egui::EventFilter {
                        tab: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                )
            });
            query.widget_info(|| {
                let mut info = WidgetInfo::labeled(egui::Role::SearchInput, true, heard.clone());
                info.current_text_value = Some(typed.clone());
                info
            });
            Icon::new("search").paint_on(
                ui.painter(),
                Rect::from_center_size(pos2(start + dir * 28.0, cy), Vec2::splat(18.0)),
                t.muted,
                false,
            );
            let line = set_line(ui.ctx(), &st.query, &font(16.5, false), t.text, Some(rtl));
            let x = if rtl {
                start - 48.0 - line.width
            } else {
                start + 48.0
            };
            paint(
                ui,
                &line,
                pos2(x, cy - line.height / 2.0),
                t.text,
                fill,
                16.5,
                false,
            );
            let caret = if rtl { x - 2.0 } else { x + line.width + 2.0 };
            ui.painter().line_segment(
                [pos2(caret, cy - 10.0), pos2(caret, cy + 10.0)],
                Stroke::new(
                    1.6,
                    mix(
                        t.accent,
                        mix(t.accent, egui::Color32::WHITE, 0.28),
                        look.night,
                    ),
                ),
            );
            ui.painter().line_segment(
                [
                    pos2(panel.left(), panel.top() + HEAD),
                    pos2(panel.right(), panel.top() + HEAD),
                ],
                Stroke::new(1.0, t.line),
            );
            // What was found.
            let old = ui.clip_rect();
            ui.set_clip_rect(old.intersect(list));
            let moved = ui.input(|i| i.pointer.delta() != Vec2::ZERO);
            let mut y = list.top() - st.scroll;
            let mut k = 0;
            for l in &lines {
                match l {
                    Line::Title(title) => {
                        let tl = set_line(ui.ctx(), title, &font(11.0, true), t.muted, None);
                        let tx = if rtl {
                            start - 20.0 - tl.width
                        } else {
                            start + 20.0
                        };
                        paint(
                            ui,
                            &tl,
                            pos2(tx, y + TITLE / 2.0 + 3.0 - tl.height / 2.0),
                            t.muted,
                            fill,
                            11.0,
                            true,
                        );
                        y += TITLE;
                    }
                    Line::Empty => {
                        let el = set_line(ui.ctx(), self.empty, &font(14.0, false), t.muted, None);
                        let ex = if rtl {
                            start - 50.0 - el.width
                        } else {
                            start + 50.0
                        };
                        paint(
                            ui,
                            &el,
                            pos2(ex, y + ROW / 2.0 - el.height / 2.0),
                            t.muted,
                            fill,
                            14.0,
                            false,
                        );
                        y += ROW;
                    }
                    Line::Command(i) => {
                        let c = &self.commands[*i];
                        let row = Rect::from_min_size(
                            pos2(panel.left() + 6.0, y),
                            vec2(width - 12.0, ROW),
                        );
                        y += ROW;
                        if !row.intersects(list) {
                            k += 1;
                            continue;
                        }
                        let resp =
                            ui.interact(row, id.with(("photophore-command", *i)), Sense::click());
                        if resp.hovered() && moved {
                            hovered_row = Some(k);
                        }
                        if resp.clicked() {
                            pick = Some(*i);
                        }
                        let active = k == st.active;
                        let behind = if active {
                            mix(fill, t.text, 0.08)
                        } else {
                            fill
                        };
                        if active {
                            ui.painter().add(egui::Shape::convex_polygon(
                                outline(row, 11.0, look.softness),
                                behind,
                                Stroke::NONE,
                            ));
                        }
                        let mid = row.center().y;
                        if let Some(icon) = c.icon {
                            Icon::new(icon).paint_on(
                                ui.painter(),
                                Rect::from_center_size(
                                    pos2(start + dir * 28.0, mid),
                                    Vec2::splat(18.0),
                                ),
                                if active { t.text } else { t.muted },
                                false,
                            );
                        }
                        let ll = set_line(ui.ctx(), c.label, &font(14.0, active), t.text, None);
                        let lx = if rtl {
                            start - 50.0 - ll.width
                        } else {
                            start + 50.0
                        };
                        paint(
                            ui,
                            &ll,
                            pos2(lx, mid - ll.height / 2.0),
                            t.text,
                            behind,
                            14.0,
                            active,
                        );
                        if let Some(letter) = c.shortcut {
                            let x = if rtl { end + 18.0 } else { end - 18.0 - 30.0 };
                            let chip = Rect::from_min_size(pos2(x, mid - 10.0), vec2(30.0, 20.0));
                            let chip_fill = mix(behind, t.text, 0.09);
                            ui.painter().add(egui::Shape::convex_polygon(
                                outline(chip, 6.0, look.softness),
                                chip_fill,
                                Stroke::NONE,
                            ));
                            // (A touch deeper than `muted`, so it reads on the washed row too.)
                            let key_ink = mix(t.muted, t.text, 0.3);
                            Icon::new("command").paint_on(
                                ui.painter(),
                                Rect::from_center_size(
                                    pos2(chip.left() + 10.0, mid),
                                    Vec2::splat(11.0),
                                ),
                                key_ink,
                                false,
                            );
                            let kl = set_line(ui.ctx(), letter, &font(11.5, true), key_ink, None);
                            paint(
                                ui,
                                &kl,
                                pos2(chip.right() - 7.0 - kl.width, mid - kl.height / 2.0),
                                key_ink,
                                chip_fill,
                                11.5,
                                true,
                            );
                        } else if active {
                            Icon::new("arrow-right").paint_on(
                                ui.painter(),
                                Rect::from_center_size(
                                    pos2(end - dir * 26.0, mid),
                                    Vec2::splat(15.0),
                                ),
                                t.muted,
                                rtl,
                            );
                        }
                        let label = c.label.to_owned();
                        resp.widget_info(|| {
                            WidgetInfo::labeled(egui::Role::Button, true, label.clone())
                        });
                        // (The active row is heard as the selected one.)
                        if k == st.active {
                            ui.ctx()
                                .accesskit_node_builder(resp.id, |n| n.set_selected(true));
                        }
                        k += 1;
                    }
                }
            }
            if most > 0.0 && ui.rect_contains_pointer(list) {
                st.scroll = (st.scroll - ui.input(|i| i.smooth_scroll_delta.y)).clamp(0.0, most);
            }
            ui.set_clip_rect(old);
            // At the foot: what the keys do.
            let foot = Rect::from_min_max(pos2(panel.left(), panel.bottom() - FOOT), panel.max);
            ui.painter().line_segment(
                [foot.left_top(), foot.right_top()],
                Stroke::new(1.0, t.line),
            );
            let mid = foot.center().y;
            let mut x = 22.0;
            for (icons, words) in [
                (&["arrow-up", "arrow-down"][..], self.hints.0),
                (&["arrow-right"][..], self.hints.1),
                (&["close"][..], self.hints.2),
            ] {
                for icon in icons {
                    let c = pos2(start + dir * (x + 9.0), mid);
                    let chip = Rect::from_center_size(c, Vec2::splat(18.0));
                    ui.painter().circle_filled(c, 9.0, mix(fill, t.text, 0.10));
                    Icon::new(icon).paint_on(
                        ui.painter(),
                        Rect::from_center_size(chip.center(), Vec2::splat(11.0)),
                        t.muted,
                        rtl,
                    );
                    x += 22.0;
                }
                let wl = set_line(ui.ctx(), words, &font(11.5, false), t.muted, None);
                let wx = if rtl {
                    start - x - 2.0 - wl.width
                } else {
                    start + x + 2.0
                };
                paint(
                    ui,
                    &wl,
                    pos2(wx, mid - wl.height / 2.0),
                    t.muted,
                    fill,
                    11.5,
                    false,
                );
                x += 2.0 + wl.width + 16.0;
            }
        });
        if let Some(k) = hovered_row {
            st.active = k;
        }
        // A press on its own dimmed page closes it.
        let scrim = LayerId::new(Order::Foreground, id.with("photophore-scrim"));
        if ctx
            .input(|i| i.pointer.press_origin().filter(|_| i.pointer.any_pressed()))
            .is_some_and(|p| ctx.layer_id_at(p) == Some(scrim))
        {
            shut = true;
        }
        ctx.data_mut(|d| d.insert_temp(key, st));
        if pick.is_some() || shut {
            shut_it(ctx);
        }
        pick.map(|i| self.commands[i].id.to_owned())
    }
}

fn paint(
    ui: &egui::Ui,
    line: &SetLine,
    at: egui::Pos2,
    ink: egui::Color32,
    under: egui::Color32,
    size: f32,
    strong: bool,
) {
    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        ui.painter()
            .galley(pos2(at.x + dx, at.y), galley.clone(), ink);
    }
    crate::record::line(
        ui.ctx(),
        at,
        line,
        ink,
        Some(under),
        size,
        strong,
        line.width,
    );
}
