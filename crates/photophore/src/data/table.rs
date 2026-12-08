//! The table (row 34): Lines as the main one (rows on the page, a fine line between them,
//! the chosen row tinted, the row under the pointer washed); Hollow as the option for short
//! lists in a card or a panel (the table a well, the chosen row raised in it). Columns the app
//! defines, cells it fills; what is chosen and how it is sorted are the app's state.
//!
//! Rows are shown in the app's order (`.order(&display_to_item)`); what is chosen, the
//! keyboard's place and a row opened are items, so they stay with the data through a sort.

use std::collections::HashSet;
use std::hash::Hash;

use egui::accesskit;
use egui::{
    Align, Align2, Color32, Id, Key, Layout, Modifiers, Rect, Response, Sense, Stroke, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::palette::{contrast, mix};
use crate::text::{font_at, paint_line_in, set_line};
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
/// Hollow: how far in from the well the rows are, and the room under the last row (the
/// board's 8 with the 2 after the header in it).
const INSET: f32 = 6.0;
const HOLLOW_FOOT: f32 = 6.0;
/// The words of a cell, and of the header; the sort mark and its room.
const WORDS: f32 = 13.5;
const TITLES: f32 = 11.5;
const MARK: f32 = 13.0;
const MARK_ROOM: f32 = 20.0;
/// A cell's icon before its words: its middle from the cell's start, the words after it.
const ICON_AT: f32 = 8.0;
const ICON_WORDS: f32 = 24.0;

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
    /// Its width in points (for a growing column, the least it keeps).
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
    /// Takes the room the fixed columns leave (shared with other growing ones), never less
    /// than its width while the others still have theirs.
    pub fn grow(self) -> Self {
        Self { grow: true, ..self }
    }
}

/// What happened in a frame of the table. Rows are named by their item (the app's index).
pub struct TableResponse {
    /// A row the pointer clicked (outside its checkbox and controls).
    pub clicked_row: Option<usize>,
    /// A row opened: a double click, or Enter on the keyboard's row.
    pub opened_row: Option<usize>,
    /// What is chosen, or the sort, changed.
    pub changed: bool,
    pub response: Response,
}

/// One cell to fill: `cell.text(..)`, `cell.icon_text(..)`, `cell.number(..)`,
/// `cell.badge(..)`, `cell.icon(..)`, or anything through `cell.ui()`.
pub struct Cell<'u> {
    /// Where the row is shown (0 at the top).
    pub row: usize,
    /// Which of the app's items it is (the same as `row` without an order).
    pub item: usize,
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

    /// Words from `inset` in from the cell's start, cut where the cell ends (and the check is
    /// told so).
    fn words_from(&mut self, inset: f32, words: &str) -> Response {
        let look = crate::look(self.ui);
        let rect = self.ui.max_rect();
        let (at, anchor) = if self.rtl {
            (
                pos2(rect.right() - inset, rect.center().y),
                Align2::RIGHT_CENTER,
            )
        } else {
            (
                pos2(rect.left() + inset, rect.center().y),
                Align2::LEFT_CENTER,
            )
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
        let drawn = paint_line_in(
            &painter,
            at,
            anchor,
            words,
            WORDS,
            weight,
            look.tokens.text,
            Some(self.ground),
            (rect.width() - inset).max(0.0),
        );
        if self.column == 0 {
            *self.said = Some(words.to_owned());
        }
        self.named(drawn.intersect(rect), words)
    }

    /// Words, from the start of the cell (Strong in a chosen row's first column).
    pub fn text(&mut self, words: &str) -> Response {
        self.words_from(0.0, words)
    }

    /// A small icon (16, muted) at the start of the cell, and the words after it.
    pub fn icon_text(&mut self, icon: &str, words: &str) -> Response {
        let look = crate::look(self.ui);
        let rect = self.ui.max_rect();
        let x = if self.rtl {
            rect.right() - ICON_AT
        } else {
            rect.left() + ICON_AT
        };
        crate::icon::Icon::new(icon).paint(
            self.ui,
            Rect::from_center_size(pos2(x, rect.center().y), vec2(16.0, 16.0)),
            look.tokens.muted,
        );
        self.words_from(ICON_WORDS, words)
    }

    /// A number at the end of the cell, each digit in the room of the widest, so a column of
    /// numbers lines up by its digits; recorded whole for the check, cut where the cell ends.
    pub fn number(&mut self, figures: &str) -> Response {
        let look = crate::look(self.ui);
        let ink = look.tokens.text;
        let rect = self.ui.max_rect();
        let font = font_at(WORDS, 400);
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
        let line = set_line(self.ui.ctx(), figures, &font, ink, None);
        let top = rect.center().y - line.height / 2.0;
        let mut x = left;
        for c in figures.chars() {
            let w = room(c);
            let galley = painter.layout_no_wrap(c.to_string(), font.clone(), ink);
            painter.galley(pos2(x + (w - galley.size().x) / 2.0, top), galley, ink);
            x += w;
        }
        crate::record::line(
            self.ui.ctx(),
            pos2(left, top),
            &line,
            ink,
            Some(self.ground),
            WORDS,
            false,
            rect.width(),
        );
        let drawn = Rect::from_min_max(pos2(left, top), pos2(left + width, top + line.height));
        self.named(drawn.intersect(rect), figures)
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
            .with(("photophore-cell", self.item, self.column));
        let response = self.ui.interact(drawn, id, Sense::hover());
        let words = words.to_owned();
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words.clone()));
        response
    }
}

/// `Table::new("shows", shows.len()).column(Column::text("Show").grow()).chosen(&mut chosen).show(ui, |cell| ..)`.
pub struct Table<'a> {
    salt: u64,
    rows: usize,
    columns: Vec<Column>,
    look: TableLook,
    order: Option<&'a [usize]>,
    chosen: Option<&'a mut Vec<usize>>,
    sorted: Option<&'a mut Option<(usize, Order)>>,
    max_height: Option<f32>,
}

/// Where the keyboard is (an item), and where a run with Shift starts (an item).
#[derive(Clone, Copy, Default)]
struct Keys {
    cursor: Option<usize>,
    anchor: Option<usize>,
    /// The first row shown last frame (where the keyboard starts when it comes in).
    first_shown: usize,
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
            order: None,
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
    /// The app's order: which item each shown row is (`order[row] = item`). What is chosen
    /// and the keyboard's place are items, so they stay with the data when it is sorted.
    pub fn order(self, order: &'a [usize]) -> Self {
        Self {
            order: Some(order),
            ..self
        }
    }
    /// The items chosen: a checkbox column at the start, and a click chooses.
    pub fn chosen(self, chosen: &'a mut Vec<usize>) -> Self {
        Self {
            chosen: Some(chosen),
            ..self
        }
    }
    /// The column it is sorted by and which way: a click on a title changes it (up, down,
    /// then not sorted); the app sorts its own rows by it and gives the table `.order(..)`.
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

    /// How tall the table is drawn: its header, its rows (or what of them shows under
    /// `max_height`) and, in Hollow, the well's room around them.
    pub fn height(&self) -> f32 {
        self.heights().1
    }

    /// The rows' view and the whole table's height.
    fn heights(&self) -> (f32, f32) {
        let hollow = self.look == TableLook::Hollow;
        let inset = if hollow { INSET } else { 0.0 };
        let rows_height = self.rows as f32 * ROW;
        let around = HEAD + AFTER_HEAD + 2.0 * inset + if hollow { HOLLOW_FOOT } else { 0.0 };
        let view_height = match self.max_height {
            Some(most) if most.is_finite() => (most - around).max(ROW).min(rows_height),
            _ => rows_height,
        };
        (view_height, around + view_height)
    }

    /// The item shown in row `row`.
    fn item(&self, row: usize) -> usize {
        self.order.and_then(|o| o.get(row).copied()).unwrap_or(row)
    }
    /// Where `item` is shown, if it is.
    fn row_of(&self, item: usize) -> Option<usize> {
        match self.order {
            Some(o) => o.iter().position(|i| *i == item),
            None => (item < self.rows).then_some(item),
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
        let room = (inner.width() - start - end_room - gaps).max(0.0);
        let fixed: f32 = self
            .columns
            .iter()
            .filter(|c| !c.grow)
            .map(|c| c.width)
            .sum();
        let growers = self.columns.iter().filter(|c| c.grow).count().max(1) as f32;
        let least: f32 = self.columns.iter().map(|c| c.width).sum();
        // Room enough: the growing ones share what the fixed leave. Narrower than every
        // column's least: all shrink together, the growing ones keeping their share too.
        let (squeeze, share) = if room >= least {
            (1.0, (room - fixed) / growers)
        } else if least > 0.0 {
            (room / least, 0.0)
        } else {
            (1.0, 0.0)
        };
        let mut x = start;
        let mut spans = Vec::new();
        for c in &self.columns {
            let w = if squeeze < 1.0 {
                c.width * squeeze
            } else if c.grow {
                share.max(c.width)
            } else {
                c.width
            };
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
        let rows = self.rows;
        ui.scope_builder(
            UiBuilder::new()
                .id_salt(("photophore-table", salt))
                .accessibility_role(accesskit::Role::Table),
            |ui| {
                let id = ui.unique_id();
                ui.ctx()
                    .accesskit_node_builder(id, |node| node.set_row_count(rows));
                self.show_inside(ui, fill)
            },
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
        let rows = self.rows;
        let rows_height = rows as f32 * ROW;
        // What of the rows shows: all of them, or what fits in the most it may be.
        let (view_height, height) = self.heights();
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let ground = if hollow {
            crate::surface::surface(ui, &look, rect, 18.0, crate::surface::Role::Well, 0.0);
            t.well
        } else {
            t.bg
        };
        let inner =
            Rect::from_x_y_ranges(rect.left() + inset..=rect.right() - inset, rect.y_range());
        let (boxed, spans) = self.spans(inner, rtl);
        let mut changed = false;
        let (mut clicked_row, mut opened_row) = (None, None);
        let choosing = self.chosen.is_some();

        // What is chosen, as a set (and only the items shown, once each, when it changes).
        let shown_items =
            |table: &Table<'_>| -> HashSet<usize> { (0..rows).map(|r| table.item(r)).collect() };

        // ---- The keyboard: the table takes the focus as one ----
        let keys_id = id.with("photophore-keys");
        let keys_hit = ui.interact(rect, keys_id, Sense::focusable_noninteractive());
        let first_title = self
            .columns
            .first()
            .map(|c| c.title.clone())
            .unwrap_or_default();
        keys_hit.widget_info(|| WidgetInfo::labeled(egui::Role::Grid, true, first_title.clone()));
        let mut keys: Keys = ui.ctx().data(|d| d.get_temp(keys_id)).unwrap_or_default();
        // A cursor or anchor on an item no longer shown goes.
        if keys.cursor.is_some_and(|i| self.row_of(i).is_none()) {
            keys.cursor = None;
        }
        if keys.anchor.is_some_and(|i| self.row_of(i).is_none()) {
            keys.anchor = None;
        }
        // The arrows are the table's while it has the focus (egui would move the focus).
        ui.ctx().memory_mut(|m| {
            m.set_focus_lock_filter(
                keys_id,
                egui::EventFilter {
                    vertical_arrows: true,
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
        let focused = ui.ctx().memory(|m| m.has_focus(keys_id));
        let mut scroll_to = None;
        if rows > 0 && focused {
            // Come in from the keyboard: the first chosen row, or the first shown.
            if keys.cursor.is_none() {
                let first_chosen = self
                    .chosen
                    .as_deref()
                    .and_then(|c| c.iter().filter_map(|i| self.row_of(*i)).min());
                let row = first_chosen.unwrap_or(keys.first_shown.min(rows - 1));
                keys.cursor = Some(self.item(row));
            }
            // A page is what shows of the rows: in the table's own height, or in what of it the
            // window shows.
            let shown = view_height.min(ui.clip_rect().intersect(rect).height().max(ROW));
            let page = ((shown / ROW).floor() as usize).saturating_sub(1).max(1);
            let count = |ui: &mut Ui, modifiers: Modifiers, key: Key| {
                let mut n = 0usize;
                while ui.input_mut(|i| i.consume_key(modifiers, key)) {
                    n += 1;
                }
                n
            };
            let (sd, d, su, u) = (
                count(ui, Modifiers::SHIFT, Key::ArrowDown),
                count(ui, Modifiers::NONE, Key::ArrowDown),
                count(ui, Modifiers::SHIFT, Key::ArrowUp),
                count(ui, Modifiers::NONE, Key::ArrowUp),
            );
            let (pd, pu) = (
                count(ui, Modifiers::NONE, Key::PageDown),
                count(ui, Modifiers::NONE, Key::PageUp),
            );
            let (home, end) = (
                count(ui, Modifiers::NONE, Key::Home) > 0,
                count(ui, Modifiers::NONE, Key::End) > 0,
            );
            let space = count(ui, Modifiers::NONE, Key::Space) > 0;
            let enter = count(ui, Modifiers::NONE, Key::Enter) > 0;
            let all = count(ui, Modifiers::COMMAND, Key::A) > 0;
            // (Left and Right are claimed and do nothing in a table of rows.)
            let _ = count(ui, Modifiers::NONE, Key::ArrowLeft)
                + count(ui, Modifiers::NONE, Key::ArrowRight);
            let at = keys
                .cursor
                .and_then(|i| self.row_of(i))
                .unwrap_or(0)
                .min(rows - 1);
            let shift = sd + su > 0;
            let to = if home {
                Some(0)
            } else if end {
                Some(rows - 1)
            } else if d + sd + pd * page > 0 || u + su + pu * page > 0 {
                let down = d + sd + pd * page;
                let up = u + su + pu * page;
                Some((at + down).saturating_sub(up).min(rows - 1))
            } else {
                None
            };
            if let Some(to) = to {
                let item = self.item(to);
                keys.cursor = Some(item);
                scroll_to = Some(to);
                let from_anchor = keys.anchor.and_then(|i| self.row_of(i)).unwrap_or(at);
                let run: Vec<usize> = (from_anchor.min(to)..=from_anchor.max(to))
                    .map(|r| self.item(r))
                    .collect();
                if let Some(chosen) = self.chosen.as_deref_mut() {
                    chosen.clear();
                    if shift {
                        chosen.extend(run);
                    } else {
                        chosen.push(item);
                        keys.anchor = Some(item);
                    }
                    changed = true;
                }
            }
            let cursor = keys.cursor;
            if let Some(chosen) = self.chosen.as_deref_mut() {
                if space && let Some(c) = cursor {
                    if chosen.contains(&c) {
                        chosen.retain(|r| *r != c);
                    } else {
                        chosen.push(c);
                    }
                    changed = true;
                }
                if all {
                    chosen.clear();
                    changed = true;
                }
            }
            if all {
                let every: Vec<usize> = (0..rows).map(|r| self.item(r)).collect();
                if let Some(chosen) = self.chosen.as_deref_mut() {
                    chosen.extend(every);
                }
            }
            if enter {
                opened_row = cursor;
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
        while contrast(quiet, ground) < 4.5 && k < 1.0 {
            k += 0.05;
            quiet = mix(t.muted, t.text, k);
        }
        let sortable = self.sorted.is_some();
        for (i, (c, (a, b))) in self.columns.iter().zip(&spans).enumerate() {
            if c.title.is_empty() {
                continue;
            }
            let span = Rect::from_x_y_ranges(*a..=*b, head.y_range());
            let at_end = c.kind == ColumnKind::Number;
            let (x, anchor) = match (at_end, rtl) {
                (false, false) | (true, true) => (*a, Align2::LEFT_CENTER),
                (true, false) | (false, true) => (*b, Align2::RIGHT_CENTER),
            };
            let this_sort = self
                .sorted
                .as_deref()
                .and_then(|s| *s)
                .filter(|(j, _)| *j == i)
                .map(|(_, o)| o);
            let title_room =
                (span.width() - if this_sort.is_some() { MARK_ROOM } else { 0.0 }).max(0.0);
            let words = paint_line_in(
                &painter.with_clip_rect(span.intersect(ui.clip_rect())),
                pos2(x, head.center().y),
                anchor,
                &c.title,
                TITLES,
                620,
                quiet,
                Some(ground),
                title_room,
            );
            let title = c.title.clone();
            let hit = ui.interact(
                span,
                id.with(("photophore-title", i)),
                if sortable {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            hit.widget_info(|| WidgetInfo::labeled(egui::Role::ColumnHeader, true, title.clone()));
            if let Some(order) = this_sort {
                ui.ctx().accesskit_node_builder(hit.id, |node| {
                    node.set_sort_direction(match order {
                        Order::Up => accesskit::SortDirection::Ascending,
                        Order::Down => accesskit::SortDirection::Descending,
                    })
                });
                // The mark on the title's inner side (into its column), and within it.
                let centre = if anchor == Align2::LEFT_CENTER {
                    (words.right() + MARK_ROOM / 2.0 + 2.0).min(span.right() - MARK / 2.0)
                } else {
                    (words.left() - MARK_ROOM / 2.0 - 2.0).max(span.left() + MARK / 2.0)
                };
                let mark = match order {
                    Order::Up => "sort-up",
                    Order::Down => "sort-down",
                };
                crate::icon::Icon::new(mark).paint(
                    ui,
                    Rect::from_center_size(pos2(centre, head.center().y), vec2(MARK, MARK)),
                    quiet,
                );
            }
            if sortable {
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if hit.clicked()
                    && let Some(sorted) = self.sorted.as_deref_mut()
                {
                    // Up, then down, then not sorted.
                    *sorted = match *sorted {
                        Some((j, Order::Up)) if j == i => Some((i, Order::Down)),
                        Some((j, Order::Down)) if j == i => None,
                        _ => Some((i, Order::Up)),
                    };
                    changed = true;
                }
            }
        }
        if let Some((a, b)) = boxed {
            let items = shown_items(&self);
            if let Some(chosen) = self.chosen.as_deref_mut() {
                let set: HashSet<usize> = chosen.iter().copied().collect();
                let of_these = items.iter().filter(|i| set.contains(i)).count();
                let all = rows > 0 && of_these == items.len();
                let mut on = all;
                let mixed = of_these > 0 && !all;
                let at = Rect::from_center_size(
                    pos2(if rtl { b - BOX_AT } else { a + BOX_AT }, head.center().y),
                    vec2(24.0, 24.0),
                );
                let mut checkbox = Checkbox::new(&mut on)
                    .mixed(mixed)
                    .size(ToggleSize::Small)
                    .name("All");
                if rows == 0 {
                    checkbox = checkbox.enabled(false);
                }
                if ui.put(at, checkbox).changed() && rows > 0 {
                    chosen.clear();
                    if on {
                        let mut every: Vec<usize> = items.into_iter().collect();
                        every.sort_unstable();
                        chosen.extend(every);
                    }
                    changed = true;
                }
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
            choosing,
        };
        let rows_rect = Rect::from_min_size(
            pos2(inner.left(), head.bottom() + AFTER_HEAD),
            vec2(inner.width(), view_height),
        );
        let mut at = RowsAt {
            keys: &mut keys,
            keys_id,
            focused,
            scroll_to,
            cursor_node: None,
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
                    let (c, k, o) =
                        self.draw_rows(ui, &frame, &mut at, all.top(), first..last, &mut fill);
                    changed |= c;
                    clicked_row = clicked_row.or(k);
                    opened_row = opened_row.or(o);
                });
        } else {
            let clip = ui.clip_rect();
            let first =
                (((clip.top() - rows_rect.top()) / ROW).floor().max(0.0) as usize).min(rows);
            let last =
                (((clip.bottom() - rows_rect.top()) / ROW).ceil().max(0.0) as usize).min(rows);
            let (c, k, o) =
                self.draw_rows(ui, &frame, &mut at, rows_rect.top(), first..last, &mut fill);
            changed |= c;
            clicked_row = clicked_row.or(k);
            opened_row = opened_row.or(o);
        }
        // Screen readers hear the row the keyboard is on.
        if let Some(node) = at.cursor_node {
            ui.ctx()
                .accesskit_node_builder(keys_id, |n| n.set_active_descendant(node));
        }
        // What is chosen: only items shown, each once (when the choice changed).
        if changed {
            let items = shown_items(&self);
            if let Some(chosen) = self.chosen.as_deref_mut() {
                let mut seen = HashSet::new();
                chosen.retain(|i| items.contains(i) && seen.insert(*i));
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(keys_id, keys));
        TableResponse {
            clicked_row,
            opened_row,
            changed,
            response,
        }
    }

    /// Draws the rows in `range` (shown rows), the first of all at `top`; what changed, a row
    /// clicked and a row opened (items).
    fn draw_rows<R>(
        &mut self,
        ui: &mut Ui,
        f: &RowsFrame,
        at: &mut RowsAt<'_>,
        top: f32,
        range: std::ops::Range<usize>,
        fill: &mut impl FnMut(&mut Cell<'_>) -> R,
    ) -> (bool, Option<usize>, Option<usize>) {
        let (t, rtl) = (f.look.tokens, f.look.rtl);
        let painter = ui.painter().clone();
        let (mut changed, mut clicked, mut opened) = (false, None, None);
        at.keys.first_shown = range.start;
        // The row moved to by the keyboard comes into sight (drawn or not), at once with
        // reduced motion.
        if let Some(row) = at.scroll_to.take() {
            let r = Rect::from_min_size(pos2(f.left, top + row as f32 * ROW), vec2(f.width, ROW));
            if f.look.reduced_motion {
                ui.scroll_to_rect_animation(r, None, egui::style::ScrollAnimation::none());
            } else {
                ui.scroll_to_rect(r, None);
            }
        }
        let chosen_set: HashSet<usize> = self
            .chosen
            .as_deref()
            .map(|c| c.iter().copied().collect())
            .unwrap_or_default();
        for row in range {
            let item = self.item(row);
            let r = Rect::from_min_size(pos2(f.left, top + row as f32 * ROW), vec2(f.width, ROW));
            let is_chosen = chosen_set.contains(&item);
            // The row: a Ui screen readers know as a row, holding its box and its cells.
            let mut row_ui = ui.new_child(
                UiBuilder::new()
                    .id_salt(("photophore-row", item))
                    .max_rect(r)
                    .accessibility_role(accesskit::Role::Row),
            );
            // (Clicks, but not a tab stop of its own: the table is one.)
            let hit = row_ui.interact(r, f.id.with(("row", item)), Sense::CLICK);
            let behind = match (f.hollow, is_chosen, hit.contains_pointer()) {
                (false, true, _) => {
                    painter.rect_filled(r, 0.0, f.tint);
                    f.tint
                }
                (false, false, true) => {
                    painter.rect_filled(r, 0.0, f.wash);
                    f.wash
                }
                (true, true, _) => {
                    crate::surface::surface(
                        ui,
                        &f.look,
                        r,
                        11.0,
                        crate::surface::Role::Raised,
                        0.0,
                    );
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
            if hit.double_clicked() {
                opened = Some(item);
            }
            if hit.clicked() {
                clicked = Some(item);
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
                let from = at.keys.anchor.and_then(|i| self.row_of(i)).unwrap_or(row);
                let run: Vec<usize> = (from.min(row)..=from.max(row))
                    .map(|r| self.item(r))
                    .collect();
                if let Some(chosen) = self.chosen.as_deref_mut() {
                    if modifiers.shift {
                        chosen.clear();
                        chosen.extend(run);
                    } else if modifiers.command {
                        if chosen.contains(&item) {
                            chosen.retain(|r| *r != item);
                        } else {
                            chosen.push(item);
                        }
                        at.keys.anchor = Some(item);
                    } else {
                        chosen.clear();
                        chosen.push(item);
                        at.keys.anchor = Some(item);
                    }
                    changed = true;
                }
                at.keys.cursor = Some(item);
                ui.ctx().memory_mut(|m| m.request_focus(at.keys_id));
            }
            if at.focused && at.keys.cursor == Some(item) {
                crate::widgets::focus_ring(
                    ui,
                    &f.look,
                    r.shrink(2.0),
                    if f.hollow { 11.0 } else { 4.0 },
                );
                at.cursor_node = Some(row_ui.unique_id().accesskit_id());
            }
            if let (Some(chosen), Some((a, b))) = (self.chosen.as_deref_mut(), f.boxed) {
                let mut on = is_chosen;
                let box_at = Rect::from_center_size(
                    pos2(if rtl { b - BOX_AT } else { a + BOX_AT }, r.center().y),
                    vec2(24.0, 24.0),
                );
                if row_ui
                    .put(
                        box_at,
                        Checkbox::new(&mut on)
                            .size(ToggleSize::Small)
                            .name("Choose"),
                    )
                    .changed()
                {
                    if on {
                        chosen.push(item);
                    } else {
                        chosen.retain(|c| *c != item);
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
                let mut inside = row_ui.new_child(
                    UiBuilder::new()
                        .id_salt(("photophore-cell", column))
                        .max_rect(cell_rect)
                        .layout(layout)
                        .accessibility_role(accesskit::Role::Cell),
                );
                inside.set_clip_rect(cell_rect.intersect(ui.clip_rect()));
                let mut cell = Cell {
                    row,
                    item,
                    column,
                    chosen: is_chosen,
                    ui: &mut inside,
                    ground: behind,
                    rtl,
                    said: &mut said,
                };
                fill(&mut cell);
            }
            // The row for screen readers: its first column's words, its place, and (when the
            // table chooses) whether it is chosen.
            let name = said.unwrap_or_else(|| format!("{}", row + 1));
            let choosing = f.choosing;
            ui.ctx().accesskit_node_builder(row_ui.unique_id(), |node| {
                node.set_label(name);
                node.set_row_index(row);
                if choosing {
                    node.set_selected(is_chosen);
                }
            });
        }
        (changed, clicked, opened)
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
    choosing: bool,
}

/// The keyboard's state while the rows are drawn.
struct RowsAt<'k> {
    keys: &'k mut Keys,
    keys_id: Id,
    focused: bool,
    scroll_to: Option<usize>,
    /// The node of the row the keyboard is on.
    cursor_node: Option<accesskit::NodeId>,
}
