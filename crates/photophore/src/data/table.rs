//! The table (row 34): Lines as the main one (rows on the page, a fine line between them,
//! the chosen row tinted, the row under the pointer washed); Hollow as the option for short
//! lists in a card or a panel (the table a well, the chosen row raised in it). Columns the app
//! defines, cells it fills; what is chosen and how it is sorted are the app's state.

use std::hash::Hash;

use egui::{
    Align, Align2, Color32, Id, Key, Layout, Modifiers, Rect, Response, Sense, Stroke, Ui,
    UiBuilder, pos2, vec2,
};

use crate::palette::mix;
use crate::surface::{Role, surface};
use crate::text::paint_line;
use crate::widgets::{Badge, ButtonRole, Checkbox, ControlSize, IconButton, ToggleSize, Tone};

/// A row's height, the header's, and the room after it.
const ROW: f32 = 44.0;
const HEAD: f32 = 34.0;
const AFTER_HEAD: f32 = 2.0;
/// The checkbox's column (its box's middle 20 from the start), the room between columns, the
/// room at either end without a box or an action, an action's column.
const BOX_COLUMN: f32 = 42.0;
const BOX_AT: f32 = 20.0;
const GAP: f32 = 12.0;
const EDGE: f32 = 16.0;
const ACTION: f32 = 32.0;
/// Hollow: how far in from the well the rows are.
const INSET: f32 = 6.0;
/// The words of a cell, and of the header.
const WORDS: f32 = 13.5;
const TITLES: f32 = 11.5;

/// A column's span across the table, from its left to its right in points.
type Span = (f32, f32);

/// Lines (the main look) or Hollow (a short list in a card or panel).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableLook {
    #[default]
    Lines,
    Hollow,
}

/// Which way a column is sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Largest or last first (the mark points down).
    Down,
    /// Smallest or first first.
    Up,
}

/// What a column holds, which decides where its cells sit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    /// Words, from the start.
    Text,
    /// Numbers, at the end, each digit in the room of the widest.
    Number,
    /// A badge, from the start.
    Badge,
    /// An action icon, in the middle of a narrow column at the end.
    Action,
}

/// A column: `Column::text("Show").grow()`, `Column::number("BPM").width(70.0)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    title: String,
    kind: ColumnKind,
    width: f32,
    grow: bool,
}

impl Column {
    fn of(title: &str, kind: ColumnKind, width: f32) -> Self {
        Self {
            title: title.to_owned(),
            kind,
            width,
            grow: false,
        }
    }
    pub fn text(title: &str) -> Self {
        Self::of(title, ColumnKind::Text, 120.0)
    }
    pub fn number(title: &str) -> Self {
        Self::of(title, ColumnKind::Number, 70.0)
    }
    pub fn badge(title: &str) -> Self {
        Self::of(title, ColumnKind::Badge, 100.0)
    }
    /// A narrow column of an action icon (the "more" of a row), without a title.
    pub fn action() -> Self {
        Self::of("", ColumnKind::Action, ACTION)
    }
    /// Its width in points.
    pub fn width(self, width: f32) -> Self {
        Self {
            width: if width.is_finite() {
                width.max(0.0)
            } else {
                0.0
            },
            ..self
        }
    }
    /// Takes the room the fixed columns leave (shared with other growing ones).
    pub fn grow(self) -> Self {
        Self { grow: true, ..self }
    }
}

/// What happened in a frame of the table.
pub struct TableResponse {
    /// A row the pointer clicked (outside its checkbox and controls).
    pub clicked_row: Option<usize>,
    /// What is chosen, or the sort, changed.
    pub changed: bool,
    pub response: Response,
}

/// One cell to fill: `cell.text(..)`, `cell.number(..)`, `cell.badge(..)`, `cell.icon(..)`, or
/// anything through `cell.ui()`.
pub struct Cell<'u> {
    pub row: usize,
    pub column: usize,
    /// The row is chosen (its first words are strong).
    pub chosen: bool,
    ui: &'u mut Ui,
    ground: Color32,
    rtl: bool,
    /// The row's words for screen readers: its first column's text.
    said: &'u mut Option<String>,
}

impl Cell<'_> {
    /// The cell's own Ui, laid from where its column's kind starts.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }

    /// Words, from the start of the cell (Strong in a chosen row's first column).
    pub fn text(&mut self, words: &str) -> Response {
        let look = crate::look(self.ui);
        let rect = self.ui.max_rect();
        let (at, anchor) = if self.rtl {
            (pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER)
        } else {
            (pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER)
        };
        let weight = if self.chosen && self.column == 0 {
            700
        } else {
            400
        };
        let painter = self
            .ui
            .painter()
            .with_clip_rect(rect.intersect(self.ui.clip_rect()));
        let drawn = paint_line(
            &painter,
            at,
            anchor,
            words,
            WORDS,
            weight,
            look.tokens.text,
            Some(self.ground),
        );
        if self.column == 0 {
            *self.said = Some(words.to_owned());
        }
        self.named(drawn, words)
    }

    /// A number at the end of the cell, each digit in the room of the widest, so a column of
    /// numbers lines up by its digits.
    pub fn number(&mut self, figures: &str) -> Response {
        let look = crate::look(self.ui);
        let rect = self.ui.max_rect();
        let font = crate::text::font_at(WORDS, 400);
        let advance = |c: char| self.ui.ctx().fonts_mut(|f| f.glyph_width(&font, c));
        let digit = ('0'..='9').map(advance).fold(0.0, f32::max);
        let room = |c: char| {
            if c.is_ascii_digit() {
                digit
            } else {
                advance(c)
            }
        };
        let width: f32 = figures.chars().map(room).sum();
        // The end of the cell: the right in English, the left in Hebrew.
        let left = if self.rtl {
            rect.left()
        } else {
            rect.right() - width
        };
        let painter = self
            .ui
            .painter()
            .with_clip_rect(rect.intersect(self.ui.clip_rect()));
        let mut x = left;
        for c in figures.chars() {
            let w = room(c);
            paint_line(
                &painter,
                pos2(x + w / 2.0, rect.center().y),
                Align2::CENTER_CENTER,
                &c.to_string(),
                WORDS,
                400,
                look.tokens.text,
                Some(self.ground),
            );
            x += w;
        }
        let drawn = Rect::from_min_max(
            pos2(left, rect.center().y - WORDS * 0.7),
            pos2(left + width, rect.center().y + WORDS * 0.7),
        );
        self.named(drawn, figures)
    }

    /// A solid badge (20 high) from the start of the cell.
    pub fn badge(&mut self, words: &str, tone: Tone) -> Response {
        self.ui.add(Badge::new(words).tone(tone).height(20.0))
    }

    /// A quiet action icon in the middle of the cell, read as `label`.
    pub fn icon(&mut self, name: &str, label: &str) -> Response {
        let rect = self.ui.max_rect();
        let side = ControlSize::Small.height();
        self.ui.put(
            Rect::from_center_size(rect.center(), vec2(side, side)),
            IconButton::new(name, label)
                .size(ControlSize::Small)
                .role(ButtonRole::Quiet),
        )
    }

    /// Words painted at `drawn`, read aloud as `words`.
    fn named(&mut self, drawn: Rect, words: &str) -> Response {
        let id = self
            .ui
            .scope_id()
            .with(("photophore-cell", self.row, self.column));
        let response = self.ui.interact(drawn, id, Sense::hover());
        let words = words.to_owned();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words.clone()));
        response
    }
}

/// `Table::new("shows", shows.len()).column(Column::text("Show").grow()).chosen(&mut chosen).show(ui, |cell| ..)`.
pub struct Table<'a> {
    salt: u64,
    rows: usize,
    columns: Vec<Column>,
    look: TableLook,
    chosen: Option<&'a mut Vec<usize>>,
    sorted: Option<&'a mut Option<(usize, Order)>>,
    max_height: Option<f32>,
}

impl<'a> Table<'a> {
    pub fn new(id_salt: impl Hash, rows: usize) -> Self {
        Self {
            salt: {
                use std::hash::Hasher;
                let mut h = std::collections::hash_map::DefaultHasher::new();
                id_salt.hash(&mut h);
                h.finish()
            },
            rows,
            columns: Vec::new(),
            look: TableLook::Lines,
            chosen: None,
            sorted: None,
            max_height: None,
        }
    }
    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }
    pub fn look(self, look: TableLook) -> Self {
        Self { look, ..self }
    }
    /// The rows chosen (their numbers): a checkbox column at the start, and a click chooses.
    pub fn chosen(self, chosen: &'a mut Vec<usize>) -> Self {
        Self {
            chosen: Some(chosen),
            ..self
        }
    }
    /// The column it is sorted by and which way: a click on a title changes it; the app sorts
    /// its own rows by it.
    pub fn sorted(self, sorted: &'a mut Option<(usize, Order)>) -> Self {
        Self {
            sorted: Some(sorted),
            ..self
        }
    }
    /// At most this tall; the rows scroll under the header.
    pub fn max_height(self, height: f32) -> Self {
        Self {
            max_height: Some(height),
            ..self
        }
    }

    /// Each column's span across `inner` (from the reading start), as (from, to) in points.
    fn spans(&self, inner: Rect, rtl: bool) -> (Option<Span>, Vec<Span>) {
        let has_box = self.chosen.is_some();
        let start = if has_box { BOX_COLUMN } else { EDGE };
        let ends_in_action = self
            .columns
            .last()
            .is_some_and(|c| c.kind == ColumnKind::Action);
        let end_room = if ends_in_action { 0.0 } else { EDGE };
        let gaps = GAP * self.columns.len().saturating_sub(1) as f32;
        let fixed: f32 = self
            .columns
            .iter()
            .filter(|c| !c.grow)
            .map(|c| c.width)
            .sum();
        let growers = self.columns.iter().filter(|c| c.grow).count().max(1) as f32;
        let room = (inner.width() - start - end_room - gaps).max(0.0);
        let free = (room - fixed).max(0.0) / growers;
        // Narrower than its fixed columns: they shrink together, the growing ones to nothing.
        let squeeze = if fixed > room && fixed > 0.0 {
            room / fixed
        } else {
            1.0
        };
        let mut x = start;
        let mut spans = Vec::new();
        for c in &self.columns {
            let w = if c.grow { free } else { c.width * squeeze };
            spans.push((x, x + w));
            x += w + GAP;
        }
        let from_start = |(a, b): (f32, f32)| -> (f32, f32) {
            if rtl {
                (inner.right() - b, inner.right() - a)
            } else {
                (inner.left() + a, inner.left() + b)
            }
        };
        let boxed = has_box.then(|| from_start((0.0, BOX_COLUMN)));
        (boxed, spans.into_iter().map(from_start).collect())
    }

    pub fn show<R>(self, ui: &mut Ui, fill: impl FnMut(&mut Cell<'_>) -> R) -> TableResponse {
        // In a Ui that screen readers know as a table, so its rows are the table's.
        let salt = self.salt;
        ui.scope_builder(
            UiBuilder::new()
                .id_salt(("photophore-table", salt))
                .accessibility_role(egui::accesskit::Role::Table),
            |ui| self.show_inside(ui, fill),
        )
        .inner
    }

    fn show_inside<R>(
        mut self,
        ui: &mut Ui,
        mut fill: impl FnMut(&mut Cell<'_>) -> R,
    ) -> TableResponse {
        let id: Id = ui.make_persistent_id(("photophore-table", self.salt));
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let night = look.night;
        let hollow = self.look == TableLook::Hollow;
        let inset = if hollow { INSET } else { 0.0 };
        let width = ui.available_width();
        let rows_height = self.rows as f32 * ROW;
        let around = HEAD + AFTER_HEAD + 2.0 * inset + if hollow { 8.0 } else { 0.0 };
        // What of the rows shows: all of them, or what fits in the most it may be.
        let view_height = match self.max_height {
            Some(most) if most.is_finite() => (most - around).max(ROW).min(rows_height),
            _ => rows_height,
        };
        let height = around + view_height;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let ground = if hollow {
            surface(ui, &look, rect, 18.0, Role::Well, 0.0);
            t.well
        } else {
            t.bg
        };
        let inner =
            Rect::from_x_y_ranges(rect.left() + inset..=rect.right() - inset, rect.y_range());
        let (boxed, spans) = self.spans(inner, rtl);
        let mut changed = false;
        let mut clicked_row = None;

        // ---- The keyboard: the table takes the focus as one ----
        let keys_id = id.with("photophore-keys");
        ui.interact(rect, keys_id, Sense::focusable_noninteractive());
        let mut keys: Keys = ui.ctx().data(|d| d.get_temp(keys_id)).unwrap_or_default();
        let rows = self.rows;
        keys.cursor = keys.cursor.filter(|_| rows > 0).map(|c| c.min(rows - 1));
        keys.anchor = keys.anchor.filter(|_| rows > 0).map(|c| c.min(rows - 1));
        let mut scroll_to = None;
        // The arrows are the table's while it has the focus (egui would move the focus with them).
        ui.ctx().memory_mut(|m| {
            m.set_focus_lock_filter(
                keys_id,
                egui::EventFilter {
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        if rows > 0 && ui.ctx().memory(|m| m.has_focus(keys_id)) {
            let (shift_down, down, shift_up, up, space, all) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::SHIFT, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::SHIFT, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::Space),
                    i.consume_key(Modifiers::COMMAND, Key::A),
                )
            });
            let at = keys.cursor.unwrap_or(0);
            let moved = if down || shift_down {
                Some((at + usize::from(keys.cursor.is_some())).min(rows - 1))
            } else if up || shift_up {
                Some(at.saturating_sub(1))
            } else {
                None
            };
            if let Some(to) = moved {
                keys.cursor = Some(to);
                scroll_to = Some(to);
                if let Some(chosen) = self.chosen.as_deref_mut() {
                    if shift_down || shift_up {
                        let from = keys.anchor.unwrap_or(at);
                        chosen.clear();
                        chosen.extend(from.min(to)..=from.max(to));
                    } else {
                        chosen.clear();
                        chosen.push(to);
                        keys.anchor = Some(to);
                    }
                    changed = true;
                }
            }
            if let Some(chosen) = self.chosen.as_deref_mut() {
                if space && let Some(c) = keys.cursor {
                    if chosen.contains(&c) {
                        chosen.retain(|r| *r != c);
                    } else {
                        chosen.push(c);
                    }
                    changed = true;
                }
                if all {
                    chosen.clear();
                    chosen.extend(0..rows);
                    changed = true;
                }
            }
        }

        // ---- The header ----
        let head = Rect::from_min_size(
            pos2(inner.left(), rect.top() + inset),
            vec2(inner.width(), HEAD),
        );
        let painter = ui.painter().clone();
        // The titles' quiet ink, deepened toward the text where it would not read at 4.5:1
        // (muted on the well by day).
        let mut quiet = t.muted;
        let mut k = 0.0;
        while crate::palette::contrast(quiet, ground) < 4.5 && k < 1.0 {
            k += 0.05;
            quiet = mix(t.muted, t.text, k);
        }
        for (i, (c, (a, b))) in self.columns.iter().zip(&spans).enumerate() {
            if c.title.is_empty() {
                continue;
            }
            let at_end = c.kind == ColumnKind::Number;
            let (x, anchor) = match (at_end, rtl) {
                (false, false) | (true, true) => (*a, Align2::LEFT_CENTER),
                (true, false) | (false, true) => (*b, Align2::RIGHT_CENTER),
            };
            let words = paint_line(
                &painter,
                pos2(x, head.center().y),
                anchor,
                &c.title,
                TITLES,
                620,
                quiet,
                Some(ground),
            );
            let span = Rect::from_x_y_ranges(*a..=*b, head.y_range());
            let title = c.title.clone();
            let hit = ui.interact(span, id.with(("photophore-title", i)), Sense::click());
            hit.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::ColumnHeader, true, title.clone())
            });
            if let Some(sorted) = self.sorted.as_deref_mut() {
                // Up, then down, then not sorted.
                if hit.clicked() {
                    *sorted = match *sorted {
                        Some((j, Order::Up)) if j == i => Some((i, Order::Down)),
                        Some((j, Order::Down)) if j == i => None,
                        _ => Some((i, Order::Up)),
                    };
                    changed = true;
                }
                if let Some((j, order)) = *sorted
                    && j == i
                {
                    // The mark after the title, on its reading side.
                    let toward = if rtl { -1.0 } else { 1.0 };
                    let after = if rtl { words.left() } else { words.right() };
                    let mark = match order {
                        Order::Up => "sort-up",
                        Order::Down => "sort-down",
                    };
                    crate::icon::Icon::new(mark).paint(
                        ui,
                        Rect::from_center_size(
                            pos2(after + toward * 12.0, head.center().y),
                            vec2(13.0, 13.0),
                        ),
                        quiet,
                    );
                }
            }
        }
        if let (Some(chosen), Some((a, b))) = (self.chosen.as_deref_mut(), boxed) {
            let all = self.rows > 0 && chosen.len() >= self.rows;
            let mut on = all;
            let mixed = !chosen.is_empty() && !all;
            let at = Rect::from_center_size(
                pos2(if rtl { b - BOX_AT } else { a + BOX_AT }, head.center().y),
                vec2(24.0, 24.0),
            );
            if ui
                .put(
                    at,
                    Checkbox::new(&mut on)
                        .mixed(mixed)
                        .size(ToggleSize::Small)
                        .name("All"),
                )
                .changed()
            {
                chosen.clear();
                if on {
                    chosen.extend(0..self.rows);
                }
                changed = true;
            }
        }
        if !hollow {
            painter.line_segment(
                [head.left_bottom(), head.right_bottom()],
                Stroke::new(1.0, t.line),
            );
        }

        // ---- The rows: only those that show ----
        let frame = RowsFrame {
            id,
            look,
            hollow,
            ground,
            tint: mix(ground, t.accent, 0.12 + 0.08 * night),
            wash: mix(ground, t.text, if hollow { 0.07 } else { 0.06 }),
            boxed,
            spans: spans.clone(),
            left: inner.left(),
            width: inner.width(),
        };
        let rows_rect = Rect::from_min_size(
            pos2(inner.left(), head.bottom() + AFTER_HEAD),
            vec2(inner.width(), view_height),
        );
        let focused = ui.ctx().memory(|m| m.has_focus(keys_id));
        let mut at = RowsAt {
            keys: &mut keys,
            keys_id,
            focused,
            scroll_to,
        };
        if self.max_height.is_some() {
            let mut area = ui.new_child(UiBuilder::new().max_rect(rows_rect));
            egui::ScrollArea::vertical()
                .id_salt(id.with("photophore-rows"))
                .max_height(view_height)
                .auto_shrink([false, false])
                .show_viewport(&mut area, |ui, viewport| {
                    let (all, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), rows_height),
                        Sense::hover(),
                    );
                    let first = ((viewport.top() / ROW).floor().max(0.0) as usize).min(rows);
                    let last = ((viewport.bottom() / ROW).ceil().max(0.0) as usize).min(rows);
                    let (c, k) =
                        self.draw_rows(ui, &frame, &mut at, all.top(), first..last, &mut fill);
                    changed |= c;
                    clicked_row = clicked_row.or(k);
                });
        } else {
            let clip = ui.clip_rect();
            let first =
                (((clip.top() - rows_rect.top()) / ROW).floor().max(0.0) as usize).min(rows);
            let last =
                (((clip.bottom() - rows_rect.top()) / ROW).ceil().max(0.0) as usize).min(rows);
            let (c, k) =
                self.draw_rows(ui, &frame, &mut at, rows_rect.top(), first..last, &mut fill);
            changed |= c;
            clicked_row = clicked_row.or(k);
        }
        ui.ctx().data_mut(|d| d.insert_temp(keys_id, keys));
        TableResponse {
            clicked_row,
            changed,
            response,
        }
    }

    /// Draws the rows in `range`, the first of all at `top`; what changed, and a row clicked.
    fn draw_rows<R>(
        &mut self,
        ui: &mut Ui,
        f: &RowsFrame,
        at: &mut RowsAt<'_>,
        top: f32,
        range: std::ops::Range<usize>,
        fill: &mut impl FnMut(&mut Cell<'_>) -> R,
    ) -> (bool, Option<usize>) {
        let (t, rtl) = (f.look.tokens, f.look.rtl);
        let painter = ui.painter().clone();
        let (mut changed, mut clicked) = (false, None);
        // The row moved to by the keyboard comes into sight (drawn or not).
        if let Some(row) = at.scroll_to.take() {
            let r = Rect::from_min_size(pos2(f.left, top + row as f32 * ROW), vec2(f.width, ROW));
            ui.scroll_to_rect(r, None);
        }
        for row in range {
            let r = Rect::from_min_size(pos2(f.left, top + row as f32 * ROW), vec2(f.width, ROW));
            let is_chosen = self.chosen.as_deref().is_some_and(|c| c.contains(&row));
            let hit = ui.interact(r, f.id.with(("row", row)), Sense::click());
            let behind = match (f.hollow, is_chosen, hit.hovered()) {
                (false, true, _) => {
                    painter.rect_filled(r, 0.0, f.tint);
                    f.tint
                }
                (false, false, true) => {
                    painter.rect_filled(r, 0.0, f.wash);
                    f.wash
                }
                (true, true, _) => {
                    surface(ui, &f.look, r, 11.0, Role::Raised, 0.0);
                    t.raised
                }
                (true, false, true) => {
                    painter.add(egui::Shape::convex_polygon(
                        crate::shape::outline(r, 11.0, f.look.softness),
                        f.wash,
                        Stroke::NONE,
                    ));
                    f.wash
                }
                _ => f.ground,
            };
            if !f.hollow && row + 1 < self.rows {
                painter.line_segment(
                    [r.left_bottom(), r.right_bottom()],
                    Stroke::new(1.0, t.line.gamma_multiply(0.7)),
                );
            }
            if hit.clicked() {
                clicked = Some(row);
                // A click chooses the row alone; with Cmd (Ctrl) adds or lets it go; with Shift
                // takes the run from the last one clicked.
                let modifiers = ui.input(|i| {
                    i.events
                        .iter()
                        .rev()
                        .find_map(|e| match e {
                            egui::Event::PointerButton { modifiers, .. } => Some(*modifiers),
                            _ => None,
                        })
                        .unwrap_or(i.modifiers)
                });
                if let Some(chosen) = self.chosen.as_deref_mut() {
                    if modifiers.shift {
                        let from = at.keys.anchor.unwrap_or(row);
                        chosen.clear();
                        chosen.extend(from.min(row)..=from.max(row));
                    } else if modifiers.command {
                        if chosen.contains(&row) {
                            chosen.retain(|r| *r != row);
                        } else {
                            chosen.push(row);
                        }
                        at.keys.anchor = Some(row);
                    } else {
                        chosen.clear();
                        chosen.push(row);
                        at.keys.anchor = Some(row);
                    }
                    changed = true;
                }
                at.keys.cursor = Some(row);
                ui.ctx().memory_mut(|m| m.request_focus(at.keys_id));
            }
            if at.focused && at.keys.cursor == Some(row) {
                crate::widgets::focus_ring(
                    ui,
                    &f.look,
                    r.shrink(2.0),
                    if f.hollow { 11.0 } else { 4.0 },
                );
            }
            if let (Some(chosen), Some((a, b))) = (self.chosen.as_deref_mut(), f.boxed) {
                let mut on = is_chosen;
                let at = Rect::from_center_size(
                    pos2(if rtl { b - BOX_AT } else { a + BOX_AT }, r.center().y),
                    vec2(24.0, 24.0),
                );
                if ui
                    .put(
                        at,
                        Checkbox::new(&mut on)
                            .size(ToggleSize::Small)
                            .name("Choose"),
                    )
                    .changed()
                {
                    if on {
                        chosen.push(row);
                    } else {
                        chosen.retain(|c| *c != row);
                    }
                    changed = true;
                }
            }
            let mut said = None;
            for (column, (c, (a, b))) in self.columns.iter().zip(&f.spans).enumerate() {
                let cell_rect = Rect::from_x_y_ranges(*a..=*b, r.y_range());
                let layout = match (c.kind, rtl) {
                    (ColumnKind::Number, false)
                    | (ColumnKind::Text | ColumnKind::Badge | ColumnKind::Action, true) => {
                        Layout::right_to_left(Align::Center)
                    }
                    _ => Layout::left_to_right(Align::Center),
                };
                let mut inside = ui.new_child(
                    UiBuilder::new()
                        .id_salt(("photophore-cell", row, column))
                        .max_rect(cell_rect)
                        .layout(layout),
                );
                inside.set_clip_rect(cell_rect.intersect(ui.clip_rect()));
                let mut cell = Cell {
                    row,
                    column,
                    chosen: is_chosen,
                    ui: &mut inside,
                    ground: behind,
                    rtl,
                    said: &mut said,
                };
                fill(&mut cell);
            }
            // The row for screen readers: its first column's words, and whether it is chosen.
            let name = said.unwrap_or_else(|| format!("{}", row + 1));
            let is_chosen = self.chosen.as_deref().is_some_and(|c| c.contains(&row));
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Row, true, name.clone()));
            // (Chosen as screen readers know rows: selected, not toggled as egui would have it.)
            ui.ctx()
                .accesskit_node_builder(hit.id, |node| node.set_selected(is_chosen));
        }
        (changed, clicked)
    }
}

/// What every row is drawn with.
struct RowsFrame {
    id: Id,
    look: crate::theme::Look,
    hollow: bool,
    ground: Color32,
    tint: Color32,
    wash: Color32,
    boxed: Option<Span>,
    spans: Vec<Span>,
    left: f32,
    width: f32,
}

/// Where the keyboard is: the row it is on, and where a run with Shift starts.
#[derive(Clone, Copy, Default)]
struct Keys {
    cursor: Option<usize>,
    anchor: Option<usize>,
}

/// The keyboard's state while the rows are drawn.
struct RowsAt<'k> {
    keys: &'k mut Keys,
    keys_id: Id,
    focused: bool,
    scroll_to: Option<usize>,
}
