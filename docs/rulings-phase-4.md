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
- Task 2: Ruling: a row holds swatches at least 26 apart (a ring and 2), so the end ones' share is 24 too; the row's middle is 11 under its top, as the board (the ring reaches 1 above it) — a full row holds one fewer than rings would allow.
- Task 2: Ruling: swatches that do not fit one row (a ring apart at the least) go on in rows 8 apart — the board shows one row.
- Task 2: Ruling: an index past the palette chooses none (a colour typed that is none of it); Tab then lands on the first — an app must pass such an index itself.
- Task 2: Ruling: the ring comes in on the spring (at once with reduced motion), a hovered disc grows a touch — the board is still.
- Task 3: Ruling: `HexField::eyedropper(label)` takes the button's words from the app (the plan said a bool; every word is the app's), and `show(ui)` gives a `HexResponse` saying it was pressed; `Widget` still works without it — none.
- Task 3: Ruling: six digits set the colour as they are typed, three only on Enter or on leaving (changed after the review: on the way to six they flashed another colour); an invalid entry is marked once the field is left (or Enter pressed), and gives way when the colour changes from elsewhere; Escape gives back the colour the typing began from; more than 16 letters are not kept — none.
- Task 3: Ruling: the hex reads left to right in Hebrew too, after the disc from the right — none.
- Task 4: Ruling: the gallery's eyedropper takes the accent (the gallery has no screen to pick from); the intensity's value beside its bar is the gallery's (the kit's Slider shows none) — none.
- Task 1: Ruling: `Inspector::more(label)` names the "more" button and `InspectorResponse::more` says it was pressed (the plan had `.more(|ui| ..)`); what it opens is the app's (a menu with `dropdown`) — none.
- Task 4: Ruling: the board's switch (40×24) is a new size of the kit's, `ToggleSize::Compact`, used for the inspector's switches; the Behaviour rows are the gallery's (words at the start, the switch at the end, 36 apart, the choice across the width at 72), as the board — none.
- Task 2: Ruling (open for Sagi): the swatches' ring comes in on the spring and a hovered disc grows a touch; the board is still — one line each to take out.
- Found while building: Segmented lost the focus after one arrow (the item moved to was sensed without focus later in the frame) — fixed, with `the_focus_goes_with_the_arrows`; Swatches share the fix.

## 4d: charts and number tiles (8.12, built in a session of its own, branch `charts-4d`)

- Ruling: a value is written by the app's `.format(|v| ..)` (default: Rust's plain `{v}`), not a slice of ready strings — one closure serves bars, lines and every series — cost if wrong: an app holding ready strings writes a closure that looks them up.
- Ruling: at rest every bar is full colour; with the pointer on the chart, the bar under it stays full and the rest go 55% toward the card (the board shows the hover state only) — cost if wrong: one line, if he wants the rest lighter at rest too.
- Ruling: charts and tiles stand on the kit's card (`Role::Surface`, radius 20, lift 0.3: the board's card is the surface colour with a 0.3 shadow), `.card(false)` for the page, `.on(colour)` for a panel's or card's own ground (as the empty state) — none.
- Ruling: Strong is the kit's 620 (the board's Strong face), not 700 — none.
- Ruling: the tooltip takes the board's sizes (24 high, corner 8, 12 Strong, point 5, 8 above the bar), the Ink tooltip's colours, no shadow and no delay, painted here rather than through `widgets::tooltip` (30 high, 12.5 Body, under its anchor, after a delay) — cost if wrong: a second ink tooltip in the kit; folding them into one changes the general tooltip's size.
- Ruling: the scale runs from zero (lines from the lowest when it is below zero) with the highest at 92% of the plot, as the board; the tile's trend the same, not stretched from its lowest to its highest — cost if wrong: a series of large values with small changes looks flat (no `.range(..)` yet).
- Ruling: the tile's trend has the Soft fill (28%, the board's Soft tile), since lines are Soft — cost if wrong: one line, if he wanted the Solid tile's bare line.
- Ruling: only the first series gets the dot at its last point; the first fill is 26%, later ones 22% (the board) — none.
- Ruling: series colours skip one within 0.1 (OKLab) of a colour already taken, so the Purple scheme's accent is not followed by the board's purple (its second line is then the next distinct palette colour); only the accent is lifted by night (the board), the palette's colours are as the theme shows them — cost if wrong: under some schemes the second line is not purple.
- Ruling: a chart is an AccessKit figure named by its title; each bar an image node named by its label, each point "series, step" (the comma is the kit's, the words the app's), the value as written as the node's value (once, not in the name too); a bar or step without a label is read by its number from 1; names and values are made only when screen readers ask — cost if wrong: the joining comma reads oddly in some language.
- Ruling: lines show the nearest point's value under the pointer (the nearest step, then the nearest series there), with a dot in a ring; the board draws no hover on lines — cost if wrong: an extra he did not see on the board; remove one block.
- Ruling: a NaN or infinite value is not drawn, never hot and not read (a bar), and breaks a line; the app's format is never asked to write it — none.
- Ruling: the line chart's title keeps its own width up to half the line, the legend takes the rest; a legend name is cut first — cost if wrong: on a narrow chart with long series names the legend is cut rather than the title.
- Ruling: a bar is 24 wide or `slot × 0.72` when the slots are narrower — none.
- Ruling: the tile's trend starts 18 after the badge, at least 78 from the start (the board's 78), at 16 without a badge; `Stat::colour(n)` picks its series colour so a tile matches a chart's line — none.

### Fixed after the review of 4d

- A bar without a value (NaN, infinity) could be hot and wrote "NaN"/"inf" (or the app's format of it) in the tooltip and for screen readers: never hot, not read, never written (`a_missing_value_is_not_written`).
- A long legend ran out of the card unclipped and the title vanished: clipped to the card, cut and recorded, the title keeps its room (`a_long_legend_stays_in_the_card`).
- `.card(false)` assumed the page as the ground: `.on(colour)` on the three (`off_the_card_on_the_apps_ground`).
- Minors fixed too: the value read once (the name holds the label, the node's value the value; tests now assert the value); names and values made only when screen readers ask; the tooltip 48 wide for "2,310" as the board (words + 18); the tooltip kept on the screen (`the_tip_stays_on_the_screen`); the title's 16 measured from the legend's dot; the palette not lifted by night (`later_colours_are_the_palette_as_shown`); no trend in the tile's padding when the badge leaves no room (`no_room_no_trend`); the trend test checks the inner room.

### Deferred minors (4d)

- Which bar is under the pointer is not returned (a click on a bar to open its day needs it): a `ChartResponse` with `hovered`/`clicked` index.
- No axis values or grid labels (the board has none).
- A line chart of thousands of points makes thousands of AccessKit nodes; a long series may want one node per series with a summary.
- The keyboard cannot move through the bars or points (screen readers read them as nodes; the tooltip shows only under the pointer).
- `series_colour` allocates a small Vec per call, and `soft_line` clones each run for its stroke (a few per frame; cheap at the board's sizes).
- Very large magnitudes (around 1e38) overflow the scale to infinity and the chart lies flat (nothing NaN drawn): the scale in f64.
- `BarChart` has no `.colour(n)` (it always takes the accent); `labels` takes `&[&str]`, so an app holding `Vec<String>` makes a `Vec<&str>`; the tile has no group name and its trend is not read.
- `series_are_told_apart` checks the first four series at 0.08 (the code skips below 0.1); the check test (`photophore-check/tests/charts.rs`) does not hover, so the tooltip's words are checked only by the unit tests; `common::bad_points` looks for NaN, not infinity.

### Fixed after the review of 4c

- Typing a hex a key at a time set a three-digit colour on the way to six (a light flashed #33EE77), and Escape could not undo: six digits live, three on Enter or leaving, Escape gives back the colour from before (`typing_key_by_key_never_passes_through_a_short_hex`, `escape_gives_back_the_colour_before`).
- A wrong entry stayed after the colour changed elsewhere: it gives way (`a_wrong_entry_gives_way_to_a_colour_from_elsewhere`).
- Screen readers heard no swatch chosen (selected instead of a radio's checked): checked, as the kit's Radio (`a_click_chooses_a_colour`).
- The chevrons did not say whether a section was open: expanded or not (`a_chevron_says_if_its_section_is_open`).
- The end swatches of a full row were under 24 (`swatches_fit`, ten and twenty in 244).
- Long titles ran under the buttons and the check was not told: cut before them and recorded (`long_titles_are_cut_and_told`).
- Minors fixed too: a section's fold, height and widgets' ids are kept by its title, so sections that come and go move nothing (`folds_stay_with_their_section`); the chevron 13 at 23 in and "more" 16 at 24 in, as the board (`the_chevrons_and_more_are_where_the_board_has_them`); anything typed that is not a hex is shown and marked (`zz`); Cmd+C copies the hex (`the_hex_is_copied`); a long entry is cut at the eyedropper and the check told; the gallery's Behaviour, Colour and Intensity sections as the board (switches 40×24 at the end, rows 36 apart, the choice 34 high across the width, the hex field 36 under the swatches, the bar 198).

### Deferred minors (4c)

- Folding is not a glide shut: the content goes at once and the room springs closed (opening is revealed through the clip).
- The hex field has no caret, selection or Cmd+A; the first key replaces the hex but a first Backspace edits it; `##abc` is accepted and `#RRGGBBAA` is not.
- A hex field without `.label()` is a text input with no name.
- Swatches: no radio group around them with a name; Up and Down do not move between rows; the focus ring (15) reaches the neighbours at the closest spacing.
