# Photophore Phase 1e: Small Feedback Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The kit tells people what is happening: toasts (Card), the loading wheel (Bars in a Wave), the six progress bars (Fill, Tall, Sweep, Shimmer with the Soft sheen, Steps, Ring), each in the look Sagi chose; and the two pieces of feedback that had no option round (the skeleton, and the success and failure states of a button and a field) are drawn as option boards for him to choose from before they are built.

**Architecture:** A `feedback` module in the `photophore` crate, drawing through the theme's `Look`, `surface()` and the kit's icons and text, as the components of 1d do. Every moving piece is driven by `ui.input(time)` and asks for a repaint only while it moves; reduced motion slows or stills it. Toasts live in a `Toasts` queue kept in egui's memory and are drawn on a layer of their own.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38.

**Spec:** `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md`, section "משובים קטנים"; decisions rows 23 to 26 and 30 in `docs/design-decisions.md` and their notes (toasts: four kinds, the palette's green, yellow and red beside the accent, lighter by night and deeper by day, an action as quiet text at the far end before the close mark, a job's thin progress line along the bottom). Drawings to build from: `../squircle-ui/src/toast_board.rs` (Card), `../squircle-ui/src/loaders_board.rs` (`bars` kind 0, `bar`, `track`, `sheen` kind 0).

## Global Constraints

- egui `0.38`, Rust `1.95`; dependencies from crates.io only; names and gallery text in English; Hebrew and right to left tested in every piece.
- Draw only through egui's painter. No shaders.
- Looks are the chosen ones; no piece is built whose look he has not chosen (the skeleton and the success and failure states are option boards in this plan, built in a later one).
- Motion: nothing repaints when nothing moves; with reduced motion the loader and the sheen still show work but slowly, without travel.
- The repository stays local.

## Review Focus

1. Many toasts at once (20 pushed in one frame), a toast with a 2,000-letter Hebrew text, a toast pushed while another is leaving: no panic, at most a fixed number shown (4), the rest wait, nothing drawn off screen, and each leaves on time.
2. A progress value outside 0..1, NaN, or a Steps bar with 0 steps or 10,000: no panic, the bar drawn sanely.
3. Time going backwards, standing still, or jumping (a laptop waking): loaders and sheens stay finite and do not spin forever in a repaint loop when hidden.
4. Reduced motion: loaders and sheens keep showing that work goes on without sweeping travel; toasts appear and leave without sliding.
5. From the right: toasts stand at the leading bottom corner as the language reads, the close mark and action at the far end, progress fills from the right, the ring still runs clockwise.

---

### Task 1: Progress bars and the sheen

**Files:** Create `crates/photophore/src/feedback/mod.rs`, `feedback/progress.rs`, `feedback/sheen.rs`; modify `lib.rs` (`pub mod feedback;`). Test `tests/feedback_progress.rs`.

**Interfaces:**

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProgressKind { Fill, Tall, Sweep, Shimmer, Steps(u32), Ring }
pub struct Progress<'a> { /* kind, value: f32 (0..1; ignored by Sweep), label: Option<&'a str>, detail: Option<&'a str> (the right-hand text, e.g. "62%" or "Step 2 of 5"), width: Option<f32> */ }
impl<'a> Progress<'a> {
    pub fn fill(value: f32) -> Self; pub fn tall(value: f32) -> Self; pub fn sweep() -> Self;
    pub fn shimmer(value: f32) -> Self; pub fn steps(done: u32, of: u32) -> Self; pub fn ring(value: f32) -> Self;
    pub fn label(self, label: &'a str) -> Self; pub fn detail(self, detail: &'a str) -> Self; pub fn width(self, width: f32) -> Self;
}
impl egui::Widget for Progress<'_>; impl Piece for Progress<'_>;    // AccessKit: role ProgressIndicator, numeric value 0..1 (none for Sweep), label
/// The Soft sheen: a band 144 wide crossing `over` (clipped to it), 1.1 s across, 0.9 s at rest.
pub fn sheen(painter: &egui::Painter, over: egui::Rect, time: f64, reduced: bool);
```

Looks (from `loaders_board.rs`): a label line (12.5 Strong text at the reading start, the detail 12.5 Strong muted at the far end), then the bar. Fill and Sweep: an 8-high round hollow (`hollow`), the fill a round accent bar, never shorter than its height; Tall: 22 high, radius h·0.32, inset 3; Shimmer: Tall with the Soft sheen over the fill (`docs/component-looks.md` "Sheen"); Steps: n cells 8 high, 6 apart, done cells full, the current one filling; Ring: a 40-wide ring of 6-thick well with fine 1 px edges at r ± 3, the arc 4 wide in the accent (night: `mix(accent, white, 0.18)`), from the top clockwise in both directions, the value 11.5 Strong in its middle, label and detail beside it. Sweep: a piece 35 % long crossing every 1/3 of the loop (ease in-out); from the right it crosses leftward. All fills run from the reading start.

- [ ] **Step 1: Failing tests:** `the_six_heights` (Fill 8 + label line, Tall 22 + label line, Ring 46); `values_are_held_in_range` (−1, 2, NaN, steps(3, 0), steps(9999, 10000): no panic, no NaN in `bad_points`, AccessKit value within 0..1); `from_the_right_it_fills_from_the_right` (Fill 0.25 from the right: the accent fill's right edge is the bar's right edge); `the_sheen_rests_and_crosses` (at t = 0.3 s a band is drawn inside the fill, at t = 1.5 s none; never outside `over`); `nothing_moves_nothing_repaints` (a Fill bar alone: no repaint requested; a Sweep: a repaint requested); snapshot `progress_{night,day}`.
- [ ] **Steps 2–4** run (FAIL), implement, run (PASS), read the snapshots against `../squircle-ui/renders/loaders/still.png`.
- [ ] **Step 5: Commit** "Progress bars and the sheen".

### Task 2: The loading wheel

**Files:** Create `feedback/loader.rs`. Test `tests/feedback_loader.rs`.

**Interfaces:** `pub struct Loader { /* size (default 20), colour: Option<Color32>, label (AccessKit, default "Loading") */ }` with `new()`, `size(f32)`, `colour(Color32)`, `label(&str)`; Widget + Piece; and `pub fn paint_loader(painter, centre, size, colour, time, reduced)` for use inside other components (a busy button).

Look: four bars, each 0.14 × size wide, 0.245 × size apart, height `(0.3 + 0.7·(0.5 + 0.5·sin(τ(4t − 0.21k))))·size` (at least the width), round, centred on the line; one wave through them four times in four seconds. Reduced motion: the same bars, moving at a quarter of the speed. AccessKit role `ProgressIndicator` with its label and no value.

- [ ] **Step 1: Failing tests:** `four_bars_in_a_wave` (at t = 0 and t = 0.125: four filled shapes; their heights differ between the two times; every height between 0.3 and 1.0 of size, at least the width); `odd_time_does_not_fall_over` (time NaN, negative, 1e12); `it_says_what_it_is`; snapshot `loaders_{night,day}` at 16, 20, 56 and on an accent plate.
- [ ] **Steps 2–5**, commit "The loading wheel". Then replace the busy button's turning arc (1d) with `paint_loader`: a test in `tests/widgets_button.rs` that a busy button paints four bars.

### Task 3: Toasts

**Files:** Create `feedback/toast.rs`. Test `tests/feedback_toast.rs`.

**Interfaces:**

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToastKind { #[default] Info, Good, Care, Bad }
#[derive(Clone, Debug, PartialEq)]
pub struct Toast { pub kind: ToastKind, pub title: String, pub text: String, pub action: Option<String>, pub done: Option<f32>, pub seconds: f32 /* how long it stays; 0 = until closed */ }
impl Toast { pub fn info(title: impl Into<String>) -> Self; pub fn good(..); pub fn care(..); pub fn bad(..); pub fn text(self, ..) -> Self; pub fn action(self, ..) -> Self; pub fn done(self, f32) -> Self; pub fn seconds(self, f32) -> Self; }
/// The queue: `Toasts::push(ctx, Toast::good("Show saved"))` from anywhere; `Toasts::show(ctx)` once a frame draws them.
pub struct Toasts;
impl Toasts {
    pub fn push(ctx: &egui::Context, toast: Toast) -> u64;              // its id
    pub fn update(ctx: &egui::Context, id: u64, f: impl FnOnce(&mut Toast));  // e.g. a job's done
    pub fn dismiss(ctx: &egui::Context, id: u64);
    /// Draws the toasts; returns the ids whose action was taken this frame.
    pub fn show(ctx: &egui::Context) -> Vec<u64>;
}
```

Look (`toast_board.rs`, Card): a raised card (floating finish, lift 0.8 → `floating(.., Role::Surface, 0.8)`), radius 16, 50 high (66 with text, +8 with a job line), width 360 (or the screen less 32, whichever is less); the kind's icon (`info`, `success`, `warning`, `error`) 20 at 16 + 10 from the reading start, in the kind's colour made readable (night: `mix(hue, white, 0.45 info / 0.1 others)`; day: `mix(hue, black, 0.2 / 0.42 good / 0.5 care)`); title 13.5 Strong, text 12 Body faint 9 below; at the far end the close mark (15, faint) 20 in, and the action (13 Strong, accent text as a quiet button) 40 in; a job line 4 high, 16 in, 13 above the bottom, the track `mix(surface, ink, 0.14)`. Placement: the bottom corner at the reading end (bottom right in left to right, bottom left from the right), 16 from the edges, newest at the bottom, 14 apart, at most 4 shown. They come in by rising 12 and fading (the character's `arrive`), leave by fading (reduced motion: fade only). A toast leaves after `seconds` (default 4; Bad 7; a job never until done or closed); hovering one holds all. Close mark and action are focusable buttons (AccessKit labels "Close" and the action's text); the toast itself has role `Alert` with the title and text as its label.

- [ ] **Step 1: Failing tests:** `a_toast_shows_and_leaves_on_time`; `hovering_holds_them`; `at_most_four_and_the_rest_wait`; `from_the_right_they_stand_at_the_bottom_left`; `close_and_action_by_keyboard`; `a_long_hebrew_toast_stays_on_screen` (Review Focus 1); `twenty_at_once_do_not_fall_over`; snapshot `toasts_{night,day}` (the six of the board).
- [ ] **Steps 2–5**, commit "Toasts".

### Task 4: Option boards for the skeleton and for success and failure

**Files:** Create `crates/photophore-gallery/tests/options_1e.rs` (writes `crates/photophore-gallery/options/skeleton.png` and `options/states.png`, ignored by default, run with `--ignored`).

Not built into the kit in this plan. Draw, with the kit's own pieces, two boards for Sagi:
- **Skeleton** (loading in place of content: a list row with avatar, title, two lines; a card with an image and lines), four looks: 1 **Wash** (well-coloured blocks, a slow Soft sheen across all of them together), 2 **Pulse** (the blocks breathe between well and a little lighter, 1.6 s), 3 **Hollow** (the blocks as small Inset hollows, still), 4 **Lines** (only the text lines, as fine rounded bars, the sheen along each). Night above day.
- **Success and failure** for a button and a field, three looks: 1 **Mark** (the button's label becomes a check or an error mark for 1.2 s; the field's edge turns green or red with a note under it), 2 **Tint** (the plate washes toward green or red and back; the field's well tints), 3 **Shake** (failure shakes the control 3 times, 4 px; success pops it 1.03; the field's note appears). Each shown as a strip of frames (before, during, after).

- [ ] **Step 1:** write the boards as an ignored test; run `cargo test -p photophore-gallery --test options_1e -- --ignored`; read both pictures; fix anything that overlaps or reads wrong.
- [ ] **Step 2: Commit** "Option boards: skeleton, success and failure". The report to Sagi shows both boards and asks for his pick; the pieces are built in a later plan.

### Task 5: The gallery's Feedback page

**Files:** Modify `crates/photophore-gallery/src/lib.rs` (`Page::Feedback`), `tests/gallery.rs`, `README.md`.

The page: the six progress bars (values from a slider on the page, the Sweep and Shimmer moving), loaders at three sizes and on a button, and buttons that push each kind of toast (one with Undo, one a job that fills over 5 s). Hebrew from the right.

- [ ] **Step 1: Tests:** `every_combination_draws` includes `Page::Feedback` (both directions); snapshots `gallery_feedback_blue_soft_night_{ltr,rtl}` (with two toasts pushed and a frozen time).
- [ ] **Steps 2–4:** run (FAIL), implement, write and read the snapshots.
- [ ] **Step 5:** whole workspace tests, clippy `-D warnings`, fmt check.
- [ ] **Step 6:** README (phase 1e done; pick up: plan 1f, for agents; the two option boards wait for his pick) and commit "The gallery's Feedback page".
