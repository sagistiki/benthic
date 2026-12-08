# Phase 4: rulings and deferred findings

Decisions made while building, each with what it costs if wrong, and the review's findings. From the build.

## 4a: people, the avatar engine, the empty state (8.12)

- Design: Ruling: the approved avatar engine is moved into the kit as marks drawn both as SVG and with tiny-skia, not as SVG drawn with resvg — no new dependency; a mark the port missed would differ between the two (the review compared the port line by line).
- Task 1: Ruling: initials keep the board's ink where it reads at 4.5:1 on the disc and deepen toward black or white (whichever reads better there) where it does not (the kit's check asks 4.5:1; light hues by day did not reach it) — some avatars' initials are a little deeper than the board's.
- Task 1: Ruling: the dot of who is here goes to the bottom-left in Hebrew (the plan's constraint) — none.
- Task 1: Ruling: a group with one more than `most` draws everyone ("+1" would take the last face's place) — none.
- Task 1: Ruling: initials are whole letters (`unicode-segmentation`, already in the build through egui, now named in the kit's manifest) — one more line in the manifest.
- Task 2: Ruling: the engine keeps 6.28 (not TAU) for its two phases: the approved characters were drawn with it — a clippy allowance.
- Task 2: Ruling: the blob sheet's test starts at seed 1 and uses the approved sheet's names, so it compares one to one with `../squircle-ui/renders/avatars/sheet.png`; seed 1's SVG and "Maya"'s colour are pinned — a deliberate change to the engine must change the pins.
- Task 3: Ruling: the empty state's button is the kit's Medium (38 high, at least 126 wide), not the board's 40 — 2 points.
- Task 3: Ruling: the title and the detail are one line each, cut at the card less 24 at either side and recorded as cut for the check — a long line is cut, not wrapped.
- Task 4: Ruling: words the kit draws itself (initials, "+N", the empty state's lines) go through one helper in the kit's face, recorded for the check (the gallery's check found "+3" as plain egui text) — none.

### Fixed after the review of 4a

- Two empty states in one place shared their words' ids, so screen readers lost the first: ids from each one's own place (`two_empty_states_both_read`).
- A long title or detail ran past the card and the check could not see it: cut at the card and recorded so (`a_long_line_is_cut_where_the_check_sees_it`).
- `Avatar::blob(seed)` was read as the English "Avatar": the app names it (`.name(..)`; `blob_of` from the name) (`a_blob_is_named_by_the_app`).
- Minors fixed too: the blob's rim is cut once, not per layer (`the_rim_is_cut_once`); initials on a dark ground by day deepen toward white (`initials_read_on_a_dark_ground_by_day`); being here can be said in the app's words (`.here_label`, `here_is_said_in_words`); `EmptyState::on(..)` for a card or panel without its own card (`on_a_card_of_the_apps`); the blob sheet as the approved one; a character and a name's colour pinned across versions; the gallery's team card turned over in Hebrew; initials of flags, joined emoji and pointed Hebrew (`initials_of_any_name`); one more than `most` drawn (`one_more_is_drawn_not_counted`).

## 4b: the table (8.12)

- Task 1: Ruling: a column's place: the checkbox column 42 (its box 20 from the start), 12 between columns, 16 at an end without a box or an action, an action column 32 — the board's numbers, as the kit's rule; apps set the other widths.
- Task 1: Ruling: a number's digits each take the room of the widest, painted one by one and recorded for the check once, whole (changed after the review) — none.
- Task 1: Ruling: a growing column keeps at least its width while there is room for every column's width; narrower than that, all shrink together, the growing ones too (changed after the review: they shrank to nothing first) — none.
- Task 2: Ruling: rows are drawn only where they show: by the clip in a scroll area around the table, or in a scroll area of the table's own with `max_height`, under a fixed header — none.
- Task 3: Ruling: a plain click chooses that row alone (as a file list does), Cmd adds or lets go, Shift takes the run from the last clicked; the arrows move and choose (Shift extends), Space chooses or lets go — an app wanting checkbox-only choosing has no switch for it.
- Task 3: Ruling: rows are read by their first column's words, which therefore appear twice to a screen reader's tree (the row and its cell); chosen is AccessKit's "selected", not egui's "toggled".
- Task 4: Ruling: the check no longer measures the gap up and down between controls in different rows (or the header) of one table (they repeat a row apart by design); two tables, or two controls of one row, it still measures (narrowed after the review) — a table whose rows are spaced off the scale goes unflagged.
- Task 4: Ruling: the header's quiet titles deepen toward the text where they would read under 4.5:1 (the Hollow well by day: 4.41) — a little darker than the board there.

### Fixed after the review of 4b

- What is chosen was kept as shown rows, so a sort moved the choice to other data: the app gives its order (`.order(&display_to_item)`); the choice, the keyboard's place and a row opened are items (`the_choice_follows_the_data_through_a_sort`).
- Every row was a Tab stop of its own: the table is one stop and screen readers hear the row the keyboard is on (a Grid with its active row) (`the_table_is_one_tab_stop_and_shows_where_it_is`).
- Rows could not be opened: Enter, or a double click, opens a row (`TableResponse::opened_row`; `enter_and_a_double_click_open_a_row`).
- Titles and cells ran past their columns and the check could not see it: cut where their column ends and recorded so (`cut_words_are_told_to_the_check`, `the_sort_mark_stays_in_its_column`, `a_narrow_table_keeps_its_names`).
- Minors fixed too: Home, End, Page Up and Page Down (a page is what shows), Left and Right kept in the table (`keys_that_go_far`); the keyboard starts from the first chosen row or the first shown; "all" counts only the rows shown (`all_counts_only_its_rows`); the choice is pruned of rows that went and doubles (`rows_going_away`); rows are screen readers' rows with their place, cells their cells, the sort direction on its header (`the_table_tells_its_size_and_sort`); a title that does not sort is not a button; a number is recorded whole; reduced motion scrolls at once; the hover wash follows the pointer; `Cell::icon_text` (`an_icon_before_the_words`); `Table::height`, so a card can be sized to its table (`a_table_says_how_tall_it_is`); the Hollow foot is 6 (the board's 8 with the 2 after the header in it).
- Ruling: one key moves one row; a click closer than 0.3 s after a click on another row counts as a third click in egui, not a double — a quick double click right after choosing another row does not open.

## 4c: the inspector, swatches, the hex field (8.12)

- Task 2: Ruling: each swatch is pressed in its share of the row (halfway to its neighbours, the ends to the edges), so targets are 24 high and meet: the kit's check asks 24 × 24 and gaps on the scale, and discs 20 spread evenly leave neither — the discs stand where the board has them.
- Task 2: Ruling: swatches that do not fit one row (a ring apart at the least) go on in rows 8 apart — the board shows one row.
- Task 2: Ruling: an index past the palette chooses none (a colour typed that is none of it); Tab then lands on the first — an app must pass such an index itself.
- Task 2: Ruling: the ring comes in on the spring (at once with reduced motion), a hovered disc grows a touch — the board is still.
- Task 3: Ruling: `HexField::eyedropper(label)` takes the button's words from the app (the plan said a bool; every word is the app's), and `show(ui)` gives a `HexResponse` saying it was pressed; `Widget` still works without it — none.
- Task 3: Ruling: a valid hex sets the colour as it is typed; an invalid one is marked once the field is left (or Enter pressed), not while typing; Escape gives the colour's own hex back; more than 16 letters are not kept — a typed `#12` stays in the field, marked, until changed.
- Task 3: Ruling: the hex reads left to right in Hebrew too, after the disc from the right — none.
- Task 4: Ruling: the gallery's eyedropper takes the accent (the gallery has no screen to pick from); the intensity's value beside its bar is the gallery's (the kit's Slider shows none) — none.
- Found while building: Segmented lost the focus after one arrow (the item moved to was sensed without focus later in the frame) — fixed, with `the_focus_goes_with_the_arrows`; Swatches share the fix.
