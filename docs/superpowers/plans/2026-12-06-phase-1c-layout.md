# Photophore Phase 1c: Layout (and the deferred fixes) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Photophore lays a screen out in rows, columns, stacks and wrapping rows, measured before they are drawn, spaced only from the scale, breaking by their own width and turning over by themselves when the interface reads from the right; and the seven minor faults left by the reviews of 1a and 1b are fixed first.

**Architecture:** A `layout` module in the `photophore` crate. Everything that can stand in a layout is a `Piece`: it says how much room it needs (`measure`) and draws in the rect it is given (`show`). A container is a `Piece` whose children are `Piece`s; it lays its own children out with `taffy` (flexbox) and memoises its measurements within a frame, so nesting stays cheap. Right to left is done once per container, by mirroring its children's rects inside it. An egui widget goes into a container through `Egui`, which remembers the size it took last frame and asks egui to discard a frame when that size changes.

**Tech Stack:** Rust 1.95, egui 0.38, `taffy` 0.16 (default features off, `std`, `taffy_tree`, `flexbox`), egui_kittest 0.38 (tests).

**Spec:** `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md` (Hebrew), section "פריסה חכמה"; the deferred minors are listed in `README.md` (phase 1a and 1b status lines).

## Global Constraints

- egui `0.38`, Rust `1.95`, licence `MIT OR Apache-2.0`; `taffy` is MIT.
- Dependencies from crates.io only.
- Names, docs and gallery text in English; Hebrew (right to left) is tested in every layout task.
- Draw only through egui's painter. No shaders.
- Gaps and padding only from the scale 4, 8, 12, 16, 24, 32 (the type allows nothing else).
- A container breaks by its own width, never the window's.
- Photophore pieces sit in a plain egui layout, and plain egui widgets sit in a Photophore container (through `Egui`).
- The repository stays local: no remote, no push, no publish.

## Review Focus

1. A container given no room, a negative or NaN width, or a child that measures NaN or infinite: no panic, and nothing drawn at a NaN place. (Tasks 3, 4)
2. Children that need more than the container has: they shrink as far as they can, then the rest is cut by the container's clip, never drawn over its neighbours. (Task 4)
3. Containers nested eight deep: a frame is laid out in well under 16 ms in a release build, because each container memoises its measurements. (Task 4)
4. Right to left: a row's first child stands at the right, "start" alignment is the right, and a row inside a row is turned over once, not twice. (Task 4)
5. An egui widget whose size changes every frame (an animated label): at most one discarded frame per change, and no frame loop when the size flips back and forth. (Task 3)

---

### Task 1: The fixes left from 1a

**Files:**
- Modify: `crates/photophore/src/shape.rs` (`corner_radius`), `crates/photophore/src/surface.rs` (Satin on Accent), `crates/photophore/src/motion.rs` (spring state freed)
- Create: `crates/photophore/tests/common/mod.rs` (`fn bad_points(shapes: &[ClippedShape]) -> Vec<String>`)
- Modify: `crates/photophore/tests/surface.rs`, `crates/photophore-gallery/tests/gallery.rs` (use a points walk instead of `visual_bounding_rect`)

**Interfaces:**
- Produces: `photophore::surface::satin_ends(fill: Color32, role: Role) -> (Color32, Color32)` (top, bottom of a Satin fill); `photophore::motion::springs_kept(ctx: &Context) -> usize` (how many springs egui's memory holds; for tests).

- [ ] **Step 1: Write the failing tests.**
  - `shape`: `corner_radius(rect, -5.0, Softness::Soft) == 0.0` and `corner_radius(rect, f32::NAN, ..) == 0.0`.
  - `surface`: for every scheme in `Scheme::ALL`, night and day, `contrast(tokens.on_accent, satin_ends(tokens.accent, Role::Accent).0) >= 4.5`.
  - `motion`: a frame that uses 100 springs with fresh ids, then 120 frames that use none: `springs_kept(&ctx) == 0`; a spring used every frame is still there and keeps its value.
  - `tests/common::bad_points`: a `Shape::line(vec![pos2(0,0), pos2(f32::NAN, 1)], ..)` is reported (the old `visual_bounding_rect` check missed it, because `f32::min` skips NaN). Wire it into `tests/surface.rs` and the gallery's `every_combination_draws`.
- [ ] **Step 2: Run them.** `cargo test -p photophore` Expected: the four new checks fail.
- [ ] **Step 3: Implement.** `corner_radius`: a radius that is not finite or below 0 is 0. Satin on `Role::Accent`: the top end is the fill itself and only the bottom darkens (other roles unchanged). Springs: each `Kept` carries the pass it was last used in; once a pass (the first `spring_from` call of the pass) springs not used for 60 passes are removed from egui's memory; a registry of live ids is kept in one `ctx.data` entry. `bad_points` walks `Shape::Vec`, `Path`, `LineSegment`, `Circle`, `Ellipse`, `Rect`, `Mesh` vertices, `Text` position and `QuadraticBezier`/`CubicBezier` points.
- [ ] **Step 4: Run them.** `cargo test --workspace` Expected: all pass.
- [ ] **Step 5: Commit.** `git commit -m "The fixes left from 1a"`

### Task 2: The fixes left from 1b

**Files:**
- Modify: `crates/photophore/src/text/runs.rs`, `crates/photophore/src/text/field.rs`
- Test: `crates/photophore/tests/text_runs.rs`, `crates/photophore/tests/text_field.rs`

- [ ] **Step 1: Write the failing tests.**
  - `the_arabic_letter_mark_is_not_drawn`: for `"ב\u{061C}ב"`, no run's text contains U+061C, and `set_line`'s width equals that of `"בב"` within 0.5.
  - `a_hebrew_stretch_under_an_override_is_drawn_as_overridden`: for `"\u{202D}שלום\u{202C}"` (forced left to right), the drawn glyphs left to right are `ש ל ו ם` (read from the laid galleys' glyphs, empty tails left out).
  - `other_line_separators_are_spaces_in_one_line`: pasting `"a\u{2028}b\u{2029}c\u{85}d\u{0B}e\u{0C}f"` into a single-line field gives `"a b c d e f"`; into a field of several lines each becomes `'\n'`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.** In `draw_runs`, a letter that `steers` is left out of a Hebrew stretch's text as of any other (it keeps its place). A Hebrew stretch whose places run upwards (it stands left to right, under LRO) is handed over one letter at a time in drawn order (each its own run), since egui would turn a stretch of Hebrew round. In the field, `lay_line` gives a letter that `steers` no width. Paste and typed text: U+2028, U+2029, U+0085, VT and FF are line breaks (a space in one line, `'\n'` in several).
- [ ] **Step 4: Run them.** `cargo test -p photophore` Expected: all pass.
- [ ] **Step 5: Commit.** `git commit -m "The fixes left from 1b"`

### Task 3: Pieces, the scale, and egui inside

**Files:**
- Create: `crates/photophore/src/layout/mod.rs`, `src/layout/piece.rs`, `src/layout/space.rs`, `src/layout/egui_piece.rs`
- Modify: `crates/photophore/src/lib.rs` (`pub mod layout;`), `src/text/label.rs`, `src/text/field.rs` (implement `Piece`), `Cargo.toml` (`taffy`)
- Test: `crates/photophore/tests/layout_pieces.rs`

**Interfaces:**
- Produces, in `photophore::layout`:

```rust
/// The spacing scale. Gaps and padding take nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Space { #[default] None, S4, S8, S12, S16, S24, S32 }
impl Space { pub fn points(self) -> f32; }

/// Anything that can stand in a layout.
pub trait Piece {
    /// The size it needs. `max` may be infinite on either axis; a finite answer never exceeds a finite max on the width.
    fn measure(&mut self, ui: &egui::Ui, id: egui::Id, max: egui::Vec2) -> egui::Vec2;
    /// Draws in `rect`.
    fn show(&mut self, ui: &mut egui::Ui, id: egui::Id, rect: egui::Rect);
    /// How it takes part in its container: grow, shrink, align. Default: no grow, shrink 1, aligned as the container says.
    fn item(&self) -> Item { Item::default() }
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Item { pub grow: f32, pub shrink: f32, pub align: Option<Align> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Align { #[default] Start, Center, End, Stretch }

/// An egui widget (or several) inside a Photophore container.
pub struct Egui<'a> { /* add: Option<Box<dyn FnOnce(&mut Ui) + 'a>> */ }
impl<'a> Egui<'a> { pub fn new(add: impl FnOnce(&mut egui::Ui) + 'a) -> Self; }
/// Room that grows to fill, or a fixed space from the scale.
pub struct Spacer { /* .. */ }
impl Spacer { pub fn grow() -> Self; pub fn fixed(space: Space) -> Self; }
```

`Text` and `TextField` implement `Piece` (Text: its measured size; TextField: its desired width, or the room given, by its height; shown through `ui.put`). `Egui::measure` returns the size the same `id` took last frame (`ctx.data`), or `(min(max.x, 120), 24)` the first time; `Egui::show` runs the closure in a child `Ui` with `max_rect = rect` and id `id`, and when its `min_rect` size differs from the remembered one by more than 0.5 it stores the new size and calls `ctx.request_discard("photophore: a widget changed size")`. A size that flips back to the one before last is not discarded again (Review Focus 5): keep the last two sizes.

- [ ] **Step 1: Write the failing tests** in `tests/layout_pieces.rs`: `the_scale` (`[S4..S32]` points are 4, 8, 12, 16, 24, 32, `None` 0); `text_measures_what_it_draws` (a `Text`'s measure equals the rect `ui.add(Text..)` allocates); `a_field_measures_its_well` (singleline height 44, width the desired width when it fits, else `max.x`); `an_egui_widget_settles_after_one_discarded_frame` (an `Egui` holding a button "Save" shown via a container-less helper `piece_frame` in the test: frame 1 asks for a discard, frame 2 measures the button's real size and asks for none); `a_widget_that_keeps_changing_does_not_loop` (an `Egui` whose label alternates "a"/"a long label" every frame: from the third frame on, no discard is asked).
- [ ] **Step 2: Run them.** `cargo test -p photophore --test layout_pieces` Expected: FAIL, `photophore::layout` does not exist.
- [ ] **Step 3: Implement** `space.rs`, `piece.rs`, `egui_piece.rs` and the two `Piece` impls; `Spacer` measures `(0, 0)` with `grow: 1.0` or the fixed space on both axes. Tests read whether a discard was asked from `FullOutput.platform_output.request_discard_reasons` (egui 0.38); egui itself runs the pass again up to `Options::max_passes`, so a test that wants to see one pass at a time sets `max_passes` to 1.
- [ ] **Step 4: Run them.** Expected: PASS, 5 tests.
- [ ] **Step 5: Commit.** `git commit -m "Pieces, the spacing scale, and egui inside"`

### Task 4: Rows, columns and wrapping rows

**Files:**
- Create: `crates/photophore/src/layout/flex.rs`
- Test: `crates/photophore/tests/layout_flex.rs`

**Interfaces:**
- Consumes: Task 3's `Piece`, `Item`, `Align`, `Space`; `look(ui).rtl` (1b).
- Produces:

```rust
pub struct Row<'a> { /* children: Vec<Box<dyn Piece + 'a>>, gap, padding, align, justify, wrap, stack_below, id_salt */ }
pub struct Column<'a> { /* the same, on the other axis */ }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Justify { #[default] Start, Center, End, SpaceBetween }
impl<'a> Row<'a> {
    pub fn new() -> Self;
    pub fn wrapping() -> Self;                         // a Wrap: children flow onto new rows
    pub fn gap(self, gap: Space) -> Self;              // between children, and between wrapped rows
    pub fn padding(self, padding: Space) -> Self;
    pub fn padding_xy(self, x: Space, y: Space) -> Self;
    pub fn align(self, align: Align) -> Self;          // cross axis
    pub fn justify(self, justify: Justify) -> Self;    // main axis
    pub fn stack_below(self, width: f32) -> Self;      // narrower than this, it is a Column
    pub fn id_salt(self, salt: impl std::hash::Hash) -> Self;
    pub fn add(self, piece: impl Piece + 'a) -> Self;
    pub fn add_item(self, piece: impl Piece + 'a, item: Item) -> Self;
    /// In a plain egui layout: takes the available width, its measured height, and draws.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response;
}
// Column<'a>: the same methods (no `wrapping`, no `stack_below`).
// Both implement Piece.
```

(Plan's call: `Wrap` is `Row::wrapping()`, not a type of its own, so a Row that wraps keeps every Row method.)

How: each container builds a one-level `taffy::TaffyTree` per layout: a root node with its style (flex direction, wrap, gap, padding, align_items, justify_content), one leaf per child with the child's `Item` (flex_grow, flex_shrink, align_self) and a measure function that calls the child's `measure` with the room taffy offers (`AvailableSpace::Definite(w)` → `w`, `MinContent`/`MaxContent` → infinite; a known dimension overrides). `measure` memoises its answer per `max` (rounded to 0.5) in the container for the frame; `show` lays out once at the rect's size, then, when `look(ui).rtl`, mirrors each child rect inside the container (`x' = left + right - x - w`), then shows each child with id `container_id.with(index)`. Every rect is checked: a non-finite rect is not shown. The container clips its children to its rect. `show(ui)` for a plain egui layout: width `ui.available_width()`, height = measured, `ui.allocate_exact_size`, then shows in it.

- [ ] **Step 1: Write the failing tests** in `tests/layout_flex.rs` with fixed-size test pieces (`Block(w, h)`, recording the rect it was shown in through a shared `Rc<RefCell<Vec<Rect>>>`):
  - `a_row_puts_its_children_side_by_side_with_the_gap` (three 40×20 blocks, gap S8, padding S12, in a 300 wide row: x = 12, 60, 108; y = 12; measured height 44).
  - `grow_takes_the_rest` (block, `Spacer::grow()`, block in 300: the second block's right edge is at 300 − padding).
  - `a_column_stacks_and_aligns` (Align::Center centres narrower blocks; Align::Stretch widens them to the inner width).
  - `justify_space_between`.
  - `a_wrapping_row_breaks_by_its_own_width` (six 60×20 blocks, gap S8, in 200: three rows of two... compute: 60+8+60=128, +8+60=196 ≤ 200 → three per row, two rows; in 130: two per row, three rows).
  - `stack_below_turns_a_row_into_a_column` (at 500 side by side, at 300 with `stack_below(400)` one under the other).
  - `right_to_left_turns_a_row_over_once` (install `Theme::default().direction(Direction::Rtl)`: in a 300 row, the first block's right edge is 300 − 12; a row inside a row: its first block is still the rightmost within the inner row; `Align::Start` in a column puts narrower blocks at the right).
  - `too_much_content_shrinks_then_is_clipped` (four 120×20 blocks with shrink 0 in 300: every child rect lies within the container's clip when drawn; no rect has NaN).
  - `odd_room_does_not_fall_over` (rows shown in widths 0, −10, NaN, infinity; a child measuring NaN or infinity: no panic, every shown rect finite — use `tests/common::bad_points` on the frame's shapes).
  - `eight_deep_is_quick` (release only: `#[cfg_attr(debug_assertions, ignore)]`; eight nested rows/columns, each with three Text children: 100 frames under 1.6 s).
- [ ] **Step 2: Run them.** `cargo test -p photophore --test layout_flex` Expected: FAIL.
- [ ] **Step 3: Implement `flex.rs`.**
- [ ] **Step 4: Run them.** `cargo test -p photophore --test layout_flex` and `cargo test -p photophore --release --test layout_flex eight_deep` Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "Rows, columns and wrapping rows"`

### Task 5: Stacks

**Files:**
- Create: `crates/photophore/src/layout/stack.rs`
- Test: `crates/photophore/tests/layout_flex.rs` (two more)

**Interfaces:**
- Produces: `pub struct Stack<'a>` with `new()`, `align(self, h: Align, v: Align)`, `padding(Space)`, `add`, `show(ui)`; implements `Piece`. Children are drawn one over the other in the order added; the stack's size is the largest child's plus padding; each child is placed by the stack's alignment (`Stretch` fills), `Start` meaning the right when `look.rtl`.

- [ ] **Step 1: Tests.** `a_stack_is_as_big_as_its_biggest_child_and_draws_in_order` (a 100×60 and a 40×20 block centred: the small one's rect is centred in the big one's, and it is shown second); `a_stack_starts_on_the_right_from_the_right`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement** (no taffy: max of the children's measures).
- [ ] **Step 4: Run them.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "Stacks"`

### Task 6: The gallery's Layout page

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (`Page::Layout`), `tests/gallery.rs` (pages list, a snapshot pair), `README.md`

The page, built only with Photophore layout: a header `Row` (a Title, `Spacer::grow()`, an `Egui` button "Share"); a `Row::wrapping()` of eight Raised "cards" (each a `Stack` of a `Surface`-drawn piece and a Label `Text`, 140×72, gap S12); a two-pane `Row::stack_below(560)` with a form `Column` (two `TextField`s with captions) and a notes `Column` of Body `Text`; every gap and padding from the scale. A small `SurfacePiece(role)` helper in the gallery draws a surface in its rect (not in the kit: the kit's cards come in 1d).

- [ ] **Step 1: Tests.** `every_combination_draws` includes `Page::Layout` (both directions); snapshots `gallery_layout_blue_soft_night_ltr` and `_rtl` (900×640).
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run, write the snapshots, read them.** In ltr the header's title is at the left and the button at the right, the cards wrap by the page's width, the two panes stand side by side; in rtl all of it is turned over and the Hebrew reads right. A snapshot that shows overlap, clipping of content that should fit, or a pane under the other at 900 wide is a failure of this task.
- [ ] **Step 5: The whole workspace.** `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`: all pass, no output.
- [ ] **Step 6: README** (status: phase 1c done, with the date and the count of tests; Where to pick up: plan 1d, the components and the icon set) **and commit.** `git commit -m "The gallery's Layout page"`
