//! A text field that reads from the right where the text does.
//!
//! Moved from Noctiluca (`techno-viz/src/ui/rtl.rs`). The field keeps the text
//! as typed and draws each line in reading order: a Hebrew line from the
//! field's right edge, a Latin one from its left. The cursor, the arrows, a
//! click and the selection all go through the map between the order typed and
//! the order drawn. It draws itself as the Well, its text in the scale.

use egui::{Rect, Response, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

use super::bidi::{steers, visual_map};
use super::edit::{Edit, Pin, Stops, beside, nearest, stops, wrap};
use super::runs::{draw_runs, paint_text};
use super::style::{TextStyle, install_fonts};
use crate::feedback::Outcome;
use crate::palette::mix;
use crate::shape::outline;
use crate::surface::{Role, surface};

/// A field of one line: the Well's height.
const ONE_LINE: f32 = 44.0;
/// The Well's corner (0.30 of its height).
const RADIUS: f32 = 13.2;
/// Room between the Well's edge and the text.
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 10.0;

/// A row laid out: its stretches as egui draws them, and where each of its letters stands.
struct Laid {
    /// Where the row starts in the whole text, in letters, and how many it has.
    start: usize,
    len: usize,
    /// A row that ends where its line wraps: the place after its last letter is the next row's first.
    soft: bool,
    /// The stretches, each with how far from the row's left end it starts.
    runs: Vec<(f32, std::sync::Arc<egui::Galley>)>,
    /// For each place on the screen, left to right: how far from the row's left end it starts, and how wide it is.
    slots: Vec<(f32, f32)>,
    /// For each typed letter of the row: its place on the screen.
    place: Vec<usize>,
    stops: Stops,
    from_right: bool,
    width: f32,
}

impl Laid {
    /// A place of this row as a place in the whole text. (The place after a wrapped row's last letter
    /// belongs to the next row, so the last place of such a row is before its closing space.)
    fn place_in(&self, at: usize) -> usize {
        self.start
            + if self.soft && at >= self.len && self.len > 0 {
                self.len - 1
            } else {
                at.min(self.len)
            }
    }
}

/// The row a place of the text is on, and how far along it.
fn row_of(laid: &[Laid], at: usize) -> (usize, usize) {
    let row = laid.iter().rposition(|l| l.start <= at).unwrap_or(0);
    (row, at.saturating_sub(laid[row].start).min(laid[row].len))
}

/// Lays a row out as egui draws it. egui sets a Hebrew word from the
/// right by itself; the row is handed to it a stretch at a time, in the
/// order the stretches stand, so each stretch's own width is egui's and
/// the places of the letters inside it are worked out from that.
/// `from_right` is given for a row of a line that wraps: how its line is set.
fn lay_line(
    ui: &Ui,
    letters: &[char],
    start: usize,
    font: &egui::FontId,
    colour: egui::Color32,
    from_right: Option<bool>,
) -> Laid {
    let line: String = letters.iter().collect();
    let map = visual_map(&line, from_right);
    let (mut runs, mut widths, mut x) = (Vec::new(), Vec::with_capacity(letters.len()), 0.0f32);
    for run in draw_runs(&line, &map) {
        let galley = ui
            .painter()
            .layout_no_wrap(run.text.clone(), font.clone(), colour);
        let wide = galley.size().x.max(0.0);
        // Each letter's share of the stretch: its own width, the shares made to add up to the stretch as laid out.
        let own: Vec<f32> = match galley
            .rows
            .first()
            .filter(|r| !run.hebrew && r.row.glyphs.len() == run.places.len())
        {
            Some(row) => row
                .row
                .glyphs
                .iter()
                .map(|g| g.advance_width.max(0.0))
                .collect(),
            None => run
                .places
                .iter()
                .map(|typed| {
                    // (A mark that only steers direction is not drawn and takes no room.)
                    if steers(letters[*typed]) {
                        0.0
                    } else {
                        ui.fonts_mut(|f| f.glyph_width(font, letters[*typed]))
                            .max(0.0)
                    }
                })
                .collect(),
        };
        let sum: f32 = own.iter().sum();
        widths.extend(own.iter().map(|w| {
            if sum > 0.0 {
                w * wide / sum
            } else {
                wide / own.len().max(1) as f32
            }
        }));
        runs.push((x, galley));
        x += wide;
    }
    let mut slots = Vec::with_capacity(widths.len());
    let mut at = 0.0f32;
    for w in &widths {
        slots.push((at, *w));
        at += w;
    }
    let mut place = vec![0usize; letters.len()];
    for (v, typed) in map.order.iter().enumerate() {
        if *typed < place.len() {
            place[*typed] = v;
        }
    }
    Laid {
        start,
        len: letters.len(),
        soft: false,
        runs,
        slots,
        place,
        stops: stops(&map, &widths, letters),
        from_right: map.from_right,
        width: x,
    }
}

/// What the field remembers between frames.
#[derive(Clone, Copy, Debug, Default)]
struct Kept {
    cursor: usize,
    anchor: Option<usize>,
    /// The cursor is drawn at its line's own end (see `Pin`).
    pin: Option<Pin>,
    /// How far the text is pushed sideways to keep the cursor in sight.
    shift: f32,
    /// The first row shown, when there are more than fit.
    top: usize,
    /// Whether the cursor was here on the frame before.
    focused: bool,
}

/// What a field can take back while the cursor is in it: the text and the
/// cursor before each change (a word typed is one), and what was taken back.
#[derive(Clone, Default)]
struct Past {
    back: Vec<(String, usize)>,
    forward: Vec<(String, usize)>,
    /// The text as the field left it: when someone else has changed it since, the past is no longer its.
    seen: String,
    /// The last change was a letter typed, and the next letter goes with it.
    typing: bool,
}

impl Past {
    /// Most steps kept, and most bytes in all.
    const STEPS: usize = 200;
    const BYTES: usize = 4 << 20;

    fn keep(&mut self, before: (String, usize)) {
        self.back.push(before);
        self.forward.clear();
        while self.back.len() > Self::STEPS
            || (self.back.len() > 1
                && self.back.iter().map(|b| b.0.len()).sum::<usize>() > Self::BYTES)
        {
            self.back.remove(0);
        }
    }
}

/// A text field of one line or of several, drawn as a Well, its text in the scale.
/// Made and added like egui's own: `ui.add(TextField::singleline(&mut name).hint_text("Name"))`.
pub struct TextField<'a> {
    text: &'a mut String,
    multiline: bool,
    salt: Option<u64>,
    hint: String,
    width: Option<f32>,
    rows: usize,
    style: TextStyle,
    label: String,
    note: Option<(Outcome, String)>,
    height: Option<f32>,
    leading: Option<&'static str>,
    clearable: bool,
}

/// The room a note takes under its field.
const NOTE: f32 = 26.0;

impl<'a> TextField<'a> {
    pub fn singleline(text: &'a mut String) -> Self {
        TextField {
            text,
            multiline: false,
            salt: None,
            hint: String::new(),
            width: None,
            rows: 1,
            style: TextStyle::Body,
            label: String::new(),
            note: None,
            height: None,
            leading: None,
            clearable: false,
        }
    }

    /// A field of several lines. A line longer than the field wraps.
    pub fn multiline(text: &'a mut String) -> Self {
        TextField {
            rows: 4,
            multiline: true,
            ..TextField::singleline(text)
        }
    }

    /// What tells this field from the others beside it, where their order may change.
    pub fn id_salt(mut self, salt: impl std::hash::Hash) -> Self {
        use std::hash::Hasher;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        salt.hash(&mut h);
        self.salt = Some(h.finish());
        self
    }

    pub fn hint_text(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn desired_width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn desired_rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// The style of the text in the scale. Body unless told otherwise.
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    /// The name the field publishes, for screen readers and tests.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The height of a field of one line (44 by default; 34 for a search field).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(24.0));
        self
    }

    /// An icon at its start (a search mark); the text stands 31 in.
    pub fn leading_icon(mut self, icon: &'static str) -> Self {
        self.leading = Some(icon);
        self
    }

    /// A clear mark at its end while it holds text; Escape clears it too.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// How what was typed went: an edge in green or red, and a note under the field
    /// ("Saved", "Too short") that screen readers read.
    pub fn note(mut self, outcome: Outcome, note: impl Into<String>) -> Self {
        self.note = Some((outcome, note.into()));
        self
    }
}

/// Text typed or pasted, as the field takes it: every kind of line break is one
/// (a space in a field of one line), a tab is a space, other control signs go.
fn clean(text: &str, multiline: bool) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| match c {
            '\n' | '\r' | '\u{2028}' | '\u{2029}' | '\u{85}' | '\u{0B}' | '\u{0C}' => {
                if multiline {
                    '\n'
                } else {
                    ' '
                }
            }
            '\t' => ' ',
            c => c,
        })
        .filter(|c| !c.is_control() || *c == '\n')
        .collect()
}

impl crate::layout::Piece for TextField<'_> {
    fn measure(&mut self, ui: &Ui, _id: egui::Id, max: egui::Vec2) -> egui::Vec2 {
        // (Its own width, or 240; never more than the room. It takes more only when told to grow.)
        let own = self.width.unwrap_or(240.0).max(0.0);
        let width = if max.x.is_finite() {
            own.min(max.x.max(0.0))
        } else {
            own
        };
        let height = if self.multiline {
            install_fonts(ui.ctx());
            let row_h = ui
                .fonts_mut(|f| f.row_height(&self.style.font_id()))
                .max(8.0);
            self.rows as f32 * row_h + 2.0 * PAD_Y
        } else {
            self.height.unwrap_or(ONE_LINE)
        };
        let note = if self.note.is_some() { NOTE } else { 0.0 };
        vec2(width, height + note)
    }
    fn show(&mut self, ui: &mut Ui, _id: egui::Id, rect: Rect) {
        let field = TextField {
            text: &mut *self.text,
            multiline: self.multiline,
            salt: self.salt,
            hint: self.hint.clone(),
            width: Some(rect.width()),
            rows: self.rows,
            style: self.style,
            label: self.label.clone(),
            note: self.note.clone(),
            height: self.height,
            leading: self.leading,
            clearable: self.clearable,
        };
        ui.put(rect, field);
    }
}

/// Most rows a field of several grows to before it scrolls.
const MOST_ROWS: usize = 8;

impl egui::Widget for TextField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let TextField {
            text,
            multiline,
            salt,
            hint,
            width,
            rows,
            style,
            label,
            note,
            height: one_line,
            leading,
            clearable,
        } = self;
        install_fonts(ui.ctx());
        let look = crate::look(ui);
        let font = style.font_id();
        let row_h = ui.fonts_mut(|f| f.row_height(&font)).max(8.0);
        let margin = vec2(PAD_X, if multiline { PAD_Y } else { 0.0 });
        let one_line = one_line.unwrap_or(ONE_LINE);
        // The text's room from each side: 31 in after a leading icon or before a clear mark.
        let start_pad = if leading.is_some() { 31.0 } else { PAD_X };
        let clear_shown = clearable && !text.is_empty();
        let end_pad = if clear_shown { 31.0 } else { PAD_X };
        let was = text.clone();
        let id = match salt {
            Some(salt) => ui.make_persistent_id(("photophore field", salt)),
            None => ui.auto_id_with("photophore field"),
        };
        let mut kept: Kept = ui.ctx().data_mut(|d| d.get_temp(id)).unwrap_or_default();
        // (A field of one line shows a line break it was given as a space, letter for letter,
        // so nothing it holds is out of sight; the text it was given changes only when edited.)
        let shown: String = if multiline {
            text.clone()
        } else {
            text.chars()
                .map(|c| if matches!(c, '\n' | '\r') { ' ' } else { c })
                .collect()
        };
        let mut edit = Edit::new(&shown, kept.cursor, kept.anchor);
        let width = width
            .unwrap_or(f32::INFINITY)
            .min(ui.available_width())
            .max(24.0);

        // The rows as they stand on the screen: the letters in the order drawn, their widths, the cursor's stops.
        let colour = look.tokens.text;
        let wrap_at = multiline.then(|| (width - 2.0 * margin.x - 2.0).max(16.0));
        let lay = |ui: &Ui, edit: &Edit| -> Vec<Laid> {
            let whole: Vec<char> = edit.text.chars().collect();
            let mut out = Vec::new();
            for (start, len) in edit.lines() {
                let line = &whole[start..start + len];
                let pieces = match wrap_at {
                    Some(at) if len > 1 => {
                        let widths: Vec<f32> = ui
                            .fonts_mut(|f| line.iter().map(|c| f.glyph_width(&font, *c)).collect());
                        wrap(&widths, line, at)
                    }
                    _ => vec![(0, len)],
                };
                // (A row of a wrapped line is set as its whole line is.)
                let from_right = (pieces.len() > 1)
                    .then(|| visual_map(&line.iter().collect::<String>(), None).from_right);
                let count = pieces.len();
                for (n, (from, len)) in pieces.into_iter().enumerate() {
                    let mut row = lay_line(
                        ui,
                        &line[from..from + len],
                        start + from,
                        &font,
                        colour,
                        from_right,
                    );
                    row.soft = n + 1 < count;
                    out.push(row);
                }
            }
            out
        };
        let mut laid = lay(ui, &edit);
        let shown_rows = if multiline {
            rows.max(laid.len().min(MOST_ROWS))
        } else {
            1
        };
        // (A field of one line is the Well's own height.)
        let height = if multiline {
            shown_rows as f32 * row_h + 2.0 * margin.y
        } else {
            one_line
        };
        let below = if note.is_some() { NOTE } else { 0.0 };
        let (whole, _) = ui.allocate_exact_size(vec2(width, height + below), Sense::hover());
        // (The field as egui placed it, less the note's room under it.)
        let rect = Rect::from_min_max(whole.min, pos2(whole.max.x, whole.max.y - below));
        let mut response = ui.interact(rect, id, Sense::click_and_drag());
        let (pad_left, pad_right) = if look.rtl {
            (end_pad, start_pad)
        } else {
            (start_pad, end_pad)
        };
        let inner = Rect::from_min_max(
            pos2(rect.left() + pad_left, rect.top()),
            pos2(rect.right() - pad_right, rect.bottom()),
        )
        .shrink2(vec2(0.0, (height - shown_rows as f32 * row_h) * 0.5));

        // Where a row's left end is: a Hebrew row stands at the field's right, a Latin one at its left.
        let left_of = |row: &Laid, shift: f32| {
            if row.from_right {
                inner.right() - row.width + shift
            } else {
                inner.left() - shift
            }
        };
        let row_at = |y: f32, top: usize, count: usize| {
            (((y - inner.top()) / row_h).floor().max(0.0) as usize + top)
                .min(count.saturating_sub(1))
        };

        // The mouse: a press places the cursor (with Shift, selects to there); a drag selects; a double click, a word.
        if response.is_pointer_button_down_on()
            && let Some(p) = ui.input(|i| i.pointer.interact_pos())
        {
            let row = row_at(p.y, kept.top, laid.len());
            // (Only the cursor's own row is pushed sideways.)
            let shift = if row == row_of(&laid, edit.cursor).0 {
                kept.shift
            } else {
                0.0
            };
            let (at, pin) = nearest(&laid[row].stops, p.x - left_of(&laid[row], shift));
            let pressed = ui.input(|i| i.pointer.any_pressed());
            let selecting = !pressed || ui.input(|i| i.modifiers.shift);
            if pressed || response.dragged() {
                edit.move_to(laid[row].place_in(at), selecting);
                kept.pin = pin;
            }
            if pressed {
                response.request_focus();
            }
        }
        if response.double_clicked() {
            let (from, to) = edit.word_at(edit.cursor);
            (edit.anchor, edit.cursor, kept.pin) = (Some(from), to, None);
        }
        if response.clicked() {
            response.request_focus();
        }

        // The keys, while the cursor is here.
        let focused = response.has_focus() || ui.memory(|m| m.has_focus(id));
        let mut changed = false;
        if focused {
            // A cursor that came by the keyboard (Tab, or the page asking) stands at the text's end.
            if !kept.focused
                && !ui.input(|i| {
                    i.pointer.any_down() || i.pointer.any_pressed() || i.pointer.any_released()
                })
            {
                (edit.cursor, edit.anchor, kept.pin) = (edit.len(), None, None);
            }
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        tab: false,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        // (A search field with text keeps Escape: it clears instead of leaving.)
                        escape: clear_shown,
                    },
                )
            });
            let past_id = id.with("past");
            let mut past: Past = ui
                .ctx()
                .data_mut(|d| d.remove_temp(past_id))
                .unwrap_or_default();
            if past.seen != shown {
                past = Past {
                    seen: shown.clone(),
                    ..Default::default()
                };
            }
            let events = ui.input(|i| i.events.clone());
            for event in events {
                if !matches!(
                    event,
                    egui::Event::Text(_)
                        | egui::Event::Ime(_)
                        | egui::Event::Paste(_)
                        | egui::Event::Cut
                        | egui::Event::Copy
                        | egui::Event::Key { pressed: true, .. }
                ) {
                    continue;
                }
                let before = (edit.text.clone(), edit.cursor);
                // What this event did: changed the text (a step to take back), or took a step back or forwards itself.
                let (mut touched, mut stepped, mut typed_one) = (false, false, false);
                match event {
                    egui::Event::Text(typed) | egui::Event::Ime(egui::ImeEvent::Commit(typed)) => {
                        let typed = clean(&typed, multiline);
                        typed_one = typed.chars().count() == 1
                            && !typed.chars().any(char::is_whitespace)
                            && edit.selection().is_none();
                        touched |= edit.insert(&typed);
                    }
                    egui::Event::Paste(pasted) => {
                        let pasted = clean(&pasted, multiline);
                        touched |= edit.insert(&pasted);
                    }
                    egui::Event::Copy if edit.selection().is_some() => {
                        ui.ctx().copy_text(edit.selected());
                    }
                    egui::Event::Cut if edit.selection().is_some() => {
                        ui.ctx().copy_text(edit.selected());
                        touched |= edit.insert("");
                    }
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        let (shift, by_word, to_end) = (
                            modifiers.shift,
                            modifiers.alt,
                            modifiers.command || modifiers.mac_cmd,
                        );
                        let (row, along) = row_of(&laid, edit.cursor);
                        // (Every key lets go of the pin, but the ones that pin.)
                        let pin = kept.pin.take();
                        match key {
                            // ⌘ and Backspace: back to the row's start.
                            egui::Key::Backspace if to_end && edit.selection().is_none() => {
                                edit.anchor = Some(laid[row].start);
                                touched |= edit.insert("");
                            }
                            egui::Key::Backspace => touched |= edit.backspace(by_word),
                            egui::Key::Delete => touched |= edit.delete(by_word),
                            // ⌘Z takes the last change back; with Shift, makes it again.
                            egui::Key::Z if modifiers.command => {
                                let (from, to) = if shift {
                                    (&mut past.forward, &mut past.back)
                                } else {
                                    (&mut past.back, &mut past.forward)
                                };
                                if let Some((was, cursor)) = from.pop() {
                                    to.push((edit.text.clone(), edit.cursor));
                                    edit = Edit::new(&was, cursor, None);
                                    stepped = true;
                                }
                            }
                            egui::Key::A if modifiers.command => edit.select_all(),
                            egui::Key::Enter if multiline => touched |= edit.insert("\n"),
                            egui::Key::Escape if clearable && !edit.text.is_empty() => {
                                // (A search field: Escape clears it first, and keeps the focus.)
                                edit = Edit::new("", 0, None);
                                touched = true;
                            }
                            egui::Key::Enter | egui::Key::Escape => {
                                ui.memory_mut(|m| m.surrender_focus(id))
                            }
                            egui::Key::Home => {
                                edit.move_to(laid[row].start, shift);
                                kept.pin = Some(Pin::Start);
                            }
                            egui::Key::End => {
                                edit.move_to(laid[row].place_in(laid[row].len), shift);
                                kept.pin = Some(Pin::End);
                            }
                            egui::Key::ArrowLeft | egui::Key::ArrowRight => {
                                let right = key == egui::Key::ArrowRight;
                                let here = &laid[row];
                                let target = if to_end {
                                    // To the row's end on that side of the screen: its start or its end, as it is read.
                                    let to_start = right == here.from_right;
                                    kept.pin = Some(if to_start { Pin::Start } else { Pin::End });
                                    Some(if to_start {
                                        here.start
                                    } else {
                                        here.place_in(here.len)
                                    })
                                } else if by_word {
                                    // (By word, in the order typed: towards the row's end on the side it is read to.)
                                    let forwards = right != here.from_right;
                                    Some(if forwards {
                                        edit.word_end(edit.cursor)
                                    } else {
                                        edit.word_start(edit.cursor)
                                    })
                                } else {
                                    match beside(&here.stops, along, pin, right) {
                                        Some(at) => Some(here.start + at),
                                        // At the row's edge: on to the next row, or back to the one before, by how the row is read.
                                        None => {
                                            let forwards = right != here.from_right;
                                            if forwards && row + 1 < laid.len() {
                                                Some(laid[row + 1].start)
                                            } else if !forwards && row > 0 {
                                                Some(laid[row - 1].place_in(laid[row - 1].len))
                                            } else {
                                                None
                                            }
                                        }
                                    }
                                };
                                match target {
                                    Some(at) => edit.move_to(at, shift),
                                    // (Nowhere to go: the cursor stays as it stood.)
                                    None => {
                                        kept.pin = kept.pin.or(pin);
                                        if !shift {
                                            edit.anchor = None;
                                        }
                                    }
                                }
                            }
                            egui::Key::ArrowUp | egui::Key::ArrowDown if multiline => {
                                let down = key == egui::Key::ArrowDown;
                                let to = if down {
                                    (row + 1 < laid.len()).then(|| row + 1)
                                } else {
                                    row.checked_sub(1)
                                };
                                match to {
                                    Some(to) => {
                                        // The place on the other row nearest above or below this one on the screen.
                                        let x = left_of(&laid[row], 0.0)
                                            + laid[row].stops.x(along, pin);
                                        let (at, pin) =
                                            nearest(&laid[to].stops, x - left_of(&laid[to], 0.0));
                                        edit.move_to(laid[to].place_in(at), shift);
                                        kept.pin = pin;
                                    }
                                    None => edit.move_to(if down { edit.len() } else { 0 }, shift),
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
                if touched {
                    // (A word typed letter by letter is one step.)
                    if !(typed_one && past.typing) {
                        past.keep(before);
                    }
                    past.forward.clear();
                }
                past.typing = touched && typed_one;
                if touched || stepped {
                    changed = true;
                    kept.pin = None;
                    laid = lay(ui, &edit);
                }
            }
            past.seen.clone_from(&edit.text);
            ui.ctx().data_mut(|d| d.insert_temp(past_id, past));
        } else {
            // With the cursor elsewhere nothing is selected here.
            (edit.anchor, kept.pin) = (None, None);
        }
        kept.focused = focused;

        // The cursor is kept in sight: sideways on its row, and among the rows when there are more than fit.
        let (row, along) = row_of(&laid, edit.cursor);
        kept.top = kept.top.min(laid.len().saturating_sub(shown_rows));
        if row < kept.top {
            kept.top = row;
        } else if row >= kept.top + shown_rows {
            kept.top = row + 1 - shown_rows;
        }
        let cursor_x = |shift: f32| left_of(&laid[row], shift) + laid[row].stops.x(along, kept.pin);
        if !focused || laid[row].width <= inner.width() {
            kept.shift = 0.0;
        } else {
            let x = cursor_x(kept.shift);
            // (For a row from the right the shift pushes the text to the right; for one from the left, to the left.)
            let way = if laid[row].from_right { 1.0 } else { -1.0 };
            if x < inner.left() + 2.0 {
                kept.shift += way * (inner.left() + 2.0 - x);
            } else if x > inner.right() - 2.0 {
                kept.shift -= way * (x - (inner.right() - 2.0));
            }
            kept.shift = kept
                .shift
                .max(0.0)
                .min((laid[row].width - inner.width() + 4.0).max(0.0));
        }

        // Drawing.
        if ui.is_rect_visible(rect) {
            let radius = if multiline {
                RADIUS.min(rect.height() / 2.0)
            } else {
                (rect.height() * 0.30).min(RADIUS)
            };
            surface(ui, &look, rect, radius, Role::Well, 0.0);
            if let Some(icon) = leading {
                let x = if look.rtl {
                    rect.right() - 17.0
                } else {
                    rect.left() + 17.0
                };
                crate::icon::Icon::new(icon).paint_on(
                    ui.painter(),
                    Rect::from_center_size(pos2(x, rect.center().y), egui::Vec2::splat(15.0)),
                    look.tokens.muted,
                    false,
                );
            }
            // The chosen Well: a 1.5-point edge in the accent while the cursor is in it;
            // told how it went, the edge says that instead, in green or red.
            let edge = match &note {
                Some((outcome, _)) => Some(outcome.ink(&look)),
                None => focused.then_some(look.tokens.accent),
            };
            if let Some(edge) = edge {
                ui.painter().add(egui::Shape::closed_line(
                    outline(rect.shrink(0.75), (radius - 0.75).max(0.0), look.softness),
                    Stroke::new(1.5, edge),
                ));
            }
            let painter = ui
                .painter()
                .with_clip_rect(inner.expand2(vec2(1.0, 1.0)).intersect(ui.clip_rect()));
            if edit.is_empty() && !hint.is_empty() {
                let hint_right = visual_map(&hint, None).from_right;
                let (x, anchor) = if hint_right {
                    (inner.right(), egui::Align2::RIGHT_TOP)
                } else {
                    (inner.left(), egui::Align2::LEFT_TOP)
                };
                paint_text(
                    &painter,
                    pos2(x, inner.top()),
                    anchor,
                    &hint,
                    style,
                    // (By day `muted` on the Well reads 4.41:1; a touch deeper, it reads 4.5.)
                    mix(
                        look.tokens.muted,
                        look.tokens.text,
                        0.15 * (1.0 - look.night),
                    ),
                );
            }
            let selection = edit.selection().filter(|_| focused);
            let selected_fill = look.tokens.accent.gamma_multiply(0.32);
            for (n, laid_row) in laid.iter().enumerate().skip(kept.top).take(shown_rows) {
                let top = inner.top() + (n - kept.top) as f32 * row_h;
                let shift = if n == row { kept.shift } else { 0.0 };
                let left = left_of(laid_row, shift);
                // What is selected of this row: each letter's own place, wherever it stands.
                if let Some((from, to)) = selection {
                    let count = laid_row.place.len();
                    for at in (0..count)
                        .filter(|at| laid_row.start + at >= from && laid_row.start + at < to)
                    {
                        let (x, w) = laid_row.slots[laid_row.place[at]];
                        painter.rect_filled(
                            Rect::from_min_size(pos2(left + x, top), vec2(w, row_h)),
                            0.0,
                            selected_fill,
                        );
                    }
                    // (The line break itself, selected: a sliver at the line's end.)
                    if !laid_row.soft
                        && laid_row.start + count >= from
                        && laid_row.start + count < to
                    {
                        painter.rect_filled(
                            Rect::from_min_size(
                                pos2(left + laid_row.stops.end - 1.0, top),
                                vec2(4.0, row_h),
                            ),
                            0.0,
                            selected_fill,
                        );
                    }
                }
                // (A run of nothing but spaces keeps its width but is not painted: epaint gives its bounds as NaN.)
                for (x, galley) in laid_row.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                    painter.galley(
                        pos2(left + x, top + (row_h - galley.size().y).max(0.0) * 0.5),
                        galley.clone(),
                        colour,
                    );
                }
                // (A field's line scrolls rather than being cut: nothing of it counts as cut.)
                crate::record::push(
                    ui.ctx(),
                    crate::record::TextRecord {
                        rect: Rect::from_min_size(pos2(left, top), vec2(laid_row.width, row_h)),
                        ink: colour,
                        under: Some(look.tokens.well),
                        size: style.size(),
                        strong: style.weight() >= 600,
                        cut: 0.0,
                        text: edit
                            .text
                            .chars()
                            .skip(laid_row.start)
                            .take(laid_row.len)
                            .collect(),
                        inactive: false,
                        clip: ui.clip_rect(),
                    },
                );
            }
            if focused && row >= kept.top && row < kept.top + shown_rows {
                let x = cursor_x(kept.shift);
                let top = inner.top() + (row - kept.top) as f32 * row_h;
                painter.line_segment(
                    [pos2(x, top + 1.0), pos2(x, top + row_h - 1.0)],
                    Stroke::new(1.5, look.tokens.accent),
                );
                ui.ctx().output_mut(|o| {
                    o.ime = Some(egui::output::IMEOutput {
                        purpose: egui::IMEPurpose::Normal,
                        rect,
                        cursor_rect: Rect::from_min_size(pos2(x, top), vec2(1.0, row_h)),
                        should_interrupt_composition: false,
                    });
                });
            }
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }
        if let Some((outcome, note)) = &note {
            show_note(ui, &look, rect, *outcome, note);
        }

        // The clear mark, while there is text to clear.
        if clear_shown {
            let x = if look.rtl {
                rect.left() + 17.0
            } else {
                rect.right() - 17.0
            };
            let mark = Rect::from_center_size(pos2(x, rect.center().y), egui::Vec2::splat(24.0));
            let clear = ui.interact(mark, id.with("photophore-clear"), Sense::click());
            let ink = if clear.hovered() {
                look.tokens.text
            } else {
                look.tokens.muted
            };
            crate::icon::Icon::new("close").paint_on(
                ui.painter(),
                Rect::from_center_size(mark.center(), egui::Vec2::splat(14.0)),
                ink,
                false,
            );
            clear.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "Clear"));
            if clear.clicked() {
                edit = Edit::new("", 0, None);
                changed = true;
                ui.memory_mut(|m| m.request_focus(id));
            }
        }
        (kept.cursor, kept.anchor) = (edit.cursor, edit.anchor);
        ui.ctx().data_mut(|d| d.insert_temp(id, kept));
        if changed {
            *text = edit.text;
            response.mark_changed();
        }
        let (now, hint) = (text.clone(), hint);
        response.widget_info(|| {
            let mut info = WidgetInfo::text_edit(true, was.clone(), now.clone(), hint.clone());
            if !label.is_empty() {
                info.label = Some(label.clone());
            }
            info
        });
        response
    }
}

/// A field's note under it, at its reading side: the outcome's icon, then the words.
fn show_note(ui: &mut Ui, look: &crate::theme::Look, field: Rect, outcome: Outcome, note: &str) {
    const ICON: f32 = 14.0;
    const GAP: f32 = 5.0;
    let ink = outcome.ink(look);
    let y = field.bottom() + NOTE / 2.0 + 2.0;
    let (size, _) = super::runs::measure(ui.ctx(), note, TextStyle::Caption);
    let room = (field.width() - ICON - GAP).max(0.0);
    let size = vec2(size.x.min(room), size.y);
    let (icon_x, text_left) = if look.rtl {
        (
            field.right() - ICON / 2.0,
            field.right() - ICON - GAP - size.x,
        )
    } else {
        (field.left() + ICON / 2.0, field.left() + ICON + GAP)
    };
    if ui.is_rect_visible(Rect::from_center_size(
        pos2(field.center().x, y),
        vec2(field.width(), NOTE),
    )) {
        crate::icon::Icon::new(outcome.icon()).paint(
            ui,
            Rect::from_center_size(pos2(icon_x, y), vec2(ICON, ICON)),
            ink,
        );
    }
    let at = Rect::from_min_size(pos2(text_left, y - size.y / 2.0), size);
    ui.put(
        at,
        super::Text::new(note).style(TextStyle::Caption).colour(ink),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letters_places_add_up_to_the_line_as_it_is_drawn() {
        // (At one, two and three pixels to a point, as screens have.)
        for pixels in [1.0f32, 2.0, 3.0] {
            let ctx = egui::Context::default();
            install_fonts(&ctx);
            ctx.set_pixels_per_point(pixels);
            let mut seen = Vec::new();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 300.0))),
                    ..Default::default()
                };
                seen.clear();
                let mut out = ctx.run_ui(input, |ui| {
                    let font = TextStyle::Body.font_id();
                    for line in [
                        "שלום",
                        "23:00 פתיחת דלתות",
                        "שבת בלילה (חדש)",
                        "DJ סגי b2b",
                        "שָׁלוֹם עוֹלָם",
                        "ג'ירפה",
                        "abc",
                    ] {
                        let letters: Vec<char> = line.chars().collect();
                        let laid = lay_line(ui, &letters, 0, &font, egui::Color32::WHITE, None);
                        // The whole line handed to egui at once is as wide as its stretches one after another.
                        let shaper: String = draw_runs(line, &visual_map(line, None))
                            .into_iter()
                            .map(|r| r.text)
                            .collect();
                        let whole = ui
                            .painter()
                            .layout_no_wrap(shaper, font.clone(), egui::Color32::WHITE)
                            .size()
                            .x;
                        seen.push((
                            line,
                            laid.width,
                            whole,
                            laid.slots.iter().map(|s| s.1).sum::<f32>(),
                            laid.slots.len(),
                            laid.stops.main.len(),
                        ));
                    }
                });
                out.textures_delta.clear();
            }
            for (line, width, whole, slots, places, stops) in &seen {
                assert!(
                    (width - whole).abs() < 1.5,
                    "{line:?} at {pixels} pixels a point: its stretches are {width} wide, the line {whole}"
                );
                assert!(
                    (slots - width).abs() < 0.01,
                    "{line:?}: the letters add up to {slots} of {width}"
                );
                assert_eq!(
                    (*places, *stops),
                    (line.chars().count(), line.chars().count() + 1),
                    "{line:?}"
                );
                assert!(*width > 5.0, "{line:?} is drawn");
            }
        }
    }
}
