# Photophore Phase 1d: The Components and the Icon Set Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The 256 approved icons and the base components (`Surface`, `Icon`, `Button`, `IconButton`, `Toggle`, `Checkbox`, `Radio`, `Segmented`, `Slider`, `Badge`, `Chip`, `Divider`, `Tooltip`, with `Text` and `TextField` from 1b) are in the kit, each in the look Sagi chose, in every state, in three or four sizes, with a name and role for AccessKit, keyboard use and a focus ring, in every scheme, finish, softness, mode and direction.

**Architecture:** Two new modules in the `photophore` crate. `icon` holds the icon geometry moved from `../squircle-ui/src/icon_set.rs` and draws an icon by rasterising it once per size with `tiny-skia` into an egui texture (a white mask tinted when drawn), so solid fills, cut-outs and round ends come out exactly as on the sheets Sagi approved. `widgets` holds the components; each is an egui `Widget` and a layout `Piece`, draws through `surface()` and the theme's `Look` (so finishes and softness apply), and shares one small piece of plumbing for states, sizes, the focus ring and springs.

**Tech Stack:** Rust 1.95, egui 0.38, `tiny-skia` 0.12 (BSD-3-Clause), egui_kittest 0.38.

**Spec:** `docs/superpowers/specs/2026-12-06-phase-1-foundations-design.md`, sections "רכיבי בסיס" and "המראה שנבחר לכל רכיב". Numbers for every chosen look: `docs/component-looks.md` (read out of the boards he chose from; the source for sizes and colour rules).

## Global Constraints

- egui `0.38`, Rust `1.95`, licence `MIT OR Apache-2.0`; dependencies from crates.io only (`tiny-skia` is BSD-3-Clause, permissive).
- Names, docs and gallery text in English; Hebrew and right to left tested in every component.
- Draw only through egui's painter (a texture drawn by the painter is fine). No shaders.
- Every component: states rest, hover, pressed, focused, disabled; a name and role in AccessKit; keyboard use; a focus ring; works in all 12 schemes, 3 finishes, 4 softnesses, night and day, and from the right.
- Looks are the chosen ones (`docs/component-looks.md`), drawn on the kit's tokens and surfaces, not the boards' hex values. Divider and Chip had no option round: they follow the boards' drawn uses and are shown to Sagi in the report before they count as closed.
- Text in components from the text scale (`TextStyle`) or the sizes the looks fix; colours from tokens.
- The repository stays local: no remote, no push, no publish.

## Review Focus

1. A component whose label is Hebrew, mixed, empty or far longer than its room: no panic, nothing drawn past its rect, the label set in reading order. (Tasks 4–8)
2. Keyboard only: Tab reaches every component in order, Space or Enter acts on buttons, switches, checkboxes, radios and segments, the arrows move sliders and segments (turned over from the right), and focus is always visible. (Tasks 3–7)
3. An icon name that does not exist, a size of 0, NaN or 500, or a pixels-per-point change mid-run: no panic, no texture leak (the cache is bounded), the right sharpness after the change. (Task 2)
4. A disabled component: no hover, no press, no change, no focus by Tab, and it reads as disabled in AccessKit. (Tasks 3–7)
5. A slider given a range of zero width, a value outside its range, NaN, or a step larger than the range: no panic, the value clamped, the fill drawn sanely. (Task 6)

---

### Task 1: The icon set's geometry

**Files:**
- Create: `crates/photophore/src/icon/mod.rs`, `crates/photophore/src/icon/geometry.rs` (moved from `../squircle-ui/src/icon_set.rs`: `Kind`, `Part`, `arc`, `ring`, `soft`, `ease`, `rrect`, the part helpers, `slashed`, `badged`, `contained`, `solid_stroke`, and every icon of `all()`), `crates/photophore/src/icon/names.rs` (nothing but lookup)
- Test: `crates/photophore/tests/icon_geometry.rs`

**Interfaces:**
- Produces, in `photophore::icon`:

```rust
pub use geometry::{Kind, Part};
/// An icon's drawing on a 24-unit grid centred at 0,0.
pub struct IconDef { pub name: &'static str, pub group: Group, pub parts: Vec<Part> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group { Interface, Navigation, State, Things, Doing, Media, Stage, World, People }
pub fn all() -> &'static [IconDef];            // built once (OnceLock), 256 icons
pub fn get(name: &str) -> Option<&'static IconDef>; // O(1) by a map built once
pub fn names() -> impl Iterator<Item = &'static str>;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Variant { #[default] Plain, Slashed, Badged, Circle, Square }
pub fn parts(def: &IconDef, variant: Variant) -> Vec<Part>;
pub fn solid_stroke(parts: &[Part]) -> f32;     // 1.6 ..= 2.3
```

(Plan's call: the Hebrew review texts (`purpose`) do not move; group names become English. Group of each icon: map the Hebrew group constants of `icon_set.rs` one to one; add `World` and `People` only if block H uses them, else drop them.)

- [ ] **Step 1: Failing tests:** `there_are_256_with_names_of_their_own` (count 256, names unique, kebab-case ASCII); `every_part_stays_on_its_grid` (every point finite and within ±10.5, every part ≥ 2 points); `no_icon_has_a_sharp_point` (the roundness check of `squircle-ui/tests/icons.rs`: tightest bend ≥ 0.2, points deduplicated as there); `the_solid_stroke_is_between_1_6_and_2_3` for every icon and every variant; `variants_add_what_they_promise` (`Slashed` adds a `Gap` and a `Line` across; `Badged` a `Clear` and a `Dot`; `Circle`/`Square` start with a `Body` and turn lines into `Cut`); `lookup_is_by_name` (`get("heart")` is some, `get("nope")` none).
- [ ] **Step 2: Run** `cargo test -p photophore --test icon_geometry`. Expected: FAIL.
- [ ] **Step 3: Move** the geometry; `all()` behind a `OnceLock<Vec<IconDef>>`, `get` behind a `OnceLock<HashMap<&str, usize>>`.
- [ ] **Step 4: Run.** Expected: PASS, 6 tests.
- [ ] **Step 5: Commit** "The icon set's geometry, 256 icons".

### Task 2: Drawing icons

**Files:**
- Create: `crates/photophore/src/icon/raster.rs`, `crates/photophore/src/icon/widget.rs`
- Modify: `Cargo.toml` (`tiny-skia = { version = "0.12", default-features = false, features = ["std", "simd"] }` — use whatever features exist without png)
- Test: `crates/photophore/tests/icon_draw.rs`, snapshot `tests/snapshots/icons_sheet_{night,day}.png`

**Interfaces:**
- Produces:

```rust
/// A mask of an icon: alpha only, `side` × `side` pixels, the 24-unit box scaled to it.
pub fn rasterise(parts: &[Part], solid: bool, side: u32) -> Vec<u8>;
pub struct Icon<'a> { /* name, size (points, default 20), solid, variant, colour: Option<Color32> */ }
impl<'a> Icon<'a> {
    pub fn new(name: &'a str) -> Self;
    pub fn size(self, points: f32) -> Self;
    pub fn solid(self, solid: bool) -> Self;
    pub fn variant(self, variant: Variant) -> Self;
    pub fn colour(self, colour: Color32) -> Self;   // default: the theme's text colour
    /// Paints the icon centred in `rect` without allocating: for components.
    pub fn paint(&self, ui: &egui::Ui, rect: egui::Rect, colour: Color32);
}
impl egui::Widget for Icon<'_>;   // allocates size×size; WidgetInfo label = the name
impl Piece for Icon<'_>;
```

How: `rasterise` draws with tiny-skia on a transparent pixmap (`Transform::from_scale(side/24).post_translate(side/2, side/2)`), as `svg()` in `icon_set.rs` draws: line 1.5 units (fine) or `solid_stroke` (solid), round caps and joins; a body outlined (fine) or filled with stroke 1.0 (solid); and every "behind" paint of `svg()` (cut, cover, gap, clear) done with `BlendMode::Clear` so it is a true hole. Fine style line width in pixels is never below 1.2 pixels (as `paint` in `icon_set.rs`). The mask becomes an egui texture of white with that alpha (`ColorImage`, `TextureOptions::LINEAR`), drawn by `painter.image(texture, rect, uv, colour)`. Textures are kept in `ctx.data` keyed by (name, solid, variant, side in pixels); `side` = round(size × pixels_per_point), clamped to 1 ..= 512; at most 512 textures, the least recently used freed. A name that is not in the set draws nothing and logs once (`log::warn` is not a dependency: use `debug_assert!` in debug builds is not allowed either — draw nothing, and the widget's `WidgetInfo` label says `"missing icon: <name>"`). Directional icons are mirrored from the right: `arrow-left`, `arrow-right`, `chevron-left`, `chevron-right`, `undo`, `redo` (only those that exist).

- [ ] **Step 1: Failing tests:** `a_solid_cut_is_a_hole` (rasterise a solid `contained` icon at 48: the pixel at a cut line's middle has alpha 0, a filled pixel 255 — choose points from the parts); `fine_lines_are_never_thinner_than_a_pixel` (at side 12, every line part's middle has alpha > 0); `the_cache_is_reused_and_bounded` (draw `heart` 10 frames: one texture; draw 600 different (name, size) pairs: at most 512 kept); `odd_sizes_and_names_do_not_fall_over` (sizes 0, −1, NaN, 500, 1e9; name "nope": no panic, no NaN in `bad_points`); `mirrored_from_the_right` (`arrow-right` from the right draws with uv x running backwards); snapshot `icons_sheet_night` and `_day`: the first 48 icons fine and solid at 20, and `heart` in all five variants, on a 440×320 board, 2 ppp.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run, write the snapshots, read them** against `../squircle-ui/renders/icons/blocks/A.png`: the same shapes, solid cut-outs open, no jagged edge. Expected: PASS.
- [ ] **Step 5: Commit** "Drawing icons".

### Task 3: What every control shares, and Surface

**Files:**
- Create: `crates/photophore/src/widgets/mod.rs`, `widgets/control.rs`, `widgets/surface.rs`
- Modify: `crates/photophore/src/lib.rs` (`pub mod widgets;`)
- Test: `crates/photophore/tests/widgets_control.rs`

**Interfaces:**
- Produces, in `photophore::widgets`:

```rust
/// The heights controls come in: 30, 38, 44 (the default, as a text field), 48.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ControlSize { Small, Medium, #[default] Regular, Large }
impl ControlSize { pub fn height(self) -> f32; }
/// A control's state this frame, each part gliding (0..1) with the theme's motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State { pub hover: f32, pub press: f32, pub focus: bool, pub enabled: bool }
/// Senses `rect` as a control (click and focus when enabled; nothing when not), and its gliding state.
pub fn control(ui: &mut egui::Ui, id: egui::Id, rect: egui::Rect, enabled: bool) -> (egui::Response, State);
/// The focus ring: 2 px at 3.5 out, around `outline(rect.expand(3.5), radius + 3.5)`.
pub fn focus_ring(ui: &egui::Ui, look: &Look, rect: egui::Rect, radius: f32);
pub fn ring_colour(look: &Look) -> Color32;           // night mix(accent, white, .35), day accent, blended by night
pub fn hollow(ui: &egui::Ui, look: &Look, rect: egui::Rect, radius: f32, fill: Color32); // fill + hollow edge
/// A surface holding a piece: `Surface::new(Role::Raised).padding(Space::S16).radius(20.0).lift(0.3).add(..)`.
pub struct Surface<'a> { /* role, lift, radius, padding, child */ }
impl Piece for Surface<'_>; impl egui::Widget for Surface<'_>;
```

Rules: `control` uses `Sense::click()` and egui's focus (Tab order is the order shown); a disabled control senses nothing and is not focusable (`Sense::hover()` only, and `ui.add_enabled_ui`-style `WidgetInfo.enabled = false`). Hover and press glide with `spring` on `look.character.touch()` (reduced motion honoured by `spring`). `hollow` draws a fill on the outline and the hollow edge of `docs/component-looks.md` (stroke `mix(line, muted, 0.5→0.3 by day)`, top hairline black α120 → α34 by day). Blending a night value and a day value: `lerp by look.night`.

- [ ] **Step 1: Failing tests:** `the_sizes` (30, 38, 44, 48); `a_disabled_control_takes_no_focus_and_no_click` (Tab and a click on a disabled control: no focus, no click; its state never hovers); `hover_glides` (state.hover rises over frames toward 1 when the pointer is over, 0 when it leaves; with reduced motion it still arrives); `the_ring_colour_by_night_and_day`; `a_surface_measures_its_child_and_padding` (a 100×40 block in `Surface` with S16 padding measures 132×72; the child is shown at +16,+16; from the right too).
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run.** Expected: PASS, 5 tests.
- [ ] **Step 5: Commit** "What every control shares, and Surface".

### Task 4: Buttons

**Files:** Create `widgets/button.rs`. Test `tests/widgets_button.rs`.

**Interfaces:**

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonRole { #[default] Primary, Secondary, Quiet, Danger }
pub struct Button<'a> { /* label, role, size, icon: Option<&'a str>, trailing_icon, enabled, busy, width */ }
impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self;   // Primary, Regular
    pub fn primary(label: &'a str) -> Self; pub fn secondary(label: &'a str) -> Self;
    pub fn quiet(label: &'a str) -> Self; pub fn danger(label: &'a str) -> Self;
    pub fn size(self, size: ControlSize) -> Self; pub fn icon(self, name: &'a str) -> Self;
    pub fn trailing_icon(self, name: &'a str) -> Self; pub fn enabled(self, enabled: bool) -> Self;
    pub fn busy(self, busy: bool) -> Self; pub fn min_width(self, width: f32) -> Self;
}
pub struct IconButton<'a> { /* icon, role (Secondary default), size, enabled, label (for AccessKit, required) */ }
impl<'a> IconButton<'a> { pub fn new(icon: &'a str, label: &'a str) -> Self; /* role, size, enabled */ }
// Both: egui::Widget (Response clicked on click, Space or Enter while focused) and Piece.
```

Look: `docs/component-looks.md` "Buttons: Solid". Primary and Danger: `surface(.., Role::Accent, lift)` for the accent (Danger: the same drawing with red, ink by contrast); Secondary: `surface(.., Role::Raised, lift)`; Quiet: no surface, a wash on hover and press. Lift glides 0.10 → 0.42 with hover, 0 pressed. Pressed: the rect scales to 0.97 with `press`. The label in `TextStyle`'s Strong family at the looks' size (clamp(h·0.33, 12.5, 15.5)) through `set_line` (so Hebrew reads right); the icon at round(h·0.46) through `Icon::paint`, leading on the reading-start side (the right from the right). Width: padding h·0.42 each side + content, at least `min_width`. Busy: the spinner in the icon slot, turning (a repaint while busy), the label kept, clicks ignored.

- [ ] **Step 1: Failing tests:** `the_heights_and_the_label_size` (Small 30 / label 12.5 … Large 48 / 15.5); `space_and_enter_press_it` (focus by Tab, Space → `clicked()`, Enter → `clicked()`); `a_disabled_or_busy_button_does_not_click`; `it_says_what_it_is` (role Button, label "Save"; an IconButton's label is its given label, not the icon name); `from_the_right_the_icon_leads_on_the_right` (icon centre right of the label centre); `a_long_label_stays_inside` (a 2,000-letter Hebrew label in a 200-wide Piece rect: no shape past the rect); snapshot `buttons_{night,day}` (every role × rest/hover/pressed/focus/disabled, sizes, an icon button row, a Hebrew row).
- [ ] **Step 2: Run.** FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run, write and read the snapshots** against `../squircle-ui/renders/` buttons sheet (Solid). PASS.
- [ ] **Step 5: Commit** "Buttons".

### Task 5: Toggle, Checkbox, Radio

**Files:** Create `widgets/toggle.rs` (Toggle, Checkbox, Radio). Test `tests/widgets_toggle.rs`.

**Interfaces:**

```rust
pub struct Toggle<'a> { /* on: &'a mut bool, label: Option<&'a str>, size: ToggleSize, enabled */ }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToggleSize { Small, #[default] Regular, Large }   // switch 36×22 / 46×28 / 56×34; box 18 / 22 / 26
pub struct Checkbox<'a> { /* checked: &'a mut bool, mixed: bool, label, size, enabled */ }
pub struct Radio<'a, T: PartialEq + Clone> { /* current: &'a mut T, value: T, label, size, enabled */ }
// new(..), label(..), size(..), enabled(..), Checkbox::mixed(bool); all Widget + Piece; a click, Space or Enter flips / chooses.
```

Look: "Switch, checkbox, radio: Inset". The knob slides with `spring` on `character.touch()`; pressed it stretches 1.28. A label stands beside the control on the reading-end side (after it as read: right of it in left to right, left of it from the right), 9 points away, 13.5 Body (`TextStyle::Body` size 14 is acceptable: plan's call is the scale's Body), muted when disabled; the whole row is the hit area. AccessKit: Toggle role `Switch` with toggled state, Checkbox `CheckBox` (mixed = `Toggled::Mixed`), Radio `RadioButton` with its checked state.

- [ ] **Step 1: Failing tests:** `a_click_flips_and_space_flips` (Toggle, Checkbox); `radios_choose_one` (three radios on one value); `the_knob_moves_to_the_end_and_from_the_right_to_the_start` (on: knob at the right in ltr, at the left from the right, after it settles); `the_sizes`; `they_say_what_they_are` (roles and toggled states, labels); `a_disabled_one_does_not_change`; snapshot `toggles_{night,day}`.
- [ ] **Step 2–4** as above. **Step 5: Commit** "Toggle, Checkbox, Radio".

### Task 6: Slider

**Files:** Create `widgets/slider.rs`. Test `tests/widgets_slider.rs`.

**Interfaces:**

```rust
pub struct Slider<'a> { /* value: &'a mut f32, range: RangeInclusive<f32>, step: Option<f32>, ticks: usize, vertical: bool, length: Option<f32>, enabled, label (AccessKit) */ }
impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self;
    pub fn step(self, step: f32) -> Self; pub fn ticks(self, n: usize) -> Self;
    pub fn vertical(self) -> Self; pub fn length(self, points: f32) -> Self;
    pub fn label(self, label: &'a str) -> Self; pub fn enabled(self, enabled: bool) -> Self;
}
// Widget + Piece. Drag or click sets the value; arrows step it (Left/Down less, Right/Up more; Left and Right turned over from the right); Home/End to the ends; PageUp/PageDown by a tenth.
```

Look: "Slider: Bar". The value plate shows while held (formatted with as many decimals as the step needs, at most 2). AccessKit role `Slider` with numeric value, min, max, step.

- [ ] **Step 1: Failing tests:** `a_click_sets_the_value_where_it_lands` (ltr and from the right); `the_arrows_step_and_turn_over_from_the_right`; `odd_ranges_and_values` (Review Focus 5: range 5..=5, value NaN, value 99 in 0..=1, step 10 in 0..=1: no panic, value clamped and finite, fill drawn with no NaN); `the_bar_grows_while_held` (28 → 32); `it_says_what_it_is`; snapshot `sliders_{night,day}`.
- [ ] **Step 2–4.** **Step 5: Commit** "Slider".

### Task 7: Segmented control

**Files:** Create `widgets/segmented.rs`. Test `tests/widgets_segmented.rs`.

**Interfaces:**

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SegmentedLook { #[default] Raised, Block }
pub struct Segmented<'a, T: PartialEq + Clone> { /* current: &'a mut T, items: Vec<(T, Segment<'a>)>, look, size (height 40 default; 30 small; 34 compact), width: Option<f32>, enabled */ }
pub struct Segment<'a> { pub label: Option<&'a str>, pub icon: Option<&'a str> }
impl<'a, T: PartialEq + Clone> Segmented<'a, T> {
    pub fn new(current: &'a mut T) -> Self;
    pub fn item(self, value: T, label: &'a str) -> Self;
    pub fn icon_item(self, value: T, icon: &'a str, label: &'a str) -> Self;  // label kept for AccessKit
    pub fn look(self, look: SegmentedLook) -> Self; /* size, width, enabled */
}
// Widget + Piece. Click chooses; with focus, Left/Right move the choice (turned over from the right), Home/End.
```

Look: "Segmented control and tabs". The chosen marker slides between cells with `spring` on `character.travel()`; label colours blend by the marker's nearness. AccessKit: the group `RadioGroup`, each cell a `RadioButton` child with its label and checked state (use `ui.ctx().accesskit_node_builder` or child widgets with their own ids, whichever egui 0.38 offers; record the choice).

- [ ] **Step 1: Failing tests:** `a_click_chooses`; `arrows_move_the_choice_and_turn_over_from_the_right`; `from_the_right_the_first_item_is_at_the_right`; `the_marker_glides` (mid-glide the marker is between the two cells); `each_cell_says_what_it_is`; snapshot `segmented_{night,day}` (Raised and Block, icon and text items, a Hebrew one).
- [ ] **Step 2–4.** **Step 5: Commit** "Segmented control".

### Task 8: Badge, Chip, Divider, Tooltip

**Files:** Create `widgets/badge.rs` (Badge, Chip, Count), `widgets/divider.rs`, `widgets/tooltip.rs`. Test `tests/widgets_small.rs`.

**Interfaces:**

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tone { #[default] Plain, Accent, Good, Care, Bad }
pub struct Badge<'a> { /* text, tone, height (20/22/24/28; default 24), icon */ }      // Widget + Piece; role Label-like (StaticText)
pub struct Chip<'a> { /* text, tone, icon, removable */ }   // a 28-high Solid badge; returns ChipResponse
pub struct ChipResponse { pub response: egui::Response, pub removed: bool }   // the close mark is its own focusable button labelled "Remove <text>"
/// A count drawn on an icon's corner: always solid red. `at` is the icon's centre, `icon` its size.
pub fn count_on(ui: &egui::Ui, at: egui::Pos2, icon: f32, count: u32);
pub struct Divider { /* vertical, inset: Space, strength: f32 (0.7 default) */ }       // Widget + Piece
/// Shows `text` (and a key hint) as an Ink tooltip under `response` while it is hovered or focused long enough.
pub fn tooltip(response: &egui::Response, text: &str, key: Option<&str>);
```

Looks: "Badges and counts: Solid", "Tooltip: Ink", "Divider" and "Chip" in `docs/component-looks.md`. The tooltip uses egui's own delay (`style.interaction.tooltip_delay`) and paints on the tooltip layer (`ui.ctx().layer_painter(LayerId::new(Order::Tooltip, id))`), placed below the anchor and kept inside the screen (above it when there is no room below, its point turned); it adds its text to the anchor's AccessKit description is not available in 0.38 → plan's call: the response's `on_hover_text` is not used; record. Counts above 99 read "99+".

- [ ] **Step 1: Failing tests:** `badge_heights_and_text_size`; `the_text_on_a_badge_reads` (contrast ≥ 4.5 on every tone, night and day, every scheme for Accent); `a_chip_removes_by_click_and_by_key` (the close mark focused + Enter → removed); `counts` (1 → 18 wide, 12 → 24, 120 → "99+" 30); `a_divider_is_a_line_from_the_scale`; `a_tooltip_shows_after_the_delay_and_stays_on_screen` (anchor at the bottom right of a 400×300 screen: the tooltip rect lies inside the screen); snapshot `small_{night,day}`.
- [ ] **Step 2–4.** **Step 5: Commit** "Badge, Chip, Divider, Tooltip".

### Task 9: The gallery's Components page

**Files:** Modify `crates/photophore-gallery/src/lib.rs` (`Page::Components`, built with the layout of 1c), `tests/gallery.rs`, `README.md`.

The page: sections for buttons (roles × sizes, icon buttons), toggles, checkboxes and radios, sliders, segmented (both looks), badges, chips and counts, dividers, a tooltip on a button, and an icon strip (the 256 in a wrapping row, at 20, fine; a switch to solid). Every label in Hebrew from the right, as the Layout page.

- [ ] **Step 1: Tests:** `every_combination_draws` includes `Page::Components`; snapshots `gallery_components_blue_soft_{night,day}_{ltr,rtl}`; a keyboard walk: Tab 30 times from the page's start: focus lands on 30 different widgets, all on this page, none disabled.
- [ ] **Step 2: Run.** FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Write and read the snapshots** (every component in its chosen look; from the right turned over; nothing overlapping or cut).
- [ ] **Step 5: The whole workspace**: tests, clippy `-D warnings`, fmt check.
- [ ] **Step 6: README** (status: phase 1d done, counts; pick up: plan 1e, feedback) **and commit** "The gallery's Components page".
