# Phase 4c: the inspector, swatches, the hex field

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The panel of properties of whatever is chosen, as Sagi picked it (Plain, row 37: part of the page, a fine line between it and the work and between its sections, sections that fold), with the two pieces it needs that the kit lacks: the palette as swatches and a hex field.

**Architecture:** `photophore::navigation::Inspector` lays out a head (a tinted tile with an icon, a title, a line under it, a "more" button) and sections, each a title row with a chevron that folds it on the spring and the app's own controls in it (the kit's `NumberField`, `Slider`, `Toggle`, `Segmented`, `Swatches`, `HexField`). `Swatches` and `HexField` live in `photophore::widgets` and `photophore::text`.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38. `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-08-phase-4-information-design.md`; row 37 of `docs/design-decisions.md`; the board's drawing `../squircle-ui/src/inspector_board.rs` (option Plain), the whole-window board `../squircle-ui/src/window_board.rs`, the sheet `../squircle-ui/renders/inspectors/sheet.png`.

## Global Constraints

- egui 0.38, no new dependency.
- Plain (board option 1): the panel on the page's own ground, a 1-point line at its start (the side toward the work: left in English, right in Hebrew); 16 in from either side; the head 14 from the top: a tile 32 (radius 9.6) tinted `mix(ground, accent, 0.18 by day … 0.30 by night)` with an 18 icon, the title 14.5 Strong 10 after the tile, the detail 11.5 muted under it, a "more" button at the end; 14 under the head the first section.
- A section: a line across the panel (`line × 0.8`) at its top, the title 12 Strong at 18 below it, a chevron (13, muted) at the end that folds it (down open, toward the reading end closed; the fold on the spring, at once with reduced motion), the content from 34, 12 after it.
- Swatches: the colours as discs 20 across, spread evenly over the width; the chosen one smaller (16) in a ring 24 across, 2 wide, in the accent (lighter by night), with a clear gap between.
- The hex field: a Well 32 high (radius 9.6) with a disc 12 of the colour 16 from its start, the hex (`#3E7DA0`, 13) after it, the eyedropper icon (15, muted) at its end as a button when the app gives it an action; typing a valid hex sets the colour; an invalid one is shown as is and marked.
- All turned over in Hebrew; every word from the app.

## Review Focus

1. A folded section's controls take no focus and no clicks (Task 1 `a_folded_section_takes_nothing`).
2. Hebrew: the line at the right edge, words from the right, chevrons pointing the other way when closed (Task 1 `in_hebrew_the_inspector_turns_over`).
3. A hex typed with or without `#`, in small letters, three digits (`#abc`), or wrong (`#12`, `zz`): set or marked, never a panic (Task 3 `hex_of_any_kind`).
4. Swatches with one colour, with twenty, in a narrow panel: never overlap (Task 2 `swatches_fit`).
5. The keyboard: Tab reaches each section's chevron, Enter or Space folds it; the swatches are a radio group (arrows move) (Tasks 1, 2).

---

### Task 1: `Inspector`

**Files:**
- Create: `crates/photophore/src/navigation/inspector.rs`; export in `navigation/mod.rs`.
- Test: `crates/photophore/tests/navigation_inspector.rs`; snapshots `inspector_night.png`, `inspector_day_rtl.png`.
- Produces: `Inspector::new(id_salt)`, `.head(icon, title, detail)`, `.more(|ui| ..)` (optional), `.section(title, |ui| ..)` (open by default; `.section_folded(..)` to start folded), `.show(ui) -> Response`.
- [ ] Steps: failing tests `the_head_and_sections_are_where_the_board_has_them`, `a_chevron_folds_its_section`, `a_folded_section_takes_nothing` (RF 1), `in_hebrew_the_inspector_turns_over` (RF 2), `inspectors_look_like_this`; implement; commit "Inspector".

### Task 2: `Swatches`

**Files:** Create `crates/photophore/src/widgets/swatches.rs`; test `crates/photophore/tests/widgets_swatches.rs`; snapshots.
- Produces: `Swatches::new(&mut chosen: usize, &colours: &[Color32])`, `.names(&[&str])` (read aloud; the app's words), `Widget`; a radio group (arrows move, Space/Enter choose), `changed()`.
- [ ] Steps: failing tests `a_click_chooses_a_colour`, `the_chosen_one_has_a_ring`, `swatches_fit` (RF 4), `arrows_move_among_them`; implement; commit "Swatches".

### Task 3: `HexField`

**Files:** Create `crates/photophore/src/text/hex.rs`; test `crates/photophore/tests/text_hex.rs`.
- Produces: `HexField::new(&mut colour: Color32)`, `.eyedropper(bool)` (the response says it was pressed), `Widget`.
- [ ] Steps: failing tests `typing_a_hex_sets_the_colour`, `hex_of_any_kind` (RF 3), `the_disc_shows_the_colour`, `the_eyedropper_is_a_button`; implement; commit "Hex field".

### Task 4: gallery, catalogue, skill

- The gallery's Window page gets the inspector beside the work (as the board), and a light's properties: position (two number fields), colour (swatches and the hex field), intensity (the Bar slider), behaviour (two switches and the segmented control). Catalogue, skill (the properties of what is chosen go in an `Inspector`, never a hand-made column), looks document, README.
- [ ] Steps: gallery and check suites pass; commit "Inspector in the gallery".
