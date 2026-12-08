//! A text being edited, and the places a cursor can stand on a line.
//!
//! Moved from Noctiluca (`techno-viz/src/ui/rtl.rs`). No drawing here: the text
//! with its cursor (`Edit`), and the places a cursor can stand on a line (`stops`).

use super::bidi::{VisualLine, joins_before};

/// A text being edited: the cursor is a place between letters, counted in
/// letters from the start; `anchor` is where a selection began.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edit {
    pub text: String,
    pub cursor: usize,
    pub anchor: Option<usize>,
}

impl Edit {
    pub fn new(text: &str, cursor: usize, anchor: Option<usize>) -> Edit {
        let mut e = Edit {
            text: text.to_string(),
            cursor: 0,
            anchor: None,
        };
        e.cursor = e.whole(cursor);
        e.anchor = anchor.map(|a| e.whole(a));
        e
    }

    /// Whether a place falls inside a letter: between it and its points, or after a joiner.
    fn inside(letters: &[char], at: usize) -> bool {
        at > 0 && at < letters.len() && (joins_before(letters[at]) || letters[at - 1] == '\u{200D}')
    }

    /// A place held inside the text and outside any letter: inside one, the letter's start.
    fn whole(&self, at: usize) -> usize {
        let letters = self.letters();
        let mut at = at.min(letters.len());
        while Self::inside(&letters, at) {
            at -= 1;
        }
        at
    }

    /// The place after the letter that starts at `at`, with all its points.
    fn after(&self, at: usize) -> usize {
        let letters = self.letters();
        let mut to = (at + 1).min(letters.len());
        while Self::inside(&letters, to) {
            to += 1;
        }
        to
    }

    pub fn len(&self) -> usize {
        self.text.chars().count()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The byte a letter starts at.
    fn byte(&self, at: usize) -> usize {
        self.text
            .char_indices()
            .nth(at)
            .map_or(self.text.len(), |(b, _)| b)
    }

    /// What is selected, as two places in order. None when nothing is.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        (anchor != self.cursor).then(|| (anchor.min(self.cursor), anchor.max(self.cursor)))
    }

    pub fn selected(&self) -> String {
        match self.selection() {
            Some((from, to)) => self.text.chars().skip(from).take(to - from).collect(),
            None => String::new(),
        }
    }

    /// Takes the letters from one place to another away. The cursor is left where they were.
    fn remove(&mut self, from: usize, to: usize) {
        let (from, to) = (from.min(self.len()), to.min(self.len()));
        if from < to {
            let (a, b) = (self.byte(from), self.byte(to));
            self.text.replace_range(a..b, "");
        }
        self.cursor = from;
        self.anchor = None;
    }

    /// Puts text in at the cursor, in place of what is selected. True when the text changed.
    pub fn insert(&mut self, new: &str) -> bool {
        let had = self.selection();
        if let Some((from, to)) = had {
            self.remove(from, to);
        }
        self.anchor = None;
        if new.is_empty() {
            return had.is_some();
        }
        let at = self.byte(self.cursor);
        self.text.insert_str(at, new);
        self.cursor += new.chars().count();
        true
    }

    /// Takes away what is selected, or the letter before the cursor (with `word`, the word before it).
    pub fn backspace(&mut self, word: bool) -> bool {
        if let Some((from, to)) = self.selection() {
            self.remove(from, to);
            return true;
        }
        self.anchor = None;
        if self.cursor == 0 {
            return false;
        }
        let letters = self.letters();
        let from = if word {
            self.word_start(self.cursor)
        } else if joins_before(letters[self.cursor - 1]) {
            // A point alone: a wrong vowel is taken back and retyped, its letter stays.
            self.cursor - 1
        } else {
            self.whole(self.cursor - 1)
        };
        self.remove(from, self.cursor);
        true
    }

    /// Takes away what is selected, or the letter after the cursor (with `word`, the word after it).
    pub fn delete(&mut self, word: bool) -> bool {
        if let Some((from, to)) = self.selection() {
            self.remove(from, to);
            return true;
        }
        self.anchor = None;
        if self.cursor >= self.len() {
            return false;
        }
        let to = if word {
            self.word_end(self.cursor)
        } else {
            self.after(self.cursor)
        };
        self.remove(self.cursor, to);
        true
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.len();
    }

    /// Moves the cursor; with `selecting`, what lies between where it was first and where it is now is selected.
    pub fn move_to(&mut self, at: usize, selecting: bool) {
        match (selecting, self.anchor) {
            (true, None) => self.anchor = Some(self.cursor),
            (false, _) => self.anchor = None,
            _ => {}
        }
        self.cursor = self.whole(at);
    }

    /// The lines: where each starts, and how many letters it has (its line break not counted).
    pub fn lines(&self) -> Vec<(usize, usize)> {
        let (mut out, mut start) = (Vec::new(), 0);
        for line in self.text.split('\n') {
            let len = line.chars().count();
            out.push((start, len));
            start += len + 1;
        }
        out
    }

    /// The line a place is on: which line, and how far along it.
    pub fn line_of(&self, at: usize) -> (usize, usize) {
        let lines = self.lines();
        let line = lines
            .iter()
            .rposition(|(start, _)| *start <= at)
            .unwrap_or(0);
        (line, (at - lines[line].0).min(lines[line].1))
    }

    fn letters(&self) -> Vec<char> {
        self.text.chars().collect()
    }

    /// Where the word before a place starts.
    pub fn word_start(&self, at: usize) -> usize {
        let letters = self.letters();
        let mut i = at.min(letters.len());
        while i > 0 && !in_word(letters[i - 1]) && letters[i - 1] != '\n' {
            i -= 1;
        }
        while i > 0 && in_word(letters[i - 1]) {
            i -= 1;
        }
        // (At a line's start, the line break is the "word" before it.)
        if i == at && i > 0 { i - 1 } else { i }
    }

    /// Where the word after a place ends.
    pub fn word_end(&self, at: usize) -> usize {
        let letters = self.letters();
        let mut i = at.min(letters.len());
        while i < letters.len() && !in_word(letters[i]) && letters[i] != '\n' {
            i += 1;
        }
        while i < letters.len() && in_word(letters[i]) {
            i += 1;
        }
        if i == at && i < letters.len() {
            i + 1
        } else {
            i
        }
    }

    /// The word a place is in or beside, as two places.
    pub fn word_at(&self, at: usize) -> (usize, usize) {
        let letters = self.letters();
        let at = at.min(letters.len());
        let word = |c: &char| in_word(*c);
        let (mut from, mut to) = (at, at);
        while from > 0 && word(&letters[from - 1]) {
            from -= 1;
        }
        while to < letters.len() && word(&letters[to]) {
            to += 1;
        }
        (from, to)
    }
}

/// Whether a letter belongs to a word: letters and digits, and the marks on them.
fn in_word(c: char) -> bool {
    c.is_alphanumeric() || joins_before(c)
}

/// A place the cursor can stand on a line: after how many of the line's
/// typed letters, and how far from the line's left end that is on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub at: usize,
    pub x: f32,
}

/// One of a line's two ends as the line is read. The place before a
/// line's first letter is drawn beside that letter, which in a Hebrew line
/// that starts with a number is in its middle; a cursor put at the line's
/// start by a click there or by Home is pinned to the line's own end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pin {
    Start,
    End,
}

/// Every place the cursor can stand on a line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stops {
    /// By the order typed: one before each letter and one after the last, each with where it is drawn.
    pub main: Vec<Stop>,
    /// The places the cursor does not stop at: between a letter and its points.
    pub inside: Vec<bool>,
    /// Where the line starts as it is read, and where it ends.
    pub start: f32,
    pub end: f32,
}

impl Stops {
    /// The line's last place.
    pub fn last(&self) -> usize {
        self.main.len().saturating_sub(1)
    }

    /// Where a place is drawn.
    pub fn x(&self, at: usize, pin: Option<Pin>) -> f32 {
        match pin {
            Some(Pin::Start) if at == 0 => self.start,
            Some(Pin::End) if at >= self.last() => self.end,
            _ => self.main.get(at.min(self.last())).map_or(0.0, |s| s.x),
        }
    }

    /// The places the cursor stops at, from the left of the screen to its right.
    fn across(&self) -> Vec<Stop> {
        let mut firm: Vec<Stop> = self
            .main
            .iter()
            .zip(&self.inside)
            .filter(|(_, inside)| !**inside)
            .map(|(s, _)| *s)
            .collect();
        firm.sort_by(|a, b| a.x.total_cmp(&b.x));
        firm
    }
}

/// Every place the cursor can stand on a line. `widths[v]` is the width of
/// the letter at place `v` on the screen; `letters` are the line as typed.
///
/// A place is drawn at the side of the letter after it that the letter is
/// read from: the left of a Latin letter, the right of a Hebrew one. Where
/// the letter before it is a stretch read the other way from its line (a
/// Latin word or a number in a Hebrew line), the place is drawn at that
/// letter's far side: the cursor stays beside what was just typed.
pub fn stops(map: &VisualLine, widths: &[f32], letters: &[char]) -> Stops {
    let n = map.order.len().min(widths.len()).min(letters.len());
    if n == 0 {
        return Stops {
            main: vec![Stop { at: 0, x: 0.0 }],
            inside: vec![false],
            start: 0.0,
            end: 0.0,
        };
    }
    // Where each place on the screen starts, and which place each typed letter is at.
    let mut left = vec![0.0f32; n + 1];
    for v in 0..n {
        left[v + 1] = left[v] + widths[v].max(0.0);
    }
    let mut place = vec![0usize; n];
    for (v, typed) in map.order.iter().take(n).enumerate() {
        if *typed < n {
            place[*typed] = v;
        }
    }
    let from_right = |typed: usize| map.right.get(place[typed]).copied().unwrap_or(false);
    // The side a letter is read from, and its far side.
    let side = |typed: usize, leading: bool| {
        if from_right(typed) == leading {
            left[place[typed] + 1]
        } else {
            left[place[typed]]
        }
    };
    let main = (0..=n)
        .map(|at| {
            let x = if at == 0 {
                side(0, true)
            } else if at == n
                || (from_right(at - 1) != from_right(at) && from_right(at - 1) != map.from_right)
            {
                side(at - 1, false)
            } else {
                side(at, true)
            };
            Stop { at, x }
        })
        .collect();
    let inside = (0..=n)
        .map(|at| at > 0 && at < n && (joins_before(letters[at]) || letters[at - 1] == '\u{200D}'))
        .collect();
    let (start, end) = if map.from_right {
        (left[n], 0.0)
    } else {
        (0.0, left[n])
    };
    Stops {
        main,
        inside,
        start,
        end,
    }
}

/// The place a step to the left (or to the right) of a place on its line:
/// the next one that way on the screen. Every place of the line is reached
/// once on the way from one end to the other. None at the line's end.
pub fn beside(stops: &Stops, at: usize, pin: Option<Pin>, to_the_right: bool) -> Option<usize> {
    let firm = stops.across();
    let x = stops.x(at, pin);
    // (A cursor pinned to the line's end, or standing where the arrows do not stop, goes by where it is drawn.)
    let here = firm
        .iter()
        .position(|s| s.at == at)
        .filter(|i| (firm[*i].x - x).abs() < 0.01);
    // (The first step into the line from a pinned end is to the other place drawn there, so that a walk misses none.)
    let into = match pin {
        Some(Pin::Start) if at == 0 => Some(stops.end > stops.start),
        Some(Pin::End) if at >= stops.last() => Some(stops.start > stops.end),
        _ => None,
    };
    let reach = if into == Some(to_the_right) {
        -0.01
    } else {
        0.01
    };
    match here {
        Some(i) if to_the_right => firm.get(i + 1),
        Some(i) => i.checked_sub(1).and_then(|i| firm.get(i)),
        None if to_the_right => firm.iter().find(|s| s.x > x + reach && s.at != at),
        None => firm.iter().rev().find(|s| s.x < x - reach && s.at != at),
    }
    .map(|s| s.at)
}

/// The place nearest a distance from the line's left end. At the line's
/// own ends it is the line's start or its end, pinned there.
pub fn nearest(stops: &Stops, x: f32) -> (usize, Option<Pin>) {
    let far = |at: f32| (at - x).abs();
    let best = stops
        .across()
        .into_iter()
        .min_by(|a, b| far(a.x).total_cmp(&far(b.x)));
    let (start, end, inner) = (
        far(stops.start),
        far(stops.end),
        best.map_or(f32::INFINITY, |s| far(s.x)),
    );
    // (Pinned only where the place would be drawn somewhere else.)
    let pinned = |at: usize, pin: Pin| {
        (
            at,
            ((stops.x(at, None) - stops.x(at, Some(pin))).abs() > 0.01).then_some(pin),
        )
    };
    if start <= inner + 0.01 && start <= end {
        pinned(0, Pin::Start)
    } else if end <= inner + 0.01 {
        pinned(stops.last(), Pin::End)
    } else {
        (best.map_or(0, |s| s.at), None)
    }
}

/// Where a line breaks into rows no wider than `width`: each row's start
/// and length, in letters of the line. A row breaks after a space; a word
/// longer than a row, where it must. `widths` are the letters' own, as typed.
pub fn wrap(widths: &[f32], letters: &[char], width: f32) -> Vec<(usize, usize)> {
    let n = letters.len().min(widths.len());
    let (mut rows, mut start, mut x, mut space) = (Vec::new(), 0usize, 0.0f32, None::<usize>);
    for i in 0..n {
        let w = widths[i].max(0.0);
        if x + w > width && i > start && !letters[i].is_whitespace() && !joins_before(letters[i]) {
            let cut = space.map_or(i, |s| s + 1);
            rows.push((start, cut - start));
            start = cut;
            x = widths[start..i].iter().map(|w| w.max(0.0)).sum();
            space = None;
        }
        x += w;
        if letters[i].is_whitespace() {
            space = Some(i);
        }
    }
    rows.push((start, n - start));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::visual_map;

    fn text(e: &Edit) -> (&str, usize) {
        (e.text.as_str(), e.cursor)
    }

    #[test]
    fn letters_are_put_in_and_taken_away_at_the_cursor_whatever_they_are() {
        let mut e = Edit::new("", 0, None);
        assert!(e.insert("שלום"));
        assert_eq!(text(&e), ("שלום", 4));
        e.move_to(2, false);
        assert!(e.insert("AB"));
        assert_eq!(text(&e), ("שלABום", 4));
        assert!(e.backspace(false));
        assert_eq!(text(&e), ("שלAום", 3));
        assert!(e.delete(false));
        assert_eq!(text(&e), ("שלAם", 3));
        // At the ends there is nothing to take.
        e.move_to(0, false);
        assert!(!e.backspace(false));
        e.move_to(99, false);
        assert_eq!(e.cursor, 4);
        assert!(!e.delete(false));
        // A selection is replaced by what is typed, taken by Backspace, and is what is copied.
        let mut e = Edit::new("one שתיים three", 0, None);
        e.move_to(4, false);
        e.move_to(9, true);
        assert_eq!(
            (e.selection(), e.selected().as_str()),
            (Some((4, 9)), "שתיים")
        );
        assert!(e.insert("2"));
        assert_eq!(text(&e), ("one 2 three", 5));
        e.select_all();
        assert!(e.backspace(false));
        assert_eq!(text(&e), ("", 0));
        // By word.
        let mut e = Edit::new("שלום עולם, hello", 99, None);
        assert!(e.backspace(true));
        assert_eq!(e.text, "שלום עולם, ");
        assert!(e.backspace(true));
        assert_eq!(e.text, "שלום ");
        e.move_to(0, false);
        assert!(e.delete(true));
        assert_eq!(e.text, " ");
        // A cursor or an anchor from before a text was shortened by someone else is held inside it.
        let e = Edit::new("ab", 10, Some(7));
        assert_eq!((e.cursor, e.anchor), (2, Some(2)));
    }

    #[test]
    fn lines_and_words() {
        let e = Edit::new("אב\n\nxyz w", 0, None);
        assert_eq!(e.lines(), [(0, 2), (3, 0), (4, 5)]);
        assert_eq!(
            (
                e.line_of(0),
                e.line_of(2),
                e.line_of(3),
                e.line_of(4),
                e.line_of(9)
            ),
            ((0, 0), (0, 2), (1, 0), (2, 0), (2, 5))
        );
        assert_eq!(
            (e.word_at(5), e.word_at(8), e.word_at(3)),
            ((4, 7), (8, 9), (3, 3))
        );
        assert_eq!(Edit::new("", 0, None).lines(), [(0, 0)]);
    }

    /// The stops of a line whose letters are each one wide.
    fn unit_stops(line: &str) -> Stops {
        let letters: Vec<char> = line.chars().collect();
        stops(&visual_map(line, None), &vec![1.0; letters.len()], &letters)
    }

    #[test]
    fn the_cursor_stands_at_the_side_a_letter_is_read_from() {
        let xs = |line: &str| {
            unit_stops(line)
                .main
                .iter()
                .map(|s| s.x)
                .collect::<Vec<_>>()
        };
        // Latin: before each letter is its left; after the last, its right.
        assert_eq!(xs("abc"), [0.0, 1.0, 2.0, 3.0]);
        // Hebrew: the line's start is its right end, and its end its left.
        assert_eq!(xs("אבג"), [3.0, 2.0, 1.0, 0.0]);
        // "אב AB" is drawn "AB בא": typing goes leftwards through the Hebrew and the space,
        // then the Latin word is entered at its left and left at its right.
        assert_eq!(xs("אב AB"), [5.0, 4.0, 3.0, 0.0, 1.0, 2.0]);
        assert_eq!(xs(""), [0.0]);
    }

    #[test]
    fn left_is_left_on_the_screen_in_hebrew_and_in_latin() {
        let walk = |line: &str, from: usize, right: bool| {
            let stops = unit_stops(line);
            let (mut at, mut seen) = (from, vec![from]);
            while let Some(next) = beside(&stops, at, None, right) {
                at = next;
                seen.push(at);
            }
            seen
        };
        // In Latin, left is back.
        assert_eq!(walk("abc", 3, false), [3, 2, 1, 0]);
        // In Hebrew, left is on: from the line's start (its right end) to its end.
        assert_eq!(walk("אבג", 0, false), [0, 1, 2, 3]);
        assert_eq!(walk("אבג", 3, true), [3, 2, 1, 0]);
        // Through "AB בא" from its right end leftwards: the Hebrew, the space, then the Latin word from its right.
        assert_eq!(walk("אב AB", 0, false), [0, 1, 2, 5, 4, 3]);
        // Through a Latin word and a number inside Hebrew, every place is reached once.
        assert_eq!(
            walk("שלום DJ סגי", 0, false),
            [0, 1, 2, 3, 4, 7, 6, 5, 8, 9, 10, 11]
        );
        assert_eq!(
            walk("23:00 פתיחת", 5, false),
            [5, 4, 3, 2, 1, 0, 6, 7, 8, 9, 10, 11]
        );
        // A click is the nearest place; at the line's own ends, its start or its end, drawn there.
        let stops = unit_stops("אב AB");
        assert_eq!(
            (
                nearest(&stops, 4.9),
                nearest(&stops, 0.2),
                nearest(&stops, 1.4),
                nearest(&stops, 99.0)
            ),
            ((0, None), (5, Some(Pin::End)), (4, None), (0, None))
        );
        assert_eq!((stops.x(5, None), stops.x(5, Some(Pin::End))), (2.0, 0.0));
        let stops = unit_stops("23:00 פתיחת");
        assert_eq!(nearest(&stops, 99.0), (0, Some(Pin::Start)));
        assert_eq!(
            (stops.x(0, None), stops.x(0, Some(Pin::Start))),
            (6.0, 11.0)
        );
        // From the start pinned at the right end, left is the place beside it.
        assert_eq!(beside(&stops, 0, Some(Pin::Start), false), Some(5));
        assert_eq!(beside(&stops, 0, Some(Pin::Start), true), None);
    }

    /// Every place the arrows reach on a line, walking leftwards from its right end
    /// (the drawing-free twin of the field's own walk, which moves with the field).
    fn reached(line: &str) -> Vec<usize> {
        let stops = unit_stops(line);
        let right = stops.main.iter().map(|s| s.x).fold(0.0, f32::max);
        let (mut at, mut pin) = nearest(&stops, right);
        let mut seen = vec![at];
        while let Some(next) = beside(&stops, at, pin, false) {
            at = next;
            pin = None;
            seen.push(at);
        }
        seen.sort();
        seen.dedup();
        seen
    }

    #[test]
    fn the_arrows_reach_every_place_of_a_mixed_line_and_none_inside_a_letter_and_its_points() {
        for line in [
            "שלום DJ סגי",
            "DJ סגי b2b",
            "23:00 פתיחת דלתות",
            "מסיבה 2026 בתל אביב",
            "abc",
            "אבג",
        ] {
            assert_eq!(
                reached(line),
                (0..=line.chars().count()).collect::<Vec<_>>(),
                "{line:?}"
            );
        }
        // A letter and its points are one: no place between them.
        assert_eq!(reached("שָׁלוֹם"), [0, 3, 4, 6, 7]);
        assert_eq!(reached("Cafe\u{301}s"), [0, 1, 2, 3, 5, 6]);
    }

    #[test]
    fn the_cursor_follows_latin_typed_inside_hebrew() {
        // "שלום Dסגי": after the D just typed the cursor stands at its right, where the next letter will go.
        let stops = unit_stops("שלום Dסגי");
        // (Drawn: י ג ס D space ם ו ל ש. The D is the fourth from the left.)
        assert_eq!((stops.main[5].x, stops.main[6].x), (3.0, 4.0));
    }

    #[test]
    fn a_long_run_of_signs_is_put_in_order_quickly_and_a_byte_order_mark_is_no_letter() {
        let signs = "%".repeat(60_000);
        let began = std::time::Instant::now();
        assert_eq!(visual_map(&signs, None).order.len(), 60_000);
        assert!(began.elapsed().as_millis() < 500, "{:?}", began.elapsed());
        assert!(!visual_map("\u{FEFF}Hello (world)", None).from_right);
    }

    #[test]
    fn points_are_never_split_from_their_letter() {
        let word = "שָׁלוֹם";
        let letters: Vec<char> = word.chars().collect();
        let mut e = Edit::new(word, 0, None);
        for at in 0..=e.len() {
            e.move_to(at, false);
            if e.cursor < e.len() {
                assert!(
                    !joins_before(letters[e.cursor]),
                    "moved to {at}, stands at {} before a point",
                    e.cursor
                );
            }
            e.move_to(at, true);
            if e.cursor < e.len() {
                assert!(
                    !joins_before(letters[e.cursor]),
                    "selected to {at}, stands before a point"
                );
            }
        }
        // Backspace takes the last point alone (a wrong vowel is fixed by retyping it), then the letter.
        let mut e = Edit::new("שָׁלוֹ", 99, None);
        assert!(e.backspace(false));
        assert_eq!(text(&e), ("שָׁלו", 5));
        assert!(e.backspace(false));
        assert_eq!(text(&e), ("שָׁל", 4));
        // Delete too.
        let mut e = Edit::new("שָׁלוֹם", 0, None);
        assert!(e.delete(false));
        assert_eq!(text(&e), ("לוֹם", 0));
        // Words hold their marks: Latin accents typed apart, cantillation.
        let e = Edit::new("Cafe\u{301}s", 0, None);
        assert_eq!(e.word_at(1), (0, 6));
        let mut e = Edit::new("Cafe\u{301}s x", 0, None);
        assert!(e.delete(true));
        assert_eq!(e.text, " x");
        let mut e = Edit::new("אב\u{591}ג", 0, None);
        assert!(e.delete(true));
        assert_eq!(e.text, "");
        let mut e = Edit::new("x Cafe\u{301}", 99, None);
        assert!(e.backspace(true));
        assert_eq!(e.text, "x ");
        // An edit made at a place inside a letter is held at the letter's start.
        let e = Edit::new("שָׁלוֹם", 2, Some(5));
        assert_eq!((e.cursor, e.anchor), (0, Some(4)));
    }
}
