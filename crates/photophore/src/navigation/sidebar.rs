//! The sidebar, as Plain (rows 33 and 37): part of the page, set off from the work by a fine
//! line; the chosen row is a raised piece, the row under the pointer washed; counts are solid
//! badges. Folded, it is a rail of the same rows as icons.

use egui::{
    Color32, FontFamily, FontId, Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};

use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::text::{SetLine, install_fonts, set_line};
use crate::theme::Look;
use crate::widgets::{piece_in_hollow, tooltip};

const WIDTH: f32 = 236.0;
const RAIL: f32 = 62.0;
const ROW: f32 = 36.0;
/// Under the Mac's lights, the content starts one page-bar height down.
const LIGHTS_STRIP: f32 = 52.0;
const STEP: f32 = 38.0;
const ROW_RADIUS: f32 = 10.5;

enum Entry<'a, T> {
    Section(&'a str),
    Row {
        value: T,
        icon: &'static str,
        label: &'a str,
        count: Option<u32>,
    },
}

/// An app's sidebar: `Sidebar::new(&mut place).section("Library").row(Place::Home, "home", "Home")`.
/// Its response is `changed()` on the frame a row is chosen.
pub struct Sidebar<'a, T: PartialEq + Clone> {
    chosen: &'a mut T,
    app: Option<(&'static str, &'a str)>,
    entries: Vec<Entry<'a, T>>,
    folded: Option<&'a mut bool>,
    footer: Option<Box<dyn Piece + 'a>>,
    labels: (&'a str, &'a str),
    search: Option<(&'a mut String, &'a str)>,
    title_bar: bool,
}

fn font(size: f32, strong: bool) -> FontId {
    let family = if strong {
        "photophore-620"
    } else {
        "photophore-400"
    };
    FontId::new(size, FontFamily::Name(family.into()))
}

impl<'a, T: PartialEq + Clone> Sidebar<'a, T> {
    pub fn new(chosen: &'a mut T) -> Self {
        Self {
            chosen,
            app: None,
            entries: Vec::new(),
            folded: None,
            footer: None,
            labels: ("Fold the sidebar", "Open the sidebar"),
            search: None,
            title_bar: false,
        }
    }
    /// The app's mark (an icon on the accent) and its name, at the top.
    pub fn app(self, icon: &'static str, name: &'a str) -> Self {
        Self {
            app: Some((icon, name)),
            ..self
        }
    }
    pub fn section(mut self, title: &'a str) -> Self {
        self.entries.push(Entry::Section(title));
        self
    }
    pub fn row(mut self, value: T, icon: &'static str, label: &'a str) -> Self {
        self.entries.push(Entry::Row {
            value,
            icon,
            label,
            count: None,
        });
        self
    }
    /// A count on the last row, as a solid badge.
    pub fn count(mut self, n: u32) -> Self {
        if let Some(Entry::Row { count, .. }) = self.entries.last_mut() {
            *count = Some(n);
        }
        self
    }
    /// Whether it is folded to a rail; the button beside the app's name folds it, and the
    /// app's mark opens it again.
    /// Part of the window's title bar (Unified): its top drags the window, and at the window's
    /// top-left on a Mac its content starts under the lights (one page-bar height down).
    pub fn title_bar(self, title_bar: bool) -> Self {
        Self { title_bar, ..self }
    }
    pub fn folded(self, folded: &'a mut bool) -> Self {
        Self {
            folded: Some(folded),
            ..self
        }
    }
    /// The names screen readers give the fold and open buttons (English by default).
    pub fn fold_labels(self, fold: &'a str, open: &'a str) -> Self {
        Self {
            labels: (fold, open),
            ..self
        }
    }
    /// A search field under the app's name (`hint` is its words and its name). Folded, it is a
    /// search mark that opens the sidebar.
    pub fn search(self, query: &'a mut String, hint: &'a str) -> Self {
        Self {
            search: Some((query, hint)),
            ..self
        }
    }
    /// What stands at its foot: who is signed in, settings.
    pub fn footer(self, piece: impl Piece + 'a) -> Self {
        Self {
            footer: Some(Box::new(piece)),
            ..self
        }
    }

    fn is_folded(&self) -> bool {
        self.folded.as_deref().copied().unwrap_or(false)
    }

    /// Draws it in the height `ui` has, as wide as it is, from the reading side.
    pub fn show(mut self, ui: &mut Ui) -> Response {
        let width = if self.is_folded() { RAIL } else { WIDTH };
        let height = ui.available_height().max(0.0);
        let (id, rect) = crate::widgets::place(ui, vec2(width, height));
        self.draw(ui, id, rect)
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let folded = self.is_folded();
        let mut response = ui.interact(rect, id, Sense::hover());
        // The fine line toward the work.
        let edge = if rtl {
            rect.left() + 0.5
        } else {
            rect.right() - 0.5
        };
        ui.painter().line_segment(
            [pos2(edge, rect.top()), pos2(edge, rect.bottom())],
            Stroke::new(1.0, t.line),
        );
        let pad = if folded { 9.0 } else { 12.0 };
        let (l, r) = (rect.left() + pad, rect.right() - pad);
        // A span `w` wide, `from` in from the start side.
        let at = |from: f32, w: f32| if rtl { r - from - w } else { l + from };
        let mut y = rect.top() + 16.0;
        if self.title_bar {
            let screen = ui.ctx().content_rect();
            let at_top = rect.top() <= screen.top() + crate::window::CORNER_SLACK;
            let lights = crate::window::lights_room(ui.ctx());
            let under_lights = at_top && lights > 0.0 && rect.left() < screen.left() + lights;
            if at_top {
                // (Its top drags the window, behind what stands there.)
                let strip = if under_lights { LIGHTS_STRIP } else { 16.0 };
                crate::window::drag_area(
                    ui,
                    Rect::from_x_y_ranges(rect.x_range(), rect.top()..=rect.top() + strip),
                );
            }
            if under_lights {
                y = rect.top() + LIGHTS_STRIP;
            }
        }
        if let Some((icon, name)) = self.app {
            let mark = if folded {
                Rect::from_center_size(pos2(rect.center().x, y + 15.0), Vec2::splat(30.0))
            } else {
                Rect::from_min_size(pos2(at(2.0, 30.0), y), Vec2::splat(30.0))
            };
            ui.painter().add(egui::Shape::convex_polygon(
                outline(mark, 9.0, look.softness),
                t.accent,
                Stroke::NONE,
            ));
            Icon::new(icon).paint_on(
                ui.painter(),
                Rect::from_center_size(mark.center(), Vec2::splat(17.0)),
                t.on_accent,
                false,
            );
            if folded {
                // Folded, the mark opens it again.
                if let Some(folded) = self.folded.as_deref_mut() {
                    let open =
                        ui.interact(mark, id.with("photophore-sidebar-open"), Sense::click());
                    let label = self.labels.1.to_owned();
                    open.widget_info(|| {
                        WidgetInfo::labeled(egui::Role::Button, true, label.clone())
                    });
                    tooltip(&open, self.labels.1, None);
                    if open.clicked() {
                        *folded = false;
                    }
                }
            } else {
                let line = set_line(ui.ctx(), name, &font(15.0, true), t.text, None);
                let room = (r - l - 2.0 - 30.0 - 10.0 - 40.0).max(0.0);
                paint_line(
                    ui,
                    &line,
                    at(42.0, 0.0),
                    mark.center().y,
                    rtl,
                    t.text,
                    t.bg,
                    15.0,
                    true,
                    room,
                );
                if let Some(folded) = self.folded.as_deref_mut() {
                    let button = Rect::from_center_size(
                        pos2(if rtl { l + 9.0 } else { r - 9.0 }, mark.center().y),
                        Vec2::splat(30.0),
                    );
                    let fold =
                        ui.interact(button, id.with("photophore-sidebar-fold"), Sense::click());
                    if fold.hovered() {
                        ui.painter().add(egui::Shape::convex_polygon(
                            outline(button, 9.0, look.softness),
                            mix(t.bg, t.text, 0.07),
                            Stroke::NONE,
                        ));
                    }
                    Icon::new("sidebar").paint_on(
                        ui.painter(),
                        Rect::from_center_size(button.center(), Vec2::splat(17.0)),
                        t.muted,
                        rtl,
                    );
                    let label = self.labels.0.to_owned();
                    fold.widget_info(|| {
                        WidgetInfo::labeled(egui::Role::Button, true, label.clone())
                    });
                    if fold.has_focus() {
                        crate::widgets::focus_ring(ui, &look, button, 9.0);
                    }
                    if fold.clicked() {
                        *folded = true;
                    }
                }
            }
            y += 30.0 + 16.0;
        } else if let Some(folded) = self.folded.as_deref_mut() {
            // No mark: the fold button stands alone at the top (centred on the rail).
            let button = if *folded {
                Rect::from_center_size(pos2(rect.center().x, y + 15.0), Vec2::splat(30.0))
            } else {
                Rect::from_center_size(
                    pos2(if rtl { l + 9.0 } else { r - 9.0 }, y + 15.0),
                    Vec2::splat(30.0),
                )
            };
            let resp = ui.interact(button, id.with("photophore-sidebar-fold"), Sense::click());
            if resp.hovered() {
                ui.painter().add(egui::Shape::convex_polygon(
                    outline(button, 9.0, look.softness),
                    mix(t.bg, t.text, 0.07),
                    Stroke::NONE,
                ));
            }
            Icon::new("sidebar").paint_on(
                ui.painter(),
                Rect::from_center_size(button.center(), Vec2::splat(17.0)),
                t.muted,
                rtl,
            );
            if resp.has_focus() {
                crate::widgets::focus_ring(ui, &look, button, 9.0);
            }
            let label = if *folded {
                self.labels.1
            } else {
                self.labels.0
            }
            .to_owned();
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
            if resp.clicked() {
                *folded = !*folded;
            }
            y += 30.0 + 16.0;
        }
        // The search, a small Well (folded: a mark that opens the sidebar).
        if let Some((query, hint)) = self.search.as_mut() {
            if folded {
                let mark =
                    Rect::from_center_size(pos2(rect.center().x, y + 17.0), Vec2::splat(34.0));
                let resp = ui.interact(mark, id.with("photophore-sidebar-search"), Sense::click());
                if resp.hovered() {
                    ui.painter().add(egui::Shape::convex_polygon(
                        outline(mark, 10.2, look.softness),
                        mix(t.bg, t.text, 0.07),
                        Stroke::NONE,
                    ));
                }
                Icon::new("search").paint_on(
                    ui.painter(),
                    Rect::from_center_size(mark.center(), Vec2::splat(18.0)),
                    t.muted,
                    false,
                );
                let name = hint.to_string();
                resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
                tooltip(&resp, hint, None);
                if resp.clicked()
                    && let Some(f) = self.folded.as_deref_mut()
                {
                    *f = false;
                }
            } else {
                let mut field = crate::text::SearchField::new(query).hint(hint).width(r - l);
                Piece::show(
                    &mut field,
                    ui,
                    id.with("photophore-sidebar-search"),
                    Rect::from_min_size(pos2(l, y), vec2(r - l, 34.0)),
                );
            }
            // (24 to the first row, on the scale.)
            y += 34.0 + 24.0;
        }
        // Where the rows may stand: above the footer; a list longer than that scrolls.
        let footer_size = self.footer.as_mut().map(|f| {
            f.measure(
                ui,
                id.with("photophore-sidebar-footer"),
                vec2(r - l, rect.height()),
            )
        });
        let region = Rect::from_min_max(
            pos2(rect.left(), y),
            pos2(
                rect.right(),
                (rect.bottom() - footer_size.map_or(8.0, |s| 16.0 + s.y + 8.0)).max(y),
            ),
        );
        let mut tops = Vec::new();
        let mut content = 0.0;
        for (i, entry) in self.entries.iter().enumerate() {
            match entry {
                Entry::Section(_) => content += 22.0,
                Entry::Row { .. } => {
                    tops.push(content);
                    content += STEP;
                    if matches!(self.entries.get(i + 1), Some(Entry::Section(_))) {
                        content += 10.0;
                    }
                }
            }
        }
        let most = (content - region.height()).max(0.0);
        let scroll_key = id.with("photophore-sidebar-scroll");
        let mut scroll: f32 = ui.ctx().data(|d| d.get_temp(scroll_key)).unwrap_or(0.0);
        if most > 0.0 && ui.rect_contains_pointer(region) {
            scroll -= ui.input(|i| i.smooth_scroll_delta.y);
        }
        // The rows' ids, so the arrows can move between them.
        let row_ids: Vec<Id> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e, Entry::Row { .. }))
            .map(|(i, _)| id.with(("photophore-sidebar-row", i)))
            .collect();
        let focused = ui.memory(|m| m.focused());
        if let Some(k) = focused.and_then(|f| row_ids.iter().position(|r| *r == f)) {
            let step = if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                1
            } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                -1
            } else {
                0
            };
            if step != 0 {
                let next = (k as isize + step).clamp(0, row_ids.len() as isize - 1) as usize;
                ui.memory_mut(|m| {
                    m.request_focus(row_ids[next]);
                    m.move_focus(egui::FocusDirection::None);
                });
            }
        }
        // The focused row stays in view.
        if let Some(k) = ui
            .memory(|m| m.focused())
            .and_then(|f| row_ids.iter().position(|r| *r == f))
        {
            let (top, bottom) = (tops[k], tops[k] + ROW);
            if bottom - scroll > region.height() {
                scroll = bottom - region.height();
            } else if top < scroll {
                scroll = top;
            }
        }
        let scroll = scroll.clamp(0.0, most);
        ui.ctx().data_mut(|d| d.insert_temp(scroll_key, scroll));
        let outer_clip = ui.clip_rect();
        ui.set_clip_rect(outer_clip.intersect(region));
        let mut y = region.top() - scroll;
        let mut chosen_now: Option<T> = None;
        for (i, entry) in self.entries.iter().enumerate() {
            match entry {
                Entry::Section(title) => {
                    if folded {
                        ui.painter().line_segment(
                            [pos2(l + 6.0, y + 7.0), pos2(r - 6.0, y + 7.0)],
                            Stroke::new(1.0, t.line),
                        );
                    } else {
                        let line = set_line(ui.ctx(), title, &font(11.0, true), t.muted, None);
                        paint_line(
                            ui,
                            &line,
                            at(8.0, 0.0),
                            y + 7.0,
                            rtl,
                            t.muted,
                            t.bg,
                            11.0,
                            true,
                            (r - l - 16.0).max(0.0),
                        );
                    }
                    y += 22.0;
                }
                Entry::Row {
                    value,
                    icon,
                    label,
                    count,
                } => {
                    let row = Rect::from_min_size(pos2(l, y), vec2(r - l, ROW));
                    if !row.intersects(region) {
                        // (Scrolled out of sight: not drawn, not a control.)
                        y += STEP;
                        if matches!(self.entries.get(i + 1), Some(Entry::Section(_))) {
                            y += 10.0;
                        }
                        continue;
                    }
                    let rid = id.with(("photophore-sidebar-row", i));
                    // (Rows touch: each takes the full 38-point step to the pointer, from its own top,
                    // drawn 36 high.)
                    let resp = ui.interact(
                        Rect::from_min_size(row.min, vec2(row.width(), STEP)),
                        rid,
                        Sense::click(),
                    );
                    let chosen = *self.chosen == *value;
                    let mut behind = t.bg;
                    if chosen {
                        behind = mix(Color32::WHITE, t.raised, look.night);
                        piece_in_hollow(ui, &look, row, ROW_RADIUS, behind);
                    } else if resp.hovered() {
                        behind = mix(t.bg, t.text, 0.07);
                        ui.painter().add(egui::Shape::convex_polygon(
                            outline(row, ROW_RADIUS, look.softness),
                            behind,
                            Stroke::NONE,
                        ));
                    }
                    let faint = if chosen { t.text } else { t.muted };
                    if folded {
                        Icon::new(icon).paint_on(
                            ui.painter(),
                            Rect::from_center_size(row.center(), Vec2::splat(18.0)),
                            faint,
                            false,
                        );
                        tooltip(&resp, label, None);
                    } else {
                        let ix = if rtl {
                            row.right() - 19.0
                        } else {
                            row.left() + 19.0
                        };
                        Icon::new(icon).paint_on(
                            ui.painter(),
                            Rect::from_center_size(pos2(ix, row.center().y), Vec2::splat(18.0)),
                            faint,
                            false,
                        );
                        let mut end_room = 10.0;
                        if let Some(n) = count {
                            end_room += badge(ui, &look, row, *n, rtl) + 8.0;
                        }
                        let line = set_line(ui.ctx(), label, &font(13.5, chosen), t.text, None);
                        let start = if rtl {
                            row.right() - 38.0
                        } else {
                            row.left() + 38.0
                        };
                        let room = (row.width() - 38.0 - end_room).max(0.0);
                        paint_line(
                            ui,
                            &line,
                            start,
                            row.center().y,
                            rtl,
                            t.text,
                            behind,
                            13.5,
                            chosen,
                            room,
                        );
                    }
                    if resp.has_focus() {
                        crate::widgets::focus_ring(ui, &look, row, ROW_RADIUS);
                    }
                    if resp.clicked() && !chosen {
                        chosen_now = Some(value.clone());
                    }
                    let name = label.to_string();
                    resp.widget_info(|| {
                        WidgetInfo::selected(egui::Role::Button, true, chosen, name.clone())
                    });
                    y += STEP;
                    if matches!(self.entries.get(i + 1), Some(Entry::Section(_))) {
                        // (With the section's title, 32 from row to row: on the scale.)
                        y += 10.0;
                    }
                }
            }
        }
        ui.set_clip_rect(outer_clip);
        if let Some(v) = chosen_now {
            *self.chosen = v;
            response.mark_changed();
        }
        if let (Some(footer), Some(size)) = (self.footer.as_mut(), footer_size) {
            // (As wide as the sidebar's inside, so a spacer in it can push to the far end.)
            let at =
                Rect::from_min_size(pos2(l, rect.bottom() - 16.0 - size.y), vec2(r - l, size.y));
            footer.show(ui, id.with("photophore-sidebar-footer"), at);
        }
        response
    }
}

/// A count as a solid badge at the row's end; returns its width.
fn badge(ui: &Ui, look: &Look, row: Rect, n: u32, rtl: bool) -> f32 {
    let t = &look.tokens;
    let digits = n.to_string();
    let w = 12.0 + 7.0 * digits.chars().count() as f32;
    let cx = if rtl {
        row.left() + 10.0 + w / 2.0
    } else {
        row.right() - 10.0 - w / 2.0
    };
    let rect = Rect::from_center_size(pos2(cx, row.center().y), vec2(w, 19.0));
    let fill = mix(t.bg, t.text, 0.78);
    ui.painter().add(egui::Shape::convex_polygon(
        outline(rect, 9.5, crate::shape::Softness::Round),
        fill,
        Stroke::NONE,
    ));
    let line = set_line(ui.ctx(), &digits, &font(11.0, true), t.bg, None);
    let at = pos2(
        rect.center().x - line.width / 2.0,
        rect.center().y - line.height / 2.0,
    );
    for (x, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        ui.painter()
            .galley(pos2(at.x + x, at.y), galley.clone(), t.bg);
    }
    crate::record::line(
        ui.ctx(),
        at,
        &line,
        t.bg,
        Some(fill),
        11.0,
        true,
        line.width,
    );
    w
}

/// Paints a set line from `start` (its reading side) centred on `cy`, cut at its far end to `room`.
#[allow(clippy::too_many_arguments)]
fn paint_line(
    ui: &Ui,
    line: &SetLine,
    start: f32,
    cy: f32,
    rtl: bool,
    ink: Color32,
    under: Color32,
    size: f32,
    strong: bool,
    room: f32,
) {
    let top = cy - line.height / 2.0;
    let (x, clip_left) = if rtl {
        (start - line.width, start - room)
    } else {
        (start, start)
    };
    let clip = Rect::from_min_size(pos2(clip_left, top), vec2(room, line.height.max(1.0)));
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(clip));
    for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
        painter.galley(pos2(x + dx, top), galley.clone(), ink);
    }
    crate::record::line(
        ui.ctx(),
        pos2(x, top),
        line,
        ink,
        Some(under),
        size,
        strong,
        room,
    );
}

impl<T: PartialEq + Clone> Piece for Sidebar<'_, T> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let width = if self.is_folded() { RAIL } else { WIDTH };
        vec2(
            width.min(max.x.max(0.0)),
            if max.y.is_finite() { max.y } else { 600.0 },
        )
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
