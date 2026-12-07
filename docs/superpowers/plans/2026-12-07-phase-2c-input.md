# Phase 2c: search field, number field and stepper, command palette, date and time

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The input pieces of phase 2 whose looks are chosen: the search field (the Well of the sidebar), the number field (the inspector's small Well) with the stepper Sagi picked (Ends, row 51), the command palette (Bare, row 36), and the date and time picker (Block, row 38).

**Architecture:** The search field is the kit's `TextField` with new options (height, a leading icon, a clear button), so it keeps the field's bidi editing. The number field keeps its own small edit buffer (digits only). The palette and the date picker are floating things on 2a's overlay layer (the palette modal, the calendar a popover under its field). Dates are plain `Date { year, month, day }` with the kit's own calendar arithmetic, and words come from a `Calendar` the app gives (`Calendar::english()`, `Calendar::hebrew()`), as the spec says.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38. Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-2-app-structure-design.md` (approved 7.12): "SearchField", "NumberField", "CommandPalette", "DatePicker", and the date-words call.

## Global Constraints

- egui 0.38, no fork; no new dependency (no date library).
- Draw only through egui's painter; colours from the tokens; numbers from the boards (`../squircle-ui/src/{sidebar_board,inspector_board,palette_board,date_board}.rs`, `options/stepper_*.png` option 1 Ends).
- Everything from the reading side; numbers, times and shortcuts read left to right in any language.
- The kit has no words of its own except the palette's key hints and its empty line, which the app can replace; all calendar words come from `Calendar`.
- Gaps between controls on the scale; hit areas at least 24; every control named.
- Commits as before; nothing pushed.

## Review Focus

1. Hebrew typed into the palette and the search field: it matches Hebrew labels and runs from the right (Task 3, `hebrew_finds_hebrew`; Task 1, `a_hebrew_search_runs_from_the_right`).
2. A number field given text that is not a number ("12a", "-", ""): on Enter or leaving it, the last good value stays; values outside the range are held to it (Task 2, `bad_text_keeps_the_last_good_value`).
3. Dates at the edges of months and years: 29 February 2028 exists, 2027 has none; next month from 31 January lands on 28/29 February; December goes to January of the next year (Task 4, `months_and_years_turn_over`).
4. A palette search with nothing found: one quiet line says so; Enter picks nothing (Task 3, `nothing_found`).
5. The palette opened over an open menu: the menu closes (Task 3, `the_palette_closes_an_open_menu`).

---

### Task 1: Search field (and the TextField options under it)

**Files:**
- Modify: `crates/photophore/src/text/field.rs` (options `.height(f32)` (default 44), `.leading_icon(&'static str)`, `.clearable(bool)`), `crates/photophore/src/navigation/sidebar.rs` (`.search(&'a mut String, hint: &'a str)` under the app row), `crates/photophore/src/navigation/mod.rs` (`SearchField`)
- Create: `crates/photophore/src/text/search.rs` (`SearchField`), re-exported from `text`
- Test: `crates/photophore/tests/text_search.rs`, snapshot `search_night.png`, `search_day_rtl.png`

**Interfaces:**
- Produces: `TextField::height(self, f32)`, `TextField::leading_icon(self, &'static str)`, `TextField::clearable(self, bool)`; `pub struct SearchField<'a>` with `SearchField::new(query: &'a mut String)`, `.hint(&'a str)` (default none), `.width(f32)` (default 240), `.label(&'a str)`; `impl Widget + Piece`. Its response is `changed()` when the query changes. `Sidebar::search(self, query: &'a mut String, hint: &'a str)`.

The look (sidebar board): a Well 34 high, radius 10.2; the `search` icon 15 `muted` centred 17 in from the start; the text (Label size 13) 31 in from the start; the hint 13 `mix(muted, ground, 0.2)`. With text in it: a `close` icon 14 `muted` 17 in from the end, a 24 × 24 hit area named "Clear". Escape clears it (and leaves the focus in it).

- [ ] **Step 1: Failing tests**: `typing_searches_and_escape_clears` (type "sh" → query "sh", `changed()`; Escape → ""); `the_clear_mark_clears` (click "Clear" → ""); `a_hebrew_search_runs_from_the_right` (Review Focus 1: the typed record's right edge 31 from the field's right in RTL); `it_is_34_high`; `search_looks_like_this`.
- [ ] **Step 2:** Run; expect compile failure. **Step 3:** Implement (TextField's inner rect takes a start and an end pad; the icon and the clear mark are painted and sensed by the field). **Step 4:** Run, pictures once with `UPDATE_SNAPSHOTS=1`, look, run again. **Step 5:** Commit "Search field".

### Task 2: Number field, with the stepper (Ends)

**Files:**
- Create: `crates/photophore/src/text/number.rs` (`NumberField`), re-exported from `text`
- Test: `crates/photophore/tests/text_number.rs`, snapshots `number_night.png`, `number_day_rtl.png`

**Interfaces:**
- Produces: `pub struct NumberField<'a>` with `NumberField::new(value: &'a mut f64)`, `.label(&'a str)` (the small letter or word inside it, e.g. "X"; also its name), `.range(RangeInclusive<f64>)`, `.step(f64)` (default 1), `.decimals(usize)` (default 0), `.unit(&'a str)` (shown after the number, e.g. "px"), `.width(f32)` (default 110), `.stepper(bool)` (Ends: − at the start, + at the end, the number in the middle); `impl Widget + Piece`; `changed()` when the value changes.

The look: compact (inspector): a Well 32 high, radius 9.6; the label 12 Strong `muted` 10 in from the start; the number 13 Body `text` 10 in from the end, left to right. With the stepper (stepper board, option 1): a Well 44 high, radius 13.2; − and + as 30 × 30 washes (`mix(well, text, 0.08)`, radius 9) 22 in from each end (centre), the icons 16 `text`; the number centred; the label then stands outside it (its name only). Behaviour: Up/Down add or take a step (Shift: ten steps); typing while focused edits a buffer of digits, `.`, `-`; Enter or leaving it commits; Escape reverts; a drag sideways on the field changes the value by a step per 4 points (the other way in Hebrew); values are held to the range; − and + are buttons (named "Less" and "More" unless the app names them) and hold at the ends of the range (disabled).

- [ ] **Step 1: Failing tests**: `arrows_step_and_shift_steps_ten`; `typing_commits_on_enter_and_escape_reverts`; `bad_text_keeps_the_last_good_value` (Review Focus 2); `the_range_holds_and_the_ends_disable`; `the_stepper_buttons_step` (and in Hebrew − stands at the right); `number_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Number field and stepper".

### Task 3: Command palette (Bare)

**Files:**
- Create: `crates/photophore/src/overlay/palette.rs`, re-exported from `overlay`
- Test: `crates/photophore/tests/overlay_palette.rs`, snapshots `palette_night.png`, `palette_day_rtl.png`

**Interfaces:**
- Consumes: 2a's `show_floating(.., modal: true, ..)`, `open`, `close`, `is_open`, `open_of`/menus closing.
- Produces: `pub struct Command<'a>` with `Command::new(id: &'a str, label: &'a str)`, `.icon(&'static str)`, `.shortcut(&'a str)`, `.group(&'a str)`; `pub struct CommandPalette<'a>` with `CommandPalette::new(id: Id)`, `.command(Command)`, `.hints(move: &'a str, open: &'a str, close: &'a str)` (default "Move", "Open", "Close"), `.empty(&'a str)` (default "Nothing found"), `.show(self, ctx) -> Option<String>` (the id picked). It opens itself on Cmd+K (Ctrl+K off the Mac) and by `overlay::open(ctx, id)`.

The look (palette board, Bare): a floating panel over the dimmed page (modal), `min(600, window − 32)` wide, its top at a fifth of the window; radius 20, lift 1.4. The head 54 high: `search` 18 `muted` centred 28 in, what is typed 16.5 Body `text` 48 in, a caret 1.6 in the accent; a 1-point `line` under it. Then 6, rows: a group title 11 Strong `muted` 20 in (28 high); a command 40 high, inset 6, radius 11: icon 18 at 28 in (`text` when active, else `muted`), label 14 at 50 in (Strong when active); a shortcut as a 30 × 20 chip, radius 6, fill `mix(behind, text, 0.09)`, the command icon 11 and the letter 11.5 Strong `muted`, 18 from the end, left to right; the active row without a shortcut shows `arrow-right` 15 `muted` 26 from the end (`arrow-left` in Hebrew). The active row `mix(surface, text, 0.08)`. Then 6 and the foot 38: a 1-point `line` over it; from 22 in: key chips 18 round, fill `mix(surface, text, 0.10)`, icons 11 `muted` (`arrow-up` `arrow-down` → Move, `arrow-right` → Open, `close` → Close), the words 11.5 `muted`. Too many rows for the window: the rows scroll, the active one kept in view.

Matching: case is ignored and the letters typed must appear in order in the label; labels that start with what is typed come first, then those with a word that does, then the rest; groups keep their order and vanish when empty. Up and Down move and wrap; Enter picks; Escape, a click on the dimmed page, or Cmd+K again closes; typing edits the query (Backspace deletes; the query is set with the kit's bidi, so Hebrew runs from the right).

- [ ] **Step 1: Failing tests**: `cmd_k_opens_and_typing_filters`; `the_keyboard_picks`; `hebrew_finds_hebrew` (Review Focus 1); `nothing_found` (Review Focus 4); `the_palette_closes_an_open_menu` (Review Focus 5); `palette_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Command palette: Bare".

### Task 4: Dates, the calendar words, the date picker (Block)

**Files:**
- Create: `crates/photophore/src/text/date.rs` (`Date`, `Calendar`, `DatePicker`), re-exported from `text`
- Test: `crates/photophore/tests/text_date.rs`, snapshots `date_night.png`, `date_day_rtl.png`

**Interfaces:**
- Produces: `#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)] pub struct Date { pub year: i32, pub month: u8, pub day: u8 }` with `Date::new(y, m, d) -> Option<Date>`, `days_in_month(y, m) -> u8`, `weekday(self) -> u8` (0 Sunday … 6 Saturday), `add_months(self, n: i32) -> Date` (the day held to the month's last); `pub struct Calendar { pub months: [String; 12], pub weekdays: [String; 7] (Sunday first, short), pub first_day: u8, pub hours_24: bool, pub am: String, pub pm: String }` with `Calendar::english()` (week from Sunday, 12 hours) and `Calendar::hebrew()` (week from Sunday, 24 hours) and `format(&self, Date) -> String` ("17 June 2027" / "17 ביוני 2027"); `pub struct DatePicker<'a>` with `DatePicker::new(value: &'a mut Date)`, `DatePicker::range(from: &'a mut Date, to: &'a mut Date)`, `.calendar(Calendar)`, `.today(Date)`, `.label(&'a str)`, `.width(f32)`; `impl Widget + Piece`; `changed()` when a date is chosen.

The look (date board, Block): the field is a Well 44 (radius 13.2) with the date (or "from – to") 14.5 Body 14 in from the start and `calendar` 18 `muted` 22 from the end; open, the accent edge 1.5. The month opens under it (gap 8) as a floating panel like the menus' (radius 18, lift 0.9, `mix(surface, raised, 0.5)` by night), at least 280 wide: the month and year 14.5 Strong 18 in from the start, centred 30 down; `chevron-left` and `chevron-right` 15 at the end, 28 apart (each a 28 × 28 button named by the month it goes to); the weekday letters 11 Strong `muted` 58 down; the days in cells `(width − 24) / 7`, 13 Body (Strong when chosen), from the reading side. Chosen: a block of the accent (radius 0.30 × its height), the day in `on_accent`. Between the two ends of a range: a quiet band `mix(surface, accent, 0.22 night / 0.13 day)`, the days in the accent's text colour. Today: a 1.5 ring `mix(line, muted, 0.7)`. Under the pointer: `mix(surface, text, 0.08)`. Keyboard: arrows move a day (mirrored left and right in Hebrew), Page Up and Down a month, Enter chooses, Escape closes. In a range the first click sets the start, the second the end (swapped if earlier).

- [ ] **Step 1: Failing tests**: `months_and_years_turn_over` (Review Focus 3); `weekdays_are_right` (1 January 2027 is a Friday; 7 December 2026 a Monday); `a_click_chooses_a_day`; `the_keyboard_moves_and_chooses`; `a_range_is_two_clicks`; `in_hebrew_the_week_runs_from_the_right`; `date_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Date picker: Block".

### Task 5: Time field

**Files:**
- Modify: `crates/photophore/src/text/date.rs` (`TimeField`)
- Test: `crates/photophore/tests/text_date.rs` (more tests), snapshot `time_day_rtl.png`

**Interfaces:**
- Produces: `pub struct TimeField<'a>` with `TimeField::new(hour: &'a mut u8, minute: &'a mut u8)` (hour 0–23), `.calendar(Calendar)`, `.label(&'a str)`; `impl Widget + Piece`; `changed()`.

The look (date board): two small Wells 54 × 40 (radius 12), the hour and the minute 16 Strong centred, a ":" 16 Strong `muted` between them, left to right in any language; with 12 hours, a Raised `Segmented` of `am` and `pm` 12 after them (Small). Each Well is a focusable control named "Hour" / "Minute" (unless the app names them): Up/Down step (minutes by 1, Shift by 5), typing two digits sets it, wrapping 23→0 and 59→0.

- [ ] **Step 1: Failing tests**: `the_arrows_turn_hours_and_minutes`; `typing_sets_and_twelve_hours_show_am_pm`; `time_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Time field".

### Task 6: The Input page, the search in the window, catalogue, skill, check

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (a page "Input": SearchField, NumberField compact and with the stepper, DatePicker single and range, TimeField, and a button that opens the CommandPalette with a dozen commands in two groups, in both directions; the Window page's sidebar gets its search field and its X/Y become NumberFields), `crates/photophore-gallery/tests/{check,gallery}.rs` (`Page::Input`), the catalogue and its test (`SearchField`, `NumberField`, `CommandPalette`, `DatePicker`, `TimeField`; `NOT_PIECES`: `Command`, `Date`, `Calendar`), the skill (one rule: a search field filters what is on the screen, the palette runs commands; a NumberField for a value with a unit; dates through `Calendar`), regenerated `components.md`; `crates/photophore-check/tests/check.rs` gains `inputs_pass` (the Input page's pieces, both modes, with the palette open).
- [ ] **Step 1:** `inputs_pass`, failing (no pieces). **Step 2:** Page, catalogue, skill. **Step 3:** Full suite, clippy, fmt; pictures refreshed after looking. **Step 4:** Commit "Input page"; README status line.
