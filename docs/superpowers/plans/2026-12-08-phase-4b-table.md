# Phase 4b: the table and the long list

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A table as Sagi picked it (Lines, row 34; Hollow as the option for short lists in a card or panel): columns the app defines and cells it draws, a header that sorts, rows chosen with Inset checkboxes, the mouse and the keyboard, and ten thousand rows as fast as ten.

**Architecture:** `photophore::data::Table` holds the columns (kind, width, title) and draws the header, the lines or the hollow, the chosen and hovered rows, and the checkboxes; each cell is a child Ui the app fills through `Cell` (with `text`, `number`, `badge`, `icon` helpers, or anything). Rows are drawn only where they show (a vertical scroll area of fixed rows, 44 high). What is chosen and how it is sorted are the app's state, passed in; the table never reorders the app's data.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38. `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-08-phase-4-information-design.md`; row 34 of `docs/design-decisions.md`; the board's drawing `../squircle-ui/src/table_board.rs`, its sheet `../squircle-ui/renders/tables/sheet.png`.

## Global Constraints

- egui 0.38, no new dependency.
- Lines (board option 1): rows 44 high on the page; a header 34 high of quiet words (11.5 Strong, muted) with a line under it; a line `line × 0.7` between rows; the chosen row tinted `mix(ground, accent, 0.12 by day … 0.20 by night)`, the row under the pointer washed `mix(ground, text, 0.06)`; the chosen row's first words Strong.
- Hollow (option 4): the table a well (radius 18) inset 6; no lines; the chosen row a raised piece (radius 11, white by day, `raised` by night, a fine edge), the hovered row `mix(well, text, 0.07)`.
- Columns: a checkbox (Inset, 17) at 20 from the start; text from the start; numbers at the end, their digits each in the room of the widest; a badge (Solid, 20 high); an action icon (15, muted) at 16 from the end. Mirrored in Hebrew (numbers still at the end, which is then the left).
- The header's sort mark: `sort-down`/`sort-up` (13, muted) after the sorted column's title.
- Every word from the app.

## Review Focus

1. Ten thousand rows: a frame draws only the rows that show (Task 2 `ten_thousand_rows_draw_what_shows`).
2. Hebrew: text from the right, numbers at the left end, checkboxes at the right (Task 1 `in_hebrew_the_columns_turn_over`).
3. The keyboard: arrows move, Space chooses, Shift+arrows choose a run, Cmd/Ctrl+A all, and the moved-to row scrolls into sight (Task 3).
4. A table narrower than its fixed columns: the growing column shrinks to nothing, nothing overlaps or panics (Task 1 `a_narrow_table`).
5. The app's rows changing count (fewer than the focused row) never panics (Task 3 `rows_going_away`).

---

### Task 1: columns, cells, Lines and Hollow

**Files:**
- Create: `crates/photophore/src/data/mod.rs`, `data/table.rs`; `pub mod data;` in `lib.rs`
- Test: `crates/photophore/tests/data_table.rs`; snapshots `table_lines_night.png`, `table_lines_day_rtl.png`, `table_hollow_night.png`

**Interfaces:**
- Produces: `Table::new(id_salt: impl Hash, rows: usize)`, `.column(Column)`, `.look(TableLook::{Lines, Hollow})`, `.chosen(&mut Vec<usize>)` (adds the checkbox column), `.sorted(&mut Option<(usize, Order)>)`, `.max_height(f32)`, `.show(ui, |cell: &mut Cell| ..) -> TableResponse { clicked_row: Option<usize>, changed: bool }`. `Column::text(title)`, `Column::number(title)`, `Column::badge(title)`, `Column::action()`, `.width(f32)`, `.grow()`. `Cell { row, column, .. }` with `text(&str)`, `strong` (the chosen row), `number(&str)`, `badge(&str, Tone)`, `icon(name)`, `ui()`.
- [ ] Steps: failing tests `the_cells_are_where_their_columns_are`, `numbers_line_up_by_their_digits`, `in_hebrew_the_columns_turn_over` (RF 2), `a_narrow_table` (RF 4), `tables_look_like_this`; implement; commit "Table".

### Task 2: the long list

- Rows only where they show (`ScrollArea::vertical().show_rows`), the header fixed above them.
- [ ] Steps: failing tests `ten_thousand_rows_draw_what_shows` (RF 1: cells asked for in a frame ≤ rows that fit + 2), `scrolling_shows_later_rows`; implement; commit "Long lists".

### Task 3: choosing and sorting

- A click on a row's checkbox or the row (with Cmd/Ctrl adds, with Shift a run); the header checkbox all/none (mixed when some); a click on a title sorts by it (down, up, none); the keyboard as RF 3; screen readers: the table a `Table`, rows `Row` with their first column's words, chosen read as selected.
- [ ] Steps: failing tests `a_click_chooses_a_row`, `shift_chooses_a_run`, `the_header_box_chooses_all`, `a_title_sorts`, `arrows_and_space`, `select_all`, `the_moved_to_row_scrolls_into_sight`, `rows_going_away` (RF 5), `the_table_is_read_as_a_table`; implement; commit "Choosing and sorting".

### Task 4: gallery, catalogue, skill

- A "Data" page in the gallery (the board's shows table, a Hollow one in a card, a list of 10 000); catalogue and its test; the skill (data in rows is a `Table`, never rows of labels; the app sorts its data by the table's sort state); `docs/component-looks.md`; README.
- [ ] Steps: gallery and check suites pass; commit "Tables in the gallery".
