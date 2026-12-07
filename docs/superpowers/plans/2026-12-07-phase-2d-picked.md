# Phase 2d: the pieces picked from the boards

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The eight pieces whose looks Sagi picked from the phase 2 boards: popover (Card with a point, row 48), sheet (Inset, row 47), menu bar (Plain, row 49), combobox (Search in the list, row 50), range slider (Bar with values, row 52), tag field (Solid, row 53), file drop (Dashed, row 54), shortcut recorder (Keycaps, row 55). The stepper (rows 51 and 58) was built in 2c.

**Architecture:** The floating ones (popover, sheet, the combobox's list, the menu bar's menus) sit on 2a's overlay layer (`show_floating`, `open`/`close`, the modal scrim, the focus lock); the menu bar reuses `Menu` and `show_menu`; the combobox reuses the Select's field and the menu's rows. The range slider is drawn like the phase 1 Slider's Bar. The tag field and the shortcut recorder keep their own small buffers, as the NumberField does. The file drop reads egui's `hovered_files` and `dropped_files`.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38. Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-2-app-structure-design.md` (approved 7.12): "the ten pieces from the boards" and their behaviour; the picks in `docs/design-decisions.md` rows 47–55; the numbers in `crates/photophore-gallery/tests/options_2.rs` (the picked option of each board).

## Global Constraints

- egui 0.38, no fork; no new dependency.
- Draw only through egui's painter; colours from the tokens; numbers from the picked option of each board (`options_2.rs`); compare on screen with `crates/photophore-gallery/options/<board>_*.png`.
- Everything from the reading side; numbers and shortcuts read left to right in any language.
- The kit has no words of its own: every visible word comes from the app; screen-reader names that the app may not give default to plain English (as "Less"/"More", "Clear").
- Gaps between controls on the scale (0/4/8/12/16/24/32); hit areas at least 24 × 24; every control named; contrast 4.5:1 for text by night and by day.
- Each piece: both directions, night and day, snapshot pictures; keyboard as a path (open, move, choose, close, focus returns).
- Commits as before (`-c user.name="Sagi Stiki" -c user.email="73139895+sagistiki@users.noreply.github.com"`, Co-Authored-By trailer); nothing pushed.

## Review Focus

1. Hebrew: the popover's card and point, the sheet (from the left), the menu bar (Left/Right reversed), the tag chips and the range's fill all run from the right (Task 1 `a_hebrew_popover_hangs_from_the_right`, Task 2 `in_hebrew_the_sheet_comes_from_the_left`, Task 3 `arrows_cross_the_bar_the_other_way_in_hebrew`, Task 6 `hebrew_chips_run_from_the_right`, Task 5 `a_hebrew_range_fills_from_the_right`).
2. A popover opened near the bottom or the end of the window flips above and stays inside, its point still on the opener (Task 1 `near_the_edge_it_flips_and_stays_inside`).
3. The range's handles never cross: dragging or stepping the low one past the high one stops at it (Task 5 `the_handles_do_not_cross`).
4. The tag field adds nothing for an empty, blank or repeated tag; Backspace in an empty typing place takes the last chip (Task 6 `blank_and_repeated_add_nothing`).
5. The shortcut recorder ignores a bare letter (keeps listening) and Escape stops listening and keeps the old shortcut (Task 8 `a_bare_letter_is_not_a_shortcut`).

---

### Task 1: Popover (Card with a point)

**Files:**
- Create: `crates/photophore/src/overlay/popover.rs` (`Popover`), re-exported from `overlay`
- Test: `crates/photophore/tests/overlay_popover.rs`, snapshots `popover_night.png`, `popover_day_rtl.png`

**Interfaces:**
- Consumes: `overlay::{show_floating, open_from, close, is_open, clicked_outside, place, Side}`.
- Produces: `pub struct Popover` with `Popover::new()`, `.width(f32)` (default 290), `.show(self, opener: &Response, add: impl FnOnce(&mut Ui)) -> bool` (true while open). A click on the opener toggles it; Escape or a press outside closes it and the focus returns to the opener. Its id is `opener.id.with("photophore-popover")`; `popover_id(&Response) -> Id` is public so an app can open or close it.

The look (popover board, option 1): a card of `Role::Surface`, radius 18, elevation 0.9, 12 under the opener, its start edge on the opener's start edge; inside, 16 from the sides and 14 from top and bottom, where `add` draws. The point: a triangle 14 wide and 7 high in the card's fill, its tip 6.5 above the card, centred on the opener's middle (held at least 18 from the card's corners). No room under: it opens 12 above, the point under it turned down; no room at the end: it slides in to 8 from the window's edge. Not modal. Role `Dialog`-less group named by the opener.

- [ ] **Step 1: Failing tests**: `a_click_opens_and_escape_closes` (focus back on the opener); `a_press_outside_closes`; `it_hangs_12_under_from_the_start`; `a_hebrew_popover_hangs_from_the_right` (RF 1); `near_the_edge_it_flips_and_stays_inside` (RF 2: opener at the window's bottom-right → card above, inside, point under the opener's middle); `popover_looks_like_this`.
- [ ] **Step 2:** Run; expect compile failure. **Step 3:** Implement. **Step 4:** Run; pictures once with `UPDATE_SNAPSHOTS=1`, look, compare with `options/popover_*.png` option 1, run again. **Step 5:** Commit "Popover".

### Task 2: Sheet (Inset)

**Files:**
- Create: `crates/photophore/src/overlay/sheet.rs` (`Sheet`), re-exported from `overlay`
- Test: `crates/photophore/tests/overlay_sheet.rs`, snapshots `sheet_night.png`, `sheet_day_rtl.png`

**Interfaces:**
- Consumes: `overlay::{show_floating (modal), open, close, is_open, Answer}`; the Dialog's focus trap and Tab cycle (2a).
- Produces: `pub struct Sheet<'a>` with `Sheet::new(id: Id)`, `.title(&'a str)`, `.close_label(&'a str)` (the close button's name; default "Close"), `.width(f32)` (default 400, held to the window's width − 24), `.show(self, ctx: &Context, add: impl FnOnce(&mut Ui)) -> Option<Answer>` (`Some(Answer::Cancel)` on the frame it is closed by Escape, the scrim or its close button; nothing while open or shut). The app opens it with `overlay::open(ctx, id)`.

The look (sheet board, option 3): a card of `Role::Surface`, radius 22, elevation 1.2, 12 off the top, the bottom and the reading end of the window, over the dimmed page; inside 18 from the sides, 16 from the top, 14 from the bottom. The title in Heading, its middle 10 below the inner top, from the start; the `close` icon 18 `muted` centred 9 in from the inner end, a 30 × 30 button. `add` draws from 38 under the inner top; it scrolls when longer than the sheet. Motion: it slides in from the reading end with the theme's `arrive` spring (from its width + 12 outside to its place); with reduced motion it only fades. Modal: the focus is held inside, Tab cycles, the first focus goes to the first control in it.

- [ ] **Step 1: Failing tests**: `it_sits_12_off_three_edges`; `in_hebrew_the_sheet_comes_from_the_left` (RF 1); `escape_and_the_scrim_and_close_cancel` (each returns `Some(Answer::Cancel)` once and closes); `tab_stays_inside`; `sheet_looks_like_this` (a sheet with two Toggles and an Apply button, as the board).
- [ ] **Step 2–5:** As Task 1; commit "Sheet".

### Task 3: Menu bar (Plain)

**Files:**
- Create: `crates/photophore/src/navigation/menubar.rs` (`MenuBar`), re-exported from `navigation`
- Test: `crates/photophore/tests/navigation_menubar.rs`, snapshots `menubar_night.png`, `menubar_day_rtl.png`

**Interfaces:**
- Consumes: `overlay::{Menu, show_menu (pub(crate)), open_menu (pub(crate)), menu_id}`.
- Produces: `pub struct MenuBar<'a>` with `MenuBar::new()`, `.menu(title: &'a str, menu: Menu)`, `.show(self, ui) -> Option<String>` (the id of the item chosen this frame, as `dropdown`); `impl Piece` (takes the width it is given, 36 high).

The look (menubar board, option 1): a strip 36 high with a 1-point `line` under it across its width; the titles in Label `text`, each `text width + 22` wide and 26 high (5 in from top and bottom), 4 apart, the first 8 in from the start; the open one washed (`wash(bg)`, radius 8), the hovered one too. Its menu opens 6 under the strip, its start edge on the title's start edge, at least 210 wide. Keyboard: a title is a button (role `MenuItem`, expanded when open); Enter, Space or Down opens its menu with the first row active; while a menu is open Left and Right move to the next title's menu (reversed in Hebrew, and they wrap), and the pointer passing over another title moves the open menu there; Escape closes and the focus returns to the title.

- [ ] **Step 1: Failing tests**: `a_click_opens_and_a_row_is_chosen` (returns the item's id); `titles_stand_4_apart_from_the_start`; `arrows_cross_the_bar` and `arrows_cross_the_bar_the_other_way_in_hebrew` (RF 1); `hovering_another_title_moves_the_menu`; `escape_returns_the_focus`; `menubar_looks_like_this` (Edit open, as the board).
- [ ] **Step 2–5:** As Task 1; commit "Menu bar".

### Task 4: Combobox (Search in the list)

**Files:**
- Create: `crates/photophore/src/overlay/combobox.rs` (`Combobox`), re-exported from `overlay`
- Modify: `crates/photophore/src/overlay/select.rs` only to share its closed field (drawing and opening) if that is the smaller change
- Test: `crates/photophore/tests/overlay_combobox.rs`, snapshots `combobox_night.png`, `combobox_day_rtl.png`

**Interfaces:**
- Consumes: the Select's field; the menu's row drawing (Wash rows, check mark by the chosen); the palette's matcher (letters in order, case folded; Hebrew too) if it is public within the crate, otherwise the same rule.
- Produces: `pub struct Combobox<'a, T: PartialEq + Clone>` with `Combobox::new(selected: &'a mut T)`, `.option(value: T, label: impl Into<String>)`, `.label(impl Into<String>)`, `.width(f32)` (default 300), `.hint(&'a str)` (the search's hint; default none), `.empty(&'a str)` (the line when nothing matches; default "Nothing found"); `impl Widget + Piece`; `changed()` when the choice changes.

The look (combobox board, option 2): closed it is the Select (a Well 44 high with `chevrons-vertical` 18 `muted` 23 in from the end). Open: the Wash list panel 8 under the field, as wide as it; at its top a search Well 32 high, 7 in from the panel's sides and 6 from its top, radius 10; the `search` icon 15 `muted` centred 18 in from its start; the typing in Label `text` 32 in from its start. Under it the matching rows, the chosen one with the check mark; with none, one quiet line (`muted`, Label). Keyboard: opening puts the focus in the search; typing filters; Up/Down move the active row; Enter chooses it and closes; Escape clears the search, a second Escape closes; the focus returns to the field.

- [ ] **Step 1: Failing tests**: `typing_filters_and_enter_chooses`; `hebrew_filters_hebrew` (typing "א" keeps the rows that start or hold it); `nothing_found_shows_one_line_and_enter_picks_nothing`; `escape_clears_then_closes`; `combobox_looks_like_this` (open, "Man" typed, as the board).
- [ ] **Step 2–5:** As Task 1; commit "Combobox".

### Task 5: Range slider (Bar with values)

**Files:**
- Create: `crates/photophore/src/widgets/range.rs` (`RangeSlider`), re-exported from `widgets`
- Test: `crates/photophore/tests/widgets_range.rs`, snapshots `range_night.png`, `range_day_rtl.png`

**Interfaces:**
- Produces: `pub struct RangeSlider<'a>` with `RangeSlider::new(low: &'a mut f32, high: &'a mut f32, range: RangeInclusive<f32>)`, `.step(f32)`, `.length(f32)` (default 280), `.label(&'a str)`, `.names(low: &'a str, high: &'a str)` (the handles' names; default "Minimum", "Maximum"), `.value_text(impl Fn(f32) -> String + 'a)` (what the bubble says; default the number with no decimals); `impl Widget + Piece`; `changed()` when either value changes.

The look (range board, option 2): the Bar track 32 high, radius 10, a `well` hollow; the fill between the two values 4 in from the track's top and bottom, radius 7, `accent`; each handle a 3 × 14 bar, radius 1.5, `on_accent`, 7 in from its end of the fill. While a handle is dragged (or held by the keyboard), its value stands over it: a bubble in Ink (`text` fill, `bg` words, Label), 26 high, at least 52 wide, radius 8, its middle 22 above the track's top. Hit areas: each handle 24 wide and the track's height, the nearer handle taking a press on the track. Keyboard: each handle is a Slider (focusable, its own name and value); Left/Right (reversed in Hebrew) and Up/Down step; Home/End go to the range's ends; the low handle stops at the high one and the high at the low.

- [ ] **Step 1: Failing tests**: `dragging_moves_the_nearer_handle`; `the_handles_do_not_cross` (RF 3: by drag and by keys); `a_hebrew_range_fills_from_the_right` (RF 1); `the_bubble_shows_while_dragged`; `range_looks_like_this` (one picture at rest, one with the high handle held, as the board).
- [ ] **Step 2–5:** As Task 1; commit "Range slider".

### Task 6: Tag field (Solid)

**Files:**
- Create: `crates/photophore/src/text/tags.rs` (`TagField`), re-exported from `text`
- Test: `crates/photophore/tests/text_tags.rs`, snapshots `tags_night.png`, `tags_day_rtl.png`

**Interfaces:**
- Consumes: `widgets::badge::{tone_colours, Tone::Accent}`.
- Produces: `pub struct TagField<'a>` with `TagField::new(tags: &'a mut Vec<String>)`, `.label(&'a str)`, `.hint(&'a str)`, `.width(f32)` (default 320), `.remove_name(impl Fn(&str) -> String + 'a)` (each chip's remove button's name; default `"Remove {tag}"`); `impl Widget + Piece`; `changed()` when the tags change.

The look (tags board, option 1): a Well, radius as the TextField's (`height × 0.30` for one line, 13.2 above), 8 inside on every side, growing by a line as the chips wrap; chips 28 high, radius 14, Solid (`tone_colours(Accent)`), the tag in Label 12 in from the chip's start, the `close` icon 12 in the chip's ink at 75% centred 15 in from its end (a 24 × 24 button); chips 8 apart in a line and lines 8 apart; the typing (Body) 4 after the last chip, wrapping to a new line when less than 80 is left. Keyboard: typing goes in; Enter or a comma adds the trimmed text unless it is blank or already there; Backspace in an empty typing place takes the last chip; the remove buttons are in the Tab order.

- [ ] **Step 1: Failing tests**: `enter_and_comma_add`; `blank_and_repeated_add_nothing` and `backspace_takes_the_last` (RF 4); `a_chip_is_removed_by_its_button`; `hebrew_chips_run_from_the_right` (RF 1); `chips_wrap_and_the_well_grows`; `tags_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Tag field".

### Task 7: File drop (Dashed)

**Files:**
- Create: `crates/photophore/src/widgets/drop.rs` (`FileDrop`, `Dropped`), re-exported from `widgets`
- Test: `crates/photophore/tests/widgets_drop.rs`, snapshots `drop_night.png`, `drop_day_rtl.png` (at rest and with a file over it)

**Interfaces:**
- Produces: `pub struct FileDrop<'a>` with `FileDrop::new(prompt: &'a str, over: &'a str)` (the words at rest and with a file over it), `.choose(&'a str)` (the accent words under the prompt that open a file chooser; the app does the choosing), `.height(f32)` (default 190); `.show(self, ui) -> Dropped` where `pub struct Dropped { pub files: Vec<egui::DroppedFile>, pub choose: bool, pub response: Response }`; `impl Piece` (its `show` keeps the drop in egui temp data under its id, read by `FileDrop::take(ctx, id) -> Vec<DroppedFile>`).

The look (drop board, option 1): a hollow `well`, radius 18, as wide as it is given and `height` high; a dashed line 1.5 wide along its outline shrunk by 3 (radius 15), dashes 7 with gaps 5, `muted`; the `upload` icon 28 centred 26 above the middle; the prompt in Body `text` 12 under the middle; the choose words in Label, accent ink (as the board's `accent_text`), 36 under the middle, a button. With a file over the window: the dashes and the icon turn to the accent ink, the well to `mix(well, accent, 0.08)`, the prompt becomes `over`, the choose words hide. Dropped files are taken by the zone under the pointer, or by the only zone on the page when the pointer is not known.

- [ ] **Step 1: Failing tests**: `a_file_over_the_window_lights_it` (raw `hovered_files`); `a_dropped_file_is_returned_once`; `choose_is_a_button`; `drop_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "File drop".

### Task 8: Shortcut recorder (Keycaps)

**Files:**
- Create: `crates/photophore/src/text/shortcut.rs` (`ShortcutField`), re-exported from `text`
- Test: `crates/photophore/tests/text_shortcut.rs`, snapshots `shortcut_night.png`, `shortcut_day_rtl.png` (recorded, and listening)

**Interfaces:**
- Produces: `pub struct ShortcutField<'a>` with `ShortcutField::new(shortcut: &'a mut Option<egui::KeyboardShortcut>)`, `.label(&'a str)`, `.listening(&'a str)` (the words while it listens; required for them to show), `.width(f32)` (default 280); `impl Widget + Piece`; `changed()` when the shortcut changes.

The look (shortcut board, option 2): a Well 44 high; recorded, the keys as keycaps 26 high, radius 7, `Role::Raised` elevation 0.15, 6 apart, from 12 in at the reading start, read left to right in any language: the Mac's command as the `command` icon 13 in a 26-wide cap, the other modifiers and the key as words in Label (caps `text width + 14`, at least 26); a `close` icon 14 `muted` centred 20 in from the end, a 24 × 24 button named "Clear". Listening (after a click or Enter): the focus edge, the listening words in Body `muted` 14 in from the start. Keyboard: while listening the next key with at least one modifier, or a function key alone, is recorded and listening stops; a bare letter, digit or arrow is ignored; Escape stops listening and keeps the old one; the field holds all keys while listening (focus lock), so nothing else answers them.

- [ ] **Step 1: Failing tests**: `it_records_the_next_combination`; `a_bare_letter_is_not_a_shortcut` (RF 5) and `escape_keeps_the_old`; `the_clear_mark_clears`; `keys_read_left_to_right_in_hebrew`; `shortcut_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Shortcut recorder".

### Task 9: Gallery, check, catalogue, skill, looks

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (Overlays page: a popover from a Share button, a sheet from a Filters button, a menu bar at the top; Input page: combobox, range slider, tag field, shortcut recorder, file drop), `crates/photophore-check/tests/check.rs` (`picked_pieces_pass`: each piece, closed and open, both modes), `crates/photophore/src/catalogue.rs` and its test (`Popover`, `Sheet`, `MenuBar`, `Combobox`, `RangeSlider`, `TagField`, `FileDrop`, `ShortcutField`; `NOT_PIECES`: `Dropped`, `popover_id` if public), the skill (one rule: a popover for a few controls beside what opened them, a sheet for a longer set that belongs to the page, a menu bar only in a desktop app with many commands, a combobox for more than about ten choices, tags for a short free list), regenerated `components.md`, `docs/component-looks.md` (the eight pieces' numbers as built).
- [ ] **Step 1:** `picked_pieces_pass`, failing (no pieces in it yet, or findings). **Step 2:** Pages, catalogue, skill, looks. **Step 3:** Full suite, clippy, fmt; pictures refreshed after looking. **Step 4:** Commit "Picked pieces in the gallery"; README status line.
