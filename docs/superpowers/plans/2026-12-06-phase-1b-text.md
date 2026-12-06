# Photophore Phase 1b: Text and Languages Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Photophore sets text in its own two typefaces and in a fixed scale, puts every mixed Hebrew and Latin line in the order it is read, and has a text field whose cursor, arrows, clicks and selection follow that order, all on the official egui 0.38.

**Architecture:** A `text` module in the `photophore` crate. The order of a line comes from the Unicode bidirectional algorithm (`unicode-bidi`); the line is cut into runs, egui lays each run, and the runs are placed in reading order. egui 0.38 shapes a run of Hebrew letters from the right by itself (its shaper guesses the direction per run) but does nothing about a mixed line, which is the part this module adds. The field, its edit model and the places a cursor can stand are moved from Noctiluca (`../techno-viz/src/ui/rtl.rs`), and only the map they work against is rebuilt from the standard.

**Tech Stack:** Rust 1.95, egui 0.38, `unicode-bidi` 0.3, `sys-locale` 0.3, egui_kittest 0.38 (tests).

**Spec:** `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md` (Hebrew), section "טקסט ושפות". Choices: `docs/design-decisions.md` (typography: Manrope for Latin, Assistant for Hebrew; text field: Well, row 20).

## Global Constraints

- egui `0.38`, Rust `1.95`, licence `MIT OR Apache-2.0`; the two fonts are OFL and their licence texts ship beside them.
- Dependencies from crates.io only. No git or path dependencies outside this workspace.
- Names, docs and gallery text in English; Hebrew is tested in every component of this plan.
- Draw only through egui's painter. No shaders.
- Text styles come from a fixed scale (`title`, `heading`, `body`, `label`, `caption`), not free sizes.
- The order of a mixed line is the Unicode bidirectional algorithm's, through `unicode-bidi`. Noctiluca's own rules (`visual_map_as`: direction from the first letter, a number read with the Latin before it) do not move.
- What moves from Noctiluca: the edit model (`Edit`), the cursor's places (`stops`, `beside`, `nearest`), line wrapping, click and selection, with their tests. Tests that encode a display order are re-derived from the standard.
- Arabic: the order is right; joining letters is not promised in this phase and no Arabic font ships.
- The field publishes a name, a role and a value to AccessKit. Cursor and selection are not published in this phase: a documented step back from egui's own `TextEdit`.
- Noctiluca is not touched. `../techno-viz/` is read-only.
- Installing Photophore never removes an app's own fonts.
- The repository stays local: no remote, no push, no publish.

## Review Focus

1. A very long line (60,000 signs, as in Noctiluca's test) or one with no strong letter at all (only digits, spaces and punctuation): the map is made in well under a second and is a true order of every letter. (Task 2)
2. Lines with the marks that only steer direction (LRM, RLM, the isolates, a byte order mark) or an empty line: no panic, every letter placed once, a mark never shown as a box. (Task 2, Task 3)
3. Hebrew with points (ניקוד): a cursor never stands between a letter and its points, after typing, deleting, clicking or the arrows. (Task 4, Task 5)
4. Text pasted into a single-line field holds new lines or tabs: they become spaces; nothing beyond the field's line is kept hidden. (Task 5)
5. An app that set its own fonts before installing Photophore: its fonts and families are still there afterwards, and installing twice changes nothing. (Task 1)

---

### Task 1: Fonts and the text scale

**Files:**
- Create: `crates/photophore/assets/fonts/Manrope.ttf`, `Assistant.ttf`, `OFL-Manrope.txt`, `OFL-Assistant.txt` (copied from `../squircle-ui/assets/fonts/downloaded/`)
- Create: `crates/photophore/src/text/mod.rs`, `crates/photophore/src/text/style.rs`
- Modify: `crates/photophore/src/lib.rs` (`pub mod text;` and `install` also installs the fonts), `crates/photophore/Cargo.toml` (`include` the assets)
- Test: `crates/photophore/tests/text_style.rs`

**Interfaces:**
- Consumes: `install`, `theme` (1a).
- Produces, in `photophore::text`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextStyle { Title, Heading, Body, Label, Caption }
impl TextStyle {
    pub fn size(self) -> f32;          // points
    pub fn weight(self) -> u16;        // the font's wght axis
    pub fn font_id(self) -> egui::FontId;
}
/// Adds Photophore's families to the context's fonts, once. Leaves every other font and family as it was.
pub fn install_fonts(ctx: &egui::Context);
```

The scale (plan's call; the spec fixes the five names and not their values; the values come from the boards Sagi chose from, `../squircle-ui/src/*_board.rs`, and he sees them on the gallery's Text page in Task 7):

| Style | size | wght |
|---|---|---|
| Title | 24 | 700 |
| Heading | 18 | 620 |
| Body | 14 | 400 |
| Label | 13 | 620 |
| Caption | 11.5 | 400 |

Each weight is one family, `FontFamily::Name("photophore-<wght>")`, holding Manrope at that weight first and Assistant at the same weight after it: Latin, digits and signs come from Manrope, Hebrew falls through to Assistant. Weights through `FontTweak { coords: VariationCoords::new([(b"wght", w)]) }`. `install_fonts` uses `ctx.add_font` with `InsertFontFamily` so nothing of the app's is replaced, and keeps a flag in `ctx.data` so a second call does nothing. `photophore::install` calls it.

- [ ] **Step 1: Write the failing tests** in `tests/text_style.rs` (drive a bare `egui::Context` with `ctx.run_ui`, clearing `textures_delta`):

```rust
#[test] fn the_scale_as_chosen() {
    assert_eq!(TextStyle::Title.size(), 24.0);  assert_eq!(TextStyle::Title.weight(), 700);
    assert_eq!(TextStyle::Body.size(), 14.0);   assert_eq!(TextStyle::Body.weight(), 400);
    assert_eq!(TextStyle::Caption.size(), 11.5);
    let sizes = [TextStyle::Title, TextStyle::Heading, TextStyle::Body, TextStyle::Label, TextStyle::Caption].map(TextStyle::size);
    assert!(sizes.windows(2).all(|w| w[0] >= w[1]));
}
#[test] fn hebrew_and_latin_both_have_their_letters() {
    // after install_fonts and one frame: for Body, the width of "שלום" and of "Hello" laid out with
    // ctx.fonts_mut(|f| f.layout_no_wrap(..)) is > 0, and neither galley contains the replacement glyph
    // (every glyph's `chr` is the letter given, and its uv rect is not the one of '\u{FFFD}')
}
#[test] fn a_heavier_weight_is_wider() {
    // "Photophore" in Label (620) is wider than in Body at the same size 14.0 (FontId::new(14.0, family of 620))
}
#[test] fn the_apps_own_fonts_are_kept() {                        // Review Focus 5
    // set_fonts with a family Name("app") holding egui's default "Ubuntu-Light"; install_fonts twice;
    // the context's font definitions still have family "app" with the same list, and Proportional is unchanged
}
```

Write each as real assertions on the values in its comment.

- [ ] **Step 2: Run them.** `cargo test -p photophore --test text_style` Expected: FAIL, `photophore::text` does not exist.

- [ ] **Step 3: Implement `text/style.rs` and the fonts.** `include_bytes!("../../assets/fonts/Manrope.ttf")` and the same for Assistant.

- [ ] **Step 4: Run them.** `cargo test -p photophore --test text_style` Expected: PASS, 4 tests. Then `cargo test -p photophore` Expected: all pass.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "Manrope and Assistant, and the text scale"`

---

### Task 2: The order of a line

**Files:**
- Create: `crates/photophore/src/text/bidi.rs`
- Modify: `crates/photophore/src/text/mod.rs`, `crates/photophore/Cargo.toml` (`unicode-bidi = "0.3"`)

**Interfaces:**
- Consumes: nothing.
- Produces, in `photophore::text`:

```rust
/// A line as typed and as drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct VisualLine {
    /// For each place on the screen, left to right: which typed letter stands there.
    pub order: Vec<usize>,
    /// For each place on the screen: whether the letter there is in a stretch read from the right.
    pub right: Vec<bool>,
    /// Whether the line is set from the right.
    pub from_right: bool,
}
/// `base` None: the line's own direction, from its first strong letter (UAX #9 P2, P3); a line with none is left to right.
pub fn visual_map(line: &str, base: Option<bool>) -> VisualLine;
/// A point, an accent, a joiner, a variation selector, a skin tone: one with the letter before it.
pub fn joins_before(c: char) -> bool;
/// The letter as it is drawn in a stretch read from the right: brackets and their kind turned.
pub fn mirrored(c: char) -> char;
/// Whether a letter only steers direction (LRM, RLM, ALM, the embeddings, overrides and isolates, a byte order mark) and is not drawn.
pub fn steers(c: char) -> bool;
```

How: one `unicode_bidi::BidiInfo::new(line, level)` with `level` from `base` (`Some(Level::rtl())`, `Some(Level::ltr())` or `None`), its one paragraph's `visual_runs(para, para.range)`; each run's byte range becomes the char indices it covers, reversed when its level is odd. `right[v]` is whether the place's level is odd. A letter that `steers` still has a place in `order` (every letter has one), and Task 3 draws it at no width. The new line, if one reaches this function, is not its business: lines are split before (Task 4's `Edit::lines`).

- [ ] **Step 1: Write the failing tests** in `bidi.rs`. The expected orders below are the standard's, worked by hand from UAX #9 (rules W, N1, N2, I, L2):

```rust
fn order(line: &str, base: Option<bool>) -> Vec<usize> { visual_map(line, base).order }
#[test] fn latin_and_hebrew_alone() {
    assert_eq!(order("abc", None), [0, 1, 2]);
    assert_eq!(order("שלום", None), [3, 2, 1, 0]);
    assert!(visual_map("שלום", None).from_right && !visual_map("abc", None).from_right);
}
#[test] fn a_hebrew_word_in_a_latin_line() { assert_eq!(order("abc שלום", None), [0, 1, 2, 3, 7, 6, 5, 4]); }
#[test] fn a_latin_word_in_a_hebrew_line() { assert_eq!(order("שלום abc", None), [5, 6, 7, 4, 3, 2, 1, 0]); }
#[test] fn a_number_in_a_hebrew_line_keeps_its_own_order() { assert_eq!(order("שלום 123", None), [5, 6, 7, 4, 3, 2, 1, 0]); }
#[test] fn the_base_can_be_given() {
    assert!(visual_map("123", Some(true)).from_right);
    assert_eq!(order("abc", Some(true)), [0, 1, 2]);              // a Latin word stays left to right in a right-to-left line
}
#[test] fn points_stay_with_their_letter() {
    // "שָׁלוֹם": ש U+05B8 U+05C1 ל ו U+05B9 ם (7 letters); in visual order every point comes right after its letter
    let o = order("שָׁלוֹם", None);
    assert_eq!(o.len(), 7);
    let letters: Vec<char> = "שָׁלוֹם".chars().collect();
    for (v, typed) in o.iter().enumerate() { if joins_before(letters[*typed]) { assert!(v > 0, "a point first"); } }
}
#[test] fn brackets_turn_in_a_right_to_left_stretch() {
    assert_eq!(mirrored('('), ')'); assert_eq!(mirrored('['), ']'); assert_eq!(mirrored('a'), 'a');
    let m = visual_map("(שלום)", None);
    assert_eq!(m.order, [5, 4, 3, 2, 1, 0]);
    assert!(m.right[0]);                                            // the closing bracket, drawn first, is drawn turned
}
#[test] fn odd_lines() {                                            // Review Focus 1 and 2
    assert_eq!(order("", None), Vec::<usize>::new());
    for line in ["123 456", "...", "\u{FEFF}Hello (world)", "\u{200F}abc", "a\u{2067}שלום\u{2069}b", "\u{202E}abc\u{202C}"] {
        let mut o = order(line, None); o.sort();
        assert_eq!(o, (0..line.chars().count()).collect::<Vec<_>>(), "{line:?}");
    }
    assert!(!visual_map("\u{FEFF}Hello (world)", None).from_right);
    assert!(steers('\u{200F}') && steers('\u{FEFF}') && steers('\u{2067}') && !steers('a'));
    let signs: String = "1+".repeat(30_000);
    let started = std::time::Instant::now();
    assert_eq!(visual_map(&signs, Some(true)).order.len(), 60_000);
    assert!(started.elapsed().as_secs_f32() < 1.0);
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore bidi` Expected: FAIL, `visual_map` does not exist.

- [ ] **Step 3: Implement `bidi.rs`.** `joins_before` is Noctiluca's (`../techno-viz/src/studio/text.rs`, `joins_before` and the `Kind::Mark` it uses: general categories Mn, Me and the joiners, selectors and skin tones listed there). `mirrored` covers `()[]{}<>«»` and `‹›`; `unicode-bidi` does not turn glyphs.

- [ ] **Step 4: Run them.** `cargo test -p photophore bidi` Expected: PASS, 8 tests. If an order differs from the one above, print `unicode-bidi`'s levels for the line, work the rule out from UAX #9, and fix whichever side is wrong; record it in the ledger with the line, the old and the new order.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "The order of a line, from the Unicode bidirectional algorithm"`

---

### Task 3: Setting a line

**Files:**
- Create: `crates/photophore/src/text/runs.rs`, `crates/photophore/src/text/label.rs`
- Modify: `crates/photophore/src/text/mod.rs`
- Test: `crates/photophore/tests/text_runs.rs`, snapshots `crates/photophore/tests/snapshots/text_lines_*.png`

**Interfaces:**
- Consumes: `VisualLine`, `visual_map`, `mirrored`, `steers` (Task 2); `TextStyle`, `install_fonts` (Task 1); `look` (1a).
- Produces, in `photophore::text`:

```rust
/// A stretch of a line to hand to egui as one piece.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawRun {
    /// The letters to hand over: as typed for a stretch of Hebrew or Arabic letters and their points, which
    /// egui sets from the right itself; in the order drawn, brackets turned, for anything else.
    pub text: String,
    pub hebrew: bool,
    /// For each place of the stretch on the screen, left to right: which typed letter of the line stands there.
    pub places: Vec<usize>,
}
pub fn draw_runs(line: &str, map: &VisualLine) -> Vec<DrawRun>;
/// One line laid in reading order: each run's galley and where it starts, and the line's width.
pub struct SetLine { pub runs: Vec<(f32, std::sync::Arc<egui::Galley>)>, pub width: f32, pub height: f32, pub map: VisualLine }
pub fn set_line(ctx: &egui::Context, line: &str, font: &egui::FontId, colour: egui::Color32, base: Option<bool>) -> SetLine;
/// Paints `text` (lines split at '\n') with the block's corner or edge named by `anchor` at `at`; every line
/// is aligned to the anchor's side (plan's call: the caller says where a line stands; a Hebrew line that should
/// start at the right is painted with a right anchor). Returns the rect it took.
pub fn paint_text(painter: &egui::Painter, at: egui::Pos2, anchor: egui::Align2, text: &str, style: TextStyle, colour: egui::Color32) -> egui::Rect;
/// A label in the text scale, in the theme's text colour unless told otherwise. Publishes its text as its name.
pub struct Text<'a> { /* text, style, colour: Option<Color32> */ }
impl<'a> Text<'a> { pub fn new(text: &'a str) -> Self; pub fn style(self, style: TextStyle) -> Self; pub fn colour(self, colour: egui::Color32) -> Self; }
impl egui::Widget for Text<'_>;
```

`draw_runs` is Noctiluca's `draw_runs_of` (`../techno-viz/src/studio/text.rs`) over the new `VisualLine`: a run of letters for which `sets_itself_from_the_right` holds (U+0590 to U+08FF, U+FB1D to U+FDFF, U+FE70 to U+FEFE) is handed over as typed; every other run in the order drawn, each letter at a right-to-left place passed through `mirrored`; a letter that `steers` is left out of every run's text and keeps its place at no width.

- [ ] **Step 1: Write the failing tests** in `tests/text_runs.rs` (after `install_fonts` and one frame on a bare context):

```rust
#[test] fn egui_sets_a_hebrew_word_from_the_right_by_itself() {
    // ctx.fonts_mut(|f| f.layout_no_wrap("שלום".into(), TextStyle::Body.font_id(), WHITE)): the row's first glyph (leftmost) is 'ם'
    // and its last is 'ש'. The same for "abc": first 'a'. (If this fails, egui stopped shaping Hebrew runs from the right:
    // draw_runs must then hand Hebrew runs over in the order drawn; stop and record it.)
}
#[test] fn runs_of_a_mixed_line() {
    let line = "שלום abc";
    let runs = draw_runs(line, &visual_map(line, None));
    assert_eq!(runs.iter().map(|r| (r.text.as_str(), r.hebrew)).collect::<Vec<_>>(), [("abc ", false), ("שלום", true)]);
    assert_eq!(runs[1].places, [3, 2, 1, 0]);
}
#[test] fn brackets_are_turned_and_steering_marks_are_not_drawn() {
    let line = "\u{200F}(abc)";
    let text: String = draw_runs(line, &visual_map(line, None)).into_iter().map(|r| r.text).collect();
    assert!(!text.contains('\u{200F}'));
    let line = "(שלום)";
    let runs = draw_runs(line, &visual_map(line, None));
    assert_eq!(runs.first().unwrap().text, "(");                    // the typed ')' drawn first, turned
}
#[test] fn a_set_line_puts_the_latin_left_of_the_hebrew() {
    // set_line(ctx, "שלום abc", Body, WHITE, None): two runs; the run whose galley text is "abc " starts at x 0.0,
    // the Hebrew one at the first run's width; `width` is the sum of the runs' widths; map.from_right is true
}
#[test] fn every_line_of_the_specimen() {
    // A 440x320 board, night, BLUE: paint_text for each of these lines, Body, right-aligned when the line's base is
    // right to left: "Hello, world", "שלום עולם", "שלום world", "Hello עולם 123", "המחיר הוא 120 ₪ (כולל מע״מ)",
    // "שָׁלוֹם עֲלֵיכֶם", "Rust 1.95 ו-egui 0.38", "‏(טקסט)", "a\u{2067}שלום\u{2069}b".
    // harness.snapshot("text_lines_night") (wgpu, 2 pixels per point)
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore --test text_runs` Expected: FAIL.

- [ ] **Step 3: Implement `runs.rs` and `label.rs`.** `Text` measures with `set_line` (each line of its text), allocates that size, paints with `paint_text`, and calls `response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text))`.

- [ ] **Step 4: Run them, writing the snapshot.** `UPDATE_SNAPSHOTS=true cargo test -p photophore --test text_runs` then without it. Expected: PASS, 5 tests.

- [ ] **Step 5: Read the snapshot.** Each of the nine lines must read as it does in a browser: words of a Hebrew line from right to left, a Latin word or a number inside it left to right, the price's "120 ₪" with the sign on the number's right, the points over their letters, the brackets around "טקסט" facing it. A line that reads wrong is a failure of this task: fix and repeat Step 4.

- [ ] **Step 6: Commit.** `git add -A && git commit -m "Setting a line in reading order"`

---

### Task 4: The edit model and the cursor's places

**Files:**
- Create: `crates/photophore/src/text/edit.rs`
- Modify: `crates/photophore/src/text/mod.rs`

**Interfaces:**
- Consumes: `VisualLine`, `visual_map`, `joins_before` (Task 2).
- Produces, in `photophore::text`, moved from `../techno-viz/src/ui/rtl.rs` lines 17 to 357 with their names and signatures unchanged except where `visual_map_as(line, from_right)` becomes `visual_map(line, from_right)`: `Edit` (`new`, `len`, `is_empty`, `selection`, `selected`, `insert`, `backspace`, `delete`, `select_all`, `move_to`, `lines`, `line_of`, `word_start`, `word_end`, `word_at`), `Stop`, `Pin`, `Stops` (`last`, `x`), `stops(map: &VisualLine, widths: &[f32], letters: &[char]) -> Stops`, `beside(stops: &Stops, at: usize, pin: Option<Pin>, to_the_right: bool) -> Option<usize>`, `nearest(stops: &Stops, x: f32) -> (usize, Option<Pin>)`, `wrap(widths: &[f32], letters: &[char], width: f32) -> Vec<(usize, usize)>`.

- [ ] **Step 1: Move the tests first.** From `rtl.rs`'s test module, the ones that need no egui: `letters_are_put_in_and_taken_away_at_the_cursor_whatever_they_are`, `lines_and_words`, `the_cursor_stands_at_the_side_a_letter_is_read_from`, `left_is_left_on_the_screen_in_hebrew_and_in_latin`, `the_arrows_reach_every_place_of_a_mixed_line_and_none_inside_a_letter_and_its_points`, `the_cursor_follows_latin_typed_inside_hebrew`, `a_long_run_of_signs_is_put_in_order_quickly_and_a_byte_order_mark_is_no_letter`, with their helpers, into `edit.rs`. Add:

```rust
#[test] fn points_are_never_split_from_their_letter() {          // Review Focus 3
    let mut e = Edit::new("שָׁלוֹם", 0, None);
    for at in 0..=e.len() { e.move_to(at, false); /* after any move, if at < len the letter at `cursor` is not a point */ }
    // backspace from the end removes a letter with all its points: "שָׁלוֹ" -> after one backspace the text is "שָׁל"
}
```

Write its body as real assertions.

- [ ] **Step 2: Run them.** `cargo test -p photophore edit` Expected: FAIL, `Edit` does not exist.

- [ ] **Step 3: Move the code** (lines 17 to 357 of `rtl.rs`, the parts listed above), against `crate::text::{VisualLine, visual_map, joins_before}`.

- [ ] **Step 4: Run them.** `cargo test -p photophore edit` Expected: PASS, 8 tests. A moved test that fails because it encodes a display order from Noctiluca's own rules is re-derived from the standard: print `visual_map`'s order for its line, check it against UAX #9, change the expected value, and record each such change in the ledger with the line and the old and new value. A failure for any other reason is a fault of the move: fix the code, not the test.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "The edit model and the cursor's places, from Noctiluca"`

---

### Task 5: The text field

**Files:**
- Create: `crates/photophore/src/text/field.rs`
- Modify: `crates/photophore/src/text/mod.rs`
- Test: `crates/photophore/tests/text_field.rs`

**Interfaces:**
- Consumes: Task 4's `Edit`, `stops`, `beside`, `nearest`, `wrap`; Task 3's `draw_runs`, `set_line`; Task 1's `TextStyle`; 1a's `look`, `surface`, `Role::Well`.
- Produces, in `photophore::text`:

```rust
pub struct TextField<'a> { /* moved from rtl.rs `Field` */ }
impl<'a> TextField<'a> {
    pub fn singleline(text: &'a mut String) -> Self;
    pub fn multiline(text: &'a mut String) -> Self;
    pub fn id_salt(self, salt: impl std::hash::Hash) -> Self;
    pub fn hint_text(self, hint: impl Into<String>) -> Self;
    pub fn label(self, label: impl Into<String>) -> Self;   // the name it publishes
    pub fn desired_width(self, width: f32) -> Self;
    pub fn desired_rows(self, rows: usize) -> Self;
    pub fn style(self, style: TextStyle) -> Self;           // default Body
}
impl egui::Widget for TextField<'_>;
```

Moved from `rtl.rs` lines 358 to 850 (`Laid`, `row_of`, `lay_line`, `Kept`, `Past`, `Field`), with three changes: it draws itself as the Well Sagi chose (decision row 20: `surface(.., Role::Well, 0.0)`, 44 points high for one line, a 1.5-point accent edge while it has focus, corner radius 13.2), its text in `TextStyle`'s families, and it publishes `WidgetInfo::text_edit(enabled, previous text, current text, hint)` with the label as its name. `frame(false)` and `font(..)` do not move (plan's call: the field always draws its Well and sets text in the scale). Pasted or typed new lines and tabs in a single-line field become spaces.

- [ ] **Step 1: Write the failing tests** in `tests/text_field.rs`: move the field tests of `rtl.rs` that drive egui (`a_click_puts_the_cursor_in_and_what_is_typed_goes_where_it_is`, `in_a_hebrew_line_a_click_at_the_right_is_the_lines_start_and_left_is_onwards`, `shift_selects_and_what_is_selected_is_cut_copied_and_pasted_over`, `a_field_of_several_lines_takes_enter_and_the_arrows_go_up_and_down`, `the_letters_places_add_up_to_the_line_as_it_is_drawn`, `a_click_at_the_end_of_a_mixed_line_is_the_lines_end_on_that_side`, `a_slip_in_a_field_is_undone_in_the_field`, `a_long_line_in_a_field_of_several_wraps_and_a_click_on_its_second_row_is_there`, `a_field_is_as_tall_as_a_button_and_forgets_its_selection_when_the_cursor_leaves`, `odd_texts_and_small_fields_do_not_fall_over`) onto `TextField`, with `install_fonts` before the first frame. Add:

```rust
#[test] fn a_single_line_field_takes_no_new_line() {               // Review Focus 4
    // a singleline field with focus; paste "one\ntwo\tthree" (Event::Paste); the text is "one two three"
}
#[test] fn the_field_says_what_it_is() {
    // TextField::singleline(&mut "שלום".into()).label("Show name"): harness.get_by_label("Show name") exists,
    // its role is TextInput and its value is "שלום"
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore --test text_field` Expected: FAIL.

- [ ] **Step 3: Move and adapt `Field`.** Port what egui 0.37 calls changed in 0.38 (for example `Id::new` to `Id::unique`); record each in the ledger.

- [ ] **Step 4: Run them.** `cargo test -p photophore --test text_field` Expected: PASS, 12 tests. Moved tests that encode a display order are re-derived as in Task 4, and recorded.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "The text field, from Noctiluca, as a Well"`

---

### Task 6: The interface's direction

**Files:**
- Modify: `crates/photophore/src/theme.rs` (`Direction`, `Theme::direction`, `Look::rtl`), `crates/photophore/Cargo.toml` (`sys-locale = "0.3"`)
- Test: `crates/photophore/tests/theme.rs` (two more tests)

**Interfaces:**
- Consumes: `Theme`, `Look`, `look` (1a).
- Produces, in `photophore::theme`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Direction { #[default] Auto, Ltr, Rtl }
// Theme gains `pub direction: Direction` (default Auto) and `pub fn direction(self, d: Direction) -> Theme`.
// Look gains `pub rtl: bool`: Ltr false, Rtl true, Auto by the system's language.
/// Whether a language tag (en-US, he-IL, ar, fa, ur, yi, ...) is written from the right.
pub fn rtl_language(tag: &str) -> bool;
```

Auto reads `sys_locale::get_locale()` once and remembers it in `ctx.data`; with no answer it is left to right. The layout of plan 1c reads `look.rtl` to put "start" and "end" on their sides; until then the gallery uses it to set its own sides.

- [ ] **Step 1: Write the failing tests** (in `tests/theme.rs`):

```rust
#[test] fn languages_written_from_the_right() {
    for tag in ["he", "he-IL", "iw", "ar", "ar-EG", "fa", "ur", "yi"] { assert!(rtl_language(tag), "{tag}"); }
    for tag in ["en", "en-US", "de-DE", "", "hebrew"] { assert!(!rtl_language(tag), "{tag}"); }
}
#[test] fn a_fixed_direction_is_kept() {
    // install Theme::default().direction(Direction::Rtl): look.rtl; Direction::Ltr: !look.rtl
}
```

- [ ] **Step 2: Run them.** `cargo test -p photophore --test theme` Expected: FAIL.

- [ ] **Step 3: Implement.**

- [ ] **Step 4: Run them.** `cargo test -p photophore --test theme` Expected: PASS, 10 tests. Then `cargo test -p photophore` Expected: all pass.

- [ ] **Step 5: Commit.** `git add -A && git commit -m "The interface's direction"`

---

### Task 7: The gallery's Text page

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (`Page::Text`, a Direction combo on the bar), `crates/photophore-gallery/tests/gallery.rs`, its snapshot, `README.md`

**Interfaces:**
- Consumes: everything Tasks 1 to 6 produce.
- Produces: `Page::Text` in `photophore_gallery`.

The page: the five styles as `Text`, each with its name, size and weight ("Title  24 · 700"); the nine lines of Task 3's specimen, each on its side; two `TextField`s, one with "Friday night" and one with "ליל שישי", labelled "Show name" and "שם המופע". The bar gains a Direction combo (Auto, Ltr, Rtl); with Rtl the page's labels stand on the right.

- [ ] **Step 1: Add to the tests:** `every_combination_draws` also runs `Page::Text` and both fixed directions; a new `the_text_page_has_both_fields` finds the two fields by their labels; a new snapshot `gallery_text_blue_soft_night`.

- [ ] **Step 2: Run them.** `cargo test -p photophore-gallery` Expected: FAIL.

- [ ] **Step 3: Implement the page and the combo.**

- [ ] **Step 4: Run them, writing the snapshot.** `UPDATE_SNAPSHOTS=true cargo test -p photophore-gallery` then without it. Expected: PASS, 4 tests (the snapshot test now writes two pictures). Read the Text page snapshot as in Task 3, Step 5.

- [ ] **Step 5: The whole workspace.** `cargo test --workspace` Expected: all pass. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all -- --check` Expected: no output.

- [ ] **Step 6: Update `README.md`** (Status: phase 1b done, with the date; Where to pick up: plan 1c, layout) and commit. `git add -A && git commit -m "The gallery's Text page"`
