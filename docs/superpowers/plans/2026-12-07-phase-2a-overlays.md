# Phase 2a: floating layer, menus, select, dialog, and the ten option boards

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The kit gets a layer for things that float over the page (placed, opened, closed, animated, modal when asked), and on it the menus (Wash), the select field and the dialog (Leading); and Sagi gets ten option boards for the pieces of phase 2 that have no look yet.

**Architecture:** A new module `photophore::overlay` places a floating rect beside its anchor (flipping at the screen's edge, starting from the reading side), keeps which overlays are open in egui's data by `Id`, draws them in an egui `Area` (Order::Foreground) with the `arrive` spring, and makes a dialog modal with egui's modal layer and a scrim. `Menu`, `Select` and `Dialog` are built on it and drawn with the numbers read from `../squircle-ui/src/menu_board.rs` and `dialog_board.rs`. The boards are still pictures drawn with the kit's tokens, shapes and pieces, like `options_1e.rs`.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38 (wgpu, snapshot).

**Spec:** `docs/superpowers/specs/2026-12-07-phase-2-app-structure-design.md` (approved 7.12), on top of `2026-12-06-phase-1-foundations-design.md`.

## Global Constraints

- egui 0.38, no fork; only crates.io dependencies; no new dependency in this plan.
- Draw only through egui's painter; no shaders.
- Names, docs, gallery and skill in English; every piece tested in Hebrew (right to left) too.
- Colours from the look's tokens; the fixed colours are red #ee6055 and dark ink #1c1c1e (as in phase 1).
- Spacing in containers from the scale (`Space`); inner measures of a piece may be its own numbers, as read from the board.
- A shortcut reads left to right in any language. In Hebrew a submenu opens to the left, and the dialog's answer that goes on stands at the left.
- With reduced motion: no scale, only fading.
- No piece without Sagi's chosen look: the ten boards are pictures only; nothing of them enters `src/`.
- Commits as `-c user.name="Sagi Stiki" -c user.email="73139895+sagistiki@users.noreply.github.com"`, trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; nothing pushed.

## Review Focus

1. A menu opened near the bottom or the far edge of the window: it opens above or toward the other side and stays wholly on screen (Task 2, `place_flips_and_stays_on_screen`).
2. Opening a second menu while one is open: the first closes; only one menu (and its own submenu) is open at a time (Task 3, `opening_another_menu_closes_the_first`).
3. A menu item with a label longer than the window: the panel is no wider than the window less 16 points and the label is cut, not spilled (Task 3, `a_long_label_is_cut_inside_the_window`).
4. A dialog in a window narrower than the dialog: it takes the window's width less 32 points and its buttons stay inside (Task 5, `a_dialog_fits_a_narrow_window`).
5. A menu whose button stops being drawn (its page changed): the menu closes on that frame and nothing panics (Task 3, `a_menu_whose_anchor_is_gone_closes`).

---

### Task 1: The ten option boards

**Files:**
- Create: `crates/photophore-gallery/tests/options_2.rs`
- Output (committed, as phase 1's boards are): `crates/photophore-gallery/options/{sheet,popover,menubar,combobox,stepper,range,tags,drop,shortcut,frame}_{night,day}.png`

**Interfaces:**
- Consumes: the helpers of `options_1e.rs` (`write`, `words`, `block`, `caption`), copied into this file; the kit's `surface`, `floating`, `hollow`, `Button`, `IconButton`, `Badge`, `Chip`, `Icon`, `TextField`, `Slider`, `Segmented`.
- Produces: pictures only.

Every board: a column per option with its number and name (16 Strong), one line of what it is (caption, muted), then the piece as it would be used, one example in Hebrew on the board, night and day. Where it moves, three moments side by side (before, as it happens, after). The options:

| Board | Options |
|---|---|
| sheet | 1 Side: from the reading end, full height, the page dimmed · 2 Bottom: from the bottom with a grabber · 3 Inset: a floating card from the side, 12 points off the edges |
| popover | 1 Card with a point toward its anchor · 2 Card without a point (as a menu) · 3 Ink (the tooltip's colours, for a few words and a link) |
| menubar | 1 Plain: words on the page, the open one washed · 2 Floating: a raised strip, as the toolbar · 3 Hollow: a well track, the open one a raised piece, as Segmented |
| combobox | 1 Field: typed inside the Well, the list below filtered · 2 Search in list: the closed field as Select, the open list with a search field at its top · 3 Bare: typed large on the panel, as the command palette |
| stepper | 1 Ends: − and + inside the Well at both ends · 2 Stack: small up and down chevrons at the far end of the Well · 3 Beside: two Secondary icon buttons next to the field |
| range | 1 Bar, two knobs, the fill between them · 2 Bar, two knobs, each value in an Ink bubble above while dragged · 3 Thin track with two raised round knobs |
| tags | 1 Solid chips inside the Well · 2 Plain (soft) chips inside the Well · 3 The field alone, the chips in a row under it |
| drop | 1 A dashed hollow with an icon and a line · 2 A Well with an icon tile, lit with the accent edge while a file is over it · 3 The whole page dims and a big card says "Drop to add" |
| shortcut | 1 Keys as chips in a Well · 2 Keys as raised keycaps · 3 Plain text in a Well, a pulsing dot while recording |
| frame | 1 Plain: a title strip that is part of the page · 2 Unified: no strip; the page's toolbar is the title bar · 3 Floating: the window's own corner and shadow, the sidebar inset. Each shown with the Mac buttons (left, also in Hebrew) and the Windows buttons (right) |

- [ ] **Step 1:** Write `options_2.rs` with one `#[test] #[ignore = "writes option boards for Sagi"]` per board, named `<board>_options`, sizes 1000–1240 × 520–700 as the content needs.
- [ ] **Step 2:** Run `cargo test -p photophore-gallery --test options_2 -- --ignored`. Expected: 10 passed, 20 pictures written.
- [ ] **Step 3:** Look at every picture (both modes). Nothing overlaps, every word reads, the Hebrew example runs from the right. Redraw what fails.
- [ ] **Step 4:** Commit the test and the pictures: "Phase 2 option boards".

### Task 2: The floating layer

**Files:**
- Create: `crates/photophore/src/overlay/mod.rs`, `crates/photophore/src/overlay/place.rs`
- Modify: `crates/photophore/src/lib.rs` (add `pub mod overlay;`)
- Test: `crates/photophore/tests/overlay.rs`

**Interfaces:**
- Produces:
  - `pub enum Side { Below, End }` (End: beside the anchor at the reading end, for submenus).
  - `pub fn place(anchor: Rect, size: Vec2, screen: Rect, side: Side, rtl: bool, gap: f32) -> Rect`: Below puts the rect `gap` under the anchor, its start edge on the anchor's start edge (left in LTR, right in RTL); without room below and with more room above, above. End puts it beside the anchor toward the reading end (right in LTR, left in RTL), its top on the anchor's top; without room, on the other side. Then it is moved (not shrunk) to lie 8 points inside `screen`, and shrunk only if larger than `screen` less 16.
  - `pub fn open(ctx: &Context, id: Id)`, `pub fn close(ctx: &Context, id: Id)`, `pub fn is_open(ctx: &Context, id: Id) -> bool`, `pub fn toggle(ctx: &Context, id: Id)`.
  - `pub(crate) fn show_floating(ctx: &Context, id: Id, rect: Rect, modal: bool, add: impl FnOnce(&mut Ui)) -> Response`: an `Area` at `Order::Foreground` fixed at `rect.min`, constrained to the screen; fades in with `look.character.arrive()` and scales from 0.96 about the rect's top centre (`ctx.set_transform_layer`), fading only with reduced motion. With `modal`, a scrim (black α150 by night, α96 by day, blended by `look.night`) over the whole screen in a layer under it, and `ctx.memory_mut(|m| m.set_modal_layer(layer))`.
  - `pub(crate) fn clicked_outside(ctx: &Context, rect: Rect, anchor: Rect) -> bool`: a primary press this frame that is neither in `rect` nor in `anchor`.
  - The record of what opened an overlay: `open_from(ctx, id, opener: Id)`; on `close`, focus returns to the opener (`ctx.memory_mut(|m| m.request_focus(opener))`).

- [ ] **Step 1: Failing tests** in `tests/overlay.rs`:
  - `place_below_from_the_reading_side`: anchor (100,100)-(200,140), size (160,120), screen 800×600, gap 8 → LTR `min == (100,148)`; RTL `max.x == 200`, `min.y == 148`.
  - `place_flips_and_stays_on_screen`: anchor at the bottom (100,560)-(200,590), size (160,120) → `max.y <= 592` and `min.y < 560` (above); anchor at the right edge (760,100)-(800,140) LTR → `max.x <= 792`.
  - `place_end_opens_toward_reading_end_and_flips`: Side::End, anchor (300,100)-(480,134): LTR `min.x >= 480`; RTL `max.x <= 300`; an anchor at the right edge (620,100)-(780,134) in LTR → it goes left: `max.x <= 620`.
  - `open_close_toggle`: is_open false → open → true → toggle → false.
  - `close_returns_focus_to_the_opener`: a page with a button whose id is the opener; `open_from(ctx, id, button_id)`, then `close` → next frame `ctx.memory(|m| m.focused()) == Some(button_id)`.
  - `a_floating_rect_fades_in_and_still_without_motion`: two frames after opening, the layer's opacity is between 0 and 1 (read through a shape's colour alpha); with `reduced_motion(true)` the transform layer is the identity on every frame.
- [ ] **Step 2:** Run `cargo test -p photophore --test overlay`. Expected: fails to compile (no `overlay`).
- [ ] **Step 3:** Implement `place.rs` and `mod.rs` as in Interfaces.
- [ ] **Step 4:** Run the test. Expected: 6 passed.
- [ ] **Step 5:** Commit "Overlay: place, open and close, the floating layer".

### Task 3: Menu (Wash)

**Files:**
- Create: `crates/photophore/src/overlay/menu.rs`
- Modify: `crates/photophore/src/overlay/mod.rs` (re-export), `docs/component-looks.md` (a "Menus: Wash (row 28)" section with the numbers below)
- Test: `crates/photophore/tests/overlay_menu.rs`, snapshots `menus_night.png`, `menus_day.png`, `menus_day_rtl.png`

**Interfaces:**
- Consumes: Task 2's `place`, `show_floating`, `open_from`, `close`, `is_open`, `clicked_outside`.
- Produces:
  - `pub struct MenuItem` with `MenuItem::new(label: impl Into<String>)`, `.id(impl Into<String>)` (defaults to the label), `.icon(&'static str)`, `.shortcut(impl Into<String>)` (the letter; drawn after the command icon), `.checked(bool)`, `.danger(bool)`, `.enabled(bool)`, `.submenu(Menu)`.
  - `pub struct Menu` with `Menu::new()`, `.item(MenuItem)`, `.separator()` (a line before the next item).
  - `pub fn dropdown(response: &Response, menu: Menu) -> Option<String>`: opens under `response` on its click (or Enter, Space, Down while focused) and returns the picked item's id on the frame it is picked.
  - `pub fn context_menu(response: &Response, menu: Menu) -> Option<String>`: opens at the pointer on a secondary click on `response`.
  - `pub(crate) fn show_menu(ctx: &Context, id: Id, anchor: Rect, side: Side, menu: &Menu, chosen_mark: bool) -> Option<String>` used by `Select` too.

The look, from `menu_board.rs`:
- Panel: padding 5, radius 14, fill `mix(surface, raised, 0.5)` by night and `surface` by day (blended by `look.night`); `floating(..)` with lift 0.9; hairline white α34 → α8 by night, black α10 → α26 by day. Width: the widest row's content + 20 + (26 with an icon) + (40 for a trail), at least 180, at most screen − 16.
- Rows 34 high, radius 9.5. A separator adds 9: a 1-point line in `line` at 80 %, inset 12, at its middle.
- The row under the pointer or the keyboard: `mix(fill, text, 0.08)`.
- From the start side, 10 in: an icon 17 (centre at 8.5), the label 26 after it (13.5 Body, `text`). Icon colour `muted`, or the row's ink when the row is danger or active.
- At the end, 10 in: a shortcut as the command icon 12.5 and the letter 12 Body in `muted`, always left to right; a check 16 in the accent's text colour (night `mix(accent, white, 0.48)`, day `mix(accent, black, 0.25)`); a submenu chevron 14 in `muted`, `chevron-right` in LTR, `chevron-left` in RTL.
- Disabled: ink `mix(muted, fill, 0.5)`, not pickable, skipped by the keyboard. Danger: red text, night `mix(red, white, 0.18)`, day `mix(red, black, 0.25)`; under the pointer it keeps the wash.
- A submenu opens with `Side::End`, its top on its row's top, gap 4.

The behaviour: Up and Down move through pickable rows and wrap; Home and End; Enter or Space pick; Escape closes the deepest open menu; the reading-end arrow (Right in LTR, Left in RTL) opens a submenu and the other closes it; a letter moves to the next row that starts with it (case ignored). The pointer over a row makes it active and, over a submenu row, opens its submenu. A pick closes every level and returns the id. One menu open at a time: opening one closes any other. A click outside closes it. AccessKit: the panel `Role::Menu`, rows `Role::MenuItem` (`Role::MenuItemCheckBox` when `checked`), named by their label, disabled rows disabled.

- [ ] **Step 1: Failing tests** in `tests/overlay_menu.rs` (a `Page` like `feedback_marks.rs`, with key and pointer events):
  - `a_click_opens_and_a_pick_returns_its_id`: click the button → next frame a `Role::Menu` node exists; click the "Duplicate" row → `dropdown` returns `Some("duplicate")` (id set), and the menu is gone the frame after.
  - `the_keyboard_walks_skips_and_wraps`: items Rename, Lock (disabled), Delete; open with Enter on the focused button; Down, Down → active is Delete; Down → Rename (wraps); Enter → `Some("Rename")`.
  - `a_letter_jumps_to_its_row`: items Rename, Share, Delete; open; press `D` → Enter → `Some("Delete")`.
  - `escape_closes_and_focus_returns`: open, Escape → closed; the button has focus.
  - `submenus_open_toward_the_reading_end`: an item "Share" with a submenu; LTR: Right opens it, its panel's `min.x >=` the menu's `max.x` − 1; RTL: Left opens it, its `max.x <=` the menu's `min.x` + 1; the other arrow closes it.
  - `opening_another_menu_closes_the_first` (Review Focus 2).
  - `a_long_label_is_cut_inside_the_window` (Review Focus 3): a 600-character label in a 400-wide window → panel width ≤ 384; the label's record has `cut > 0`.
  - `a_menu_whose_anchor_is_gone_closes` (Review Focus 5): open, then a frame where `dropdown` is not called → the frame after that, no menu is drawn and `is_open` is false.
  - `a_right_click_opens_at_the_pointer`: secondary click at (150, 90) on a big Text area → the panel's `min` is within 2 points of (150, 90) (LTR).
  - `menus_look_like_this`: snapshots of the board's two menus (the select's list with a check, the actions with shortcuts, a separator, a disabled and a danger row, one row active) by night, by day, and in Hebrew by day.
- [ ] **Step 2:** Run `cargo test -p photophore --test overlay_menu`. Expected: fails to compile.
- [ ] **Step 3:** Implement `menu.rs`; write the numbers into `docs/component-looks.md`.
- [ ] **Step 4:** Run with `UPDATE_SNAPSHOTS=1` once for the pictures, look at them against `../squircle-ui/renders/menus/1_night.png` and `1_day.png`, fix what differs, then run without. Expected: all pass.
- [ ] **Step 5:** Commit "Menu: Wash".

### Task 4: Select

**Files:**
- Create: `crates/photophore/src/overlay/select.rs`
- Test: `crates/photophore/tests/overlay_select.rs`, snapshots `select_night.png`, `select_day_rtl.png`

**Interfaces:**
- Consumes: Task 3's `show_menu`, `Menu`, `MenuItem`.
- Produces: `pub struct Select<'a, T: PartialEq + Clone>` with `Select::new(selected: &'a mut T)`, `.option(value: T, label: impl Into<String>)`, `.label(impl Into<String>)` (its name for screen readers), `.width(f32)`; `impl Widget` and `impl Piece`; the response is `changed()` on the frame a new value is picked.

The look: the field is the Well of `TextField` (44 high, radius 13.2, the same rest edge; while open, the 1.5-point accent edge of focus), the chosen label 14.5 Body from the start side 14 in, `chevrons-vertical` 18 in `muted` centred 23 in from the end. The list opens below with gap 8, as wide as the field, a check on the chosen row. Default width 240. AccessKit: `Role::ComboBox`, named by `.label`, its value the chosen label.

- [ ] **Step 1: Failing tests**: `picking_changes_the_value` (click the field, click "Aurora" → value changes, `changed()`); `the_keyboard_opens_it` (focus, Down → open with the chosen row active; Down, Enter → the next value); `the_list_is_as_wide_as_the_field`; `it_reads_from_the_right` (RTL: the chevrons' centre is 23 from the field's left); `select_looks_like_this` (snapshots).
- [ ] **Step 2:** Run; expected compile failure.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run; all pass; look at the pictures against `menus/1_*.png`'s select.
- [ ] **Step 5:** Commit "Select".

### Task 5: Dialog (Leading)

**Files:**
- Create: `crates/photophore/src/overlay/dialog.rs`
- Modify: `docs/component-looks.md` (a "Dialogs: Leading (row 29)" section)
- Test: `crates/photophore/tests/overlay_dialog.rs`, snapshots `dialog_night.png`, `dialog_day.png`, `dialog_day_rtl.png`

**Interfaces:**
- Consumes: Task 2's `show_floating(.., modal: true, ..)`, `open_from`, `close`; `Button`, `ControlSize::Medium`.
- Produces:
  - `pub enum Answer { Confirm, Cancel }`
  - `pub struct Dialog<'a>` with `Dialog::new(id: Id)`, `.icon(&'static str)`, `.title(&'a str)`, `.text(&'a str)` (may be called more than once: one paragraph each), `.danger(bool)`, `.confirm(&'a str)`, `.cancel(&'a str)`, `.width(f32)` (default 420), `.content(impl Piece + 'a)` (e.g. a TextField under the words), and `.show(self, ctx: &Context) -> Option<Answer>` that draws it while `overlay::is_open(ctx, id)` and closes it on an answer.

The look, from `dialog_board.rs`: panel fill `surface`, radius 22, padding 20, `floating(..)` with lift 1.4 (shadow strength 1 by night, 0.6 by day), hairline white α36 → α8 by night, black α8 → α24 by day, over the scrim of Task 2. Head 26 high: the icon 20, centred 10 in from the start side and 11 down, in the hue's text colour (danger: night `mix(red, white, 0.18)`, day `mix(red, black, 0.22)`; otherwise night `mix(accent, white, 0.48)`, day `mix(accent, black, 0.22)`); the title 17 Strong 28 in from the start side. Then 8, the text 13.5 Body `muted`, 19 a line, wrapped to the panel. The content, if any, 14 under it. Then 20, the buttons, Medium (38), at least 86 wide, 10 apart, at the far end: from the end, the confirm (Primary, or Danger when `danger`), then the cancel (Secondary). Centred on the screen; width `min(width, screen − 32)`.

The behaviour: opens with focus on the cancel button; Tab and Shift+Tab stay inside it; Escape and a click on the scrim answer Cancel; the buttons answer; focus returns to what opened it. AccessKit: `Role::Dialog` named by the title.

- [ ] **Step 1: Failing tests**:
  - `the_answers`: Confirm by clicking the confirm button; Cancel by Escape; Cancel by a click on the scrim.
  - `focus_starts_on_the_safe_answer_and_stays_inside`: after opening, the focused widget is the cancel button; Tab moves to confirm; Tab again does not reach a button of the page under it (a page button exists).
  - `the_page_under_it_does_not_take_clicks`: a click where a page button is (under the scrim) does not make that button `clicked()`.
  - `the_answer_that_goes_on_stands_at_the_far_end`: LTR confirm's `max.x` = panel's `max.x` − 20; RTL confirm's `min.x` = panel's `min.x` + 20; cancel beside it 10 away.
  - `a_dialog_fits_a_narrow_window` (Review Focus 4): window 300 wide → panel width 268, both buttons inside it.
  - `dialog_looks_like_this`: the board's "Delete this show?" (danger) and "Rename show" (with a TextField content), night and day, and "למחוק את המופע?" in Hebrew by day.
- [ ] **Step 2:** Run; expected compile failure.
- [ ] **Step 3:** Implement; numbers into `component-looks.md`.
- [ ] **Step 4:** Run with `UPDATE_SNAPSHOTS=1`, compare with `../squircle-ui/renders/dialogs/2_*.png`, fix, run again. All pass.
- [ ] **Step 5:** Commit "Dialog: Leading".

### Task 6: Into the gallery, the catalogue and the skill

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (a page "Overlays": a dropdown button, a field with a right-click menu, a Select, and buttons that open the two dialogs, in both directions), `crates/photophore/src/catalogue.rs`, `crates/photophore/tests/catalogue.rs` (examples and `NOT_PIECES`: `Side`, `place`, `open`, `close`, `is_open`, `toggle`, `open_from`, `Answer`, `MenuItem`), `skills/photophore/SKILL.md` (one rule: a menu for actions, `Select` for one value of a few, a dialog only for a question that must be answered), regenerate `skills/photophore/reference/components.md`.
- Test: the gallery's own snapshot and check tests; `crates/photophore-check/tests/check.rs` gains `an_open_menu_and_dialog_pass` (a screen that opens a menu and, in another run, a dialog; both clean by night and by day).

**Interfaces:**
- Consumes: `dropdown`, `context_menu`, `Menu`, `MenuItem`, `Select`, `Dialog`, `Answer`.
- Produces: catalogue entries `Menu` (module `overlay`, example `dropdown(&response, Menu::new().item(MenuItem::new("Rename").icon("edit").shortcut("R")))`), `Select` (`Select::new(&mut gradient).option(Gradient::Mesh, "Mesh").option(Gradient::Linear, "Linear")`), `Dialog` (`Dialog::new(id).icon("trash").title("Delete this show?").danger(true).confirm("Delete").cancel("Cancel").show(ctx)`).

- [ ] **Step 1:** Write `an_open_menu_and_dialog_pass`; run; expected fail (until the pieces read clean) or compile failure.
- [ ] **Step 2:** Gallery page, catalogue, skill; regenerate the list (`cargo test -p photophore --test catalogue -- --ignored write_the_list`).
- [ ] **Step 3:** Run the whole suite: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`. Expected: all pass; refresh only the gallery snapshots that changed for the new page, after looking at them.
- [ ] **Step 4:** Commit "Overlays in the gallery, catalogue and skill"; README status line for 2a.
