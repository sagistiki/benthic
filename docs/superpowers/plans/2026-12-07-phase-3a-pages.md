# Phase 3a: moving between pages and tabs

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Pages change with the Shared axis move Sagi picked (row 59) and tabs with Slide (row 60), from the reading side, on the theme's spring, without holding up a click.

**Architecture:** `Pages<K>` (`photophore::motion`) keeps which page shows and which it came from (in egui's memory, by the container's id). While a move runs it draws the old page in a non-interactive layer (an `Area` that takes no input) and the new page in place, each shifted and faded; then only the new one. `Tabs` uses it with the Slide look, keyed by the tab's index.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38. Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-3-motion-design.md`; rows 59–60 of `docs/design-decisions.md`; boards `crates/photophore-gallery/options/transition_page.mp4`, `transition_tabs.mp4`.

## Global Constraints

- egui 0.38, no new dependency. Motion on `look.character.travel()`; reduced motion makes every move a fade (offset 0).
- Forward runs along the reading direction (the new page from the right in English, from the left in Hebrew); back the other way.
- A move never holds up input: the new page takes clicks from its first frame; the old one takes none.

## Review Focus

1. A page change in the middle of a move (a third page before the second has settled) starts from where things are, with no flash of an empty frame (Task 1 `a_change_mid_move_starts_from_there`).
2. Two pages drawn by the same closure with the same widgets do not clash (egui ids) (Task 1 `the_same_page_twice_does_not_clash`).
3. Hebrew: the new page comes from the left going forward (Task 1 `in_hebrew_forward_comes_from_the_left`).
4. Reduced motion: no offset at all (Task 1 `reduced_motion_only_fades`).
5. Tabs: going to a tab on the left slides the other way (Task 2 `tabs_slide_the_way_the_tab_moved`).

---

### Task 1: `Pages`

**Files:**
- Create: `crates/photophore/src/motion/pages.rs`; `mod pages; pub use pages::{Going, Pages, PagesLook};` in `motion.rs`
- Test: `crates/photophore/tests/motion_pages.rs`, snapshots `pages_mid_night.png`, `pages_mid_day_rtl.png`

**Interfaces:**
- Produces: `pub struct Pages<'a, K>` (`K: Clone + PartialEq + Hash + Send + Sync + 'static`) with `Pages::new(current: &'a K)`, `.look(PagesLook)` (`SharedAxis` default, `Slide`), `.order(impl Fn(&K) -> i64 + 'a)` (forward when the new page's order is greater; default: forward), `.going(Going)` (`Forward`/`Back`: the app says), `.id_salt(impl Hash)`, `.show(self, ui, add: impl FnMut(&mut Ui, &K)) -> Response`.
- Shared axis: old page shifted `-30·q` along the way and faded `1 − 2q`; new page shifted `30·(1 − q)` and faded `(q − 0.3)/0.7`. Slide: old `−w·q`, new `w·(1 − q)`, no fade.
- [ ] **Step 1: Failing tests**: `a_new_page_moves_in_from_the_reading_end` (a frame into the move the new page's button is right of its place, then at it); `in_hebrew_forward_comes_from_the_left` (RF 3); `going_back_runs_the_other_way` (`.order`); `only_the_new_page_takes_clicks`; `after_the_move_only_the_new_page_is_drawn`; `a_change_mid_move_starts_from_there` (RF 1); `the_same_page_twice_does_not_clash` (RF 2: no egui id warning, both buttons answer); `reduced_motion_only_fades` (RF 4); `pages_look_like_this` (a frame mid-move).
- [ ] **Step 2–5:** run (compile failure), implement, run, pictures (look), commit "Pages".

### Task 2: Slide in `Tabs`

**Files:**
- Modify: `crates/photophore/src/navigation/tabs.rs` (`show`'s content is `FnMut`; drawn through `Pages` with `PagesLook::Slide`, keyed by the tab's index, ordered by it)
- Test: `crates/photophore/tests/navigation_tabs.rs` (new tests), snapshot `tabs_slide_mid.png`
- [ ] **Step 1: Failing tests**: `tabs_slide_the_way_the_tab_moved` (RF 5: to the right tab the new content comes from the right; back from the left; mirrored in Hebrew); `the_tab_panel_still_has_its_name`. **Step 2–5:** as Task 1; commit "Tabs slide".

### Task 3: Gallery, catalogue, skill

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (the Window page's work area is a `Pages` keyed by the chosen sidebar row, ordered by the row's place; each place its own content), the catalogue and its test (`Pages`; `NOT_PIECES`: `Going`, `PagesLook`), the skill (one rule: change what a page shows with `Pages`, a tab's content with `Tabs`; never swap content by hand), `docs/component-looks.md`, README
- [ ] **Step 1:** the gallery and check suites pass. **Step 2:** commit "Pages in the gallery"; README line.
