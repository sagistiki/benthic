# Phase 3b: swiping between pages, dragging to reorder

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Two fingers on the trackpad pull a page back (and forward again) with the Follow move Sagi picked (row 61), and a list's rows are dragged into a new order with Lift (row 62), with the keyboard and screen readers too.

**Architecture:** `Pages::with_history(&mut page)` keeps a short history (back and ahead) in the container's memory. After drawing the page it reads the horizontal scroll that nothing under the pointer took (inner scroll areas take theirs first) and, while the fingers are down, draws the page under it (inert) and the page itself following them; letting go finishes the move on the spring or springs back. `Reorder` (`photophore::layout`) draws the app's rows as cards with a grip at the start, each row's place on a spring; the held row is drawn in a layer of its own above the list, scaled and with a shadow, following the pointer.

**Tech Stack:** Rust 1.95, egui 0.38 (`InputState::scroll_source`, `smooth_scroll_delta`, layer transforms), egui_kittest 0.38. Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-3-motion-design.md` (3b); rows 61–62 of `docs/design-decisions.md`; boards `crates/photophore-gallery/options/gesture_swipe_back.mp4`, `gesture_reorder.mp4` (their drawing: `crates/photophore-gallery/tests/options_3.rs`, option 1 of each).

## Global Constraints

- egui 0.38, no new dependency. Moves on `look.character.travel()`, lift on `touch()`; reduced motion turns every slide into a fade (springs are already short then).
- "Back" runs toward the reading end of the page: the page leaves to the right in English, to the left in Hebrew; the fingers move the same way (natural scrolling).
- Nothing holds up input: a swipe never takes a vertical scroll or a scroll an inner area can still use; the page under a swipe takes nothing (the 3a inert page).
- Follow (board option 1): the top page moves the whole width with the fingers; the page under it starts 30 back (against the way) and dimmed by black at 35%, both easing to nothing as it shows. Letting go past half the width, or a throw faster than 800 points a second the same way, finishes; otherwise it springs back.
- Lift (board option 1): the held row rises 4, grows 3%, its fill mixes 6% toward text, a shadow 6 below, 2 wider, black at 28%, radius 10; rows are 32 high cards (radius 8, fill surface mixed 3% toward text, 1-point line), 6 apart, grip icon 14 at 16 from the start, the row's content from 34.

## Review Focus

1. Fingers moving mostly up or down over a page never start a swipe, and a swipe once started never scrolls the page up or down (Task 2 `a_vertical_scroll_is_not_a_swipe`).
2. Momentum after the fingers lift moves nothing: neither the page nor a scroll area around it (Task 2 `momentum_after_letting_go_moves_nothing`).
3. An inner horizontal scroll area takes the scroll while it can still move, the swipe only after (Task 2 `an_inner_scroll_area_scrolls_first`).
4. The app changing the list during a drag (a row added or removed) neither panics nor loses the held row (Task 3 `the_list_changing_under_a_drag`).
5. Two equal rows in a list keep apart (Task 3 `equal_rows_keep_apart`).

---

### Task 1: a page's history

**Files:**
- Modify: `crates/photophore/src/motion/pages.rs`
- Test: `crates/photophore/tests/motion_pages.rs`

**Interfaces:**
- Produces: `Pages::with_history(current: &'a mut K) -> Pages<'a, K>`; `Pages::new` unchanged. With history the container keeps `back: Vec<K>` and `ahead: Vec<K>` (at most 16 each): the app going to the last page in `back` is a move back (it goes to `ahead`); to the last in `ahead`, forward; to any other page, forward, `ahead` cleared. Direction: `.going` wins, then `.order`, then history, then forward.
- [ ] **Step 1: Failing tests**: `going_to_the_previous_page_runs_back` (history, no order: page 0 → 1 → 0, the second move comes from the left in English); `a_new_page_clears_what_was_ahead`; `history_keeps_sixteen`.
- [ ] **Step 2–4:** run (compile failure), implement, run.
- [ ] **Step 5:** commit "Pages keep a history".

### Task 2: swiping back and forward (Follow)

**Files:**
- Modify: `crates/photophore/src/motion/pages.rs` (a `Swipe` in the kept state; Follow drawing; the old page drawn in the page's own layer in the order the move needs, no sublayer)
- Test: `crates/photophore/tests/motion_pages.rs`; snapshots `pages_swipe_night.png`, `pages_swipe_day_rtl.png`

**Interfaces:**
- Consumes: Task 1's history.
- Fingers down: `is_scrolling()` and `scroll_source()` is `Trackpad` or `Unknown`. A swipe starts on the first scroll of a gesture over the pages' rect whose leftover `x` is non-zero and at least 1.5 times `|y|`, toward a page there is (back or ahead); it then takes all of `x` (sets it to 0) until the fingers lift. The rest of a gesture that began vertical is never a swipe; momentum (`Momentum`) and wheels are never one.
- Follow, with `p` how far the top page is off (back: the leaving page, `p = q`; forward: the arriving page, `p = 1 − q`): top page at `way·w·p`, under page at `−way·30·(1 − p)` with a veil of black `0.35·(1 − p)` over it (`way` +1 in English, −1 in Hebrew). Reduced motion: no shift, no veil, cross-fade.
- Letting go: finish (the app's page is set, the history moves, the move goes on with Follow from where the fingers left it) or spring back to 0 (Follow, the page under drawn until it settles).
- [ ] **Step 1: Failing tests**: `two_fingers_pull_the_page_back` (fingers 120 to the right: the page is 120 right, the page under shows); `in_hebrew_back_is_to_the_left`; `letting_go_past_half_goes_back` (the app's page becomes the previous one, the move finishes, history: forward is possible); `letting_go_before_half_springs_back`; `a_quick_throw_goes_back`; `swiping_forward_again`; `a_vertical_scroll_is_not_a_swipe` (RF 1); `momentum_after_letting_go_moves_nothing` (RF 2); `an_inner_scroll_area_scrolls_first` (RF 3); `no_swipe_without_history_or_a_page_back`; `the_page_under_takes_nothing`; `reduced_motion_swipes_fade`; `pages_swipe_look_like_this` (mid-swipe, night English and day Hebrew).
- [ ] **Step 2–4:** run, implement, run; the 3a tests and snapshots unchanged.
- [ ] **Step 5:** commit "Swipe between pages".

### Task 3: dragging to reorder (Lift)

**Files:**
- Create: `crates/photophore/src/layout/reorder.rs`; `mod reorder; pub use reorder::Reorder;` in `layout/mod.rs`
- Test: `crates/photophore/tests/layout_reorder.rs`; snapshots `reorder_mid_night.png`, `reorder_mid_day_rtl.png`

**Interfaces:**
- Produces: `pub struct Reorder<'a, T>` (`T: Hash`) with `Reorder::new(items: &'a mut Vec<T>)`, `.whole_row(bool)` (drag by the whole row, default: by the grip), `.id_salt(impl Hash)`, `.show(self, ui, add: impl FnMut(&mut Ui, &T)) -> Response` (`changed()` when the order changed). Rows are told apart by their hash and, for equal ones, which of them they are.
- Each row's top is a spring (`travel`) toward its place in the order shown (while dragging: the held row put where its middle is); the held row follows the pointer (minus where it was taken), on a sublayer with a layer transform for the 3% (`TSTransform` about its centre); lift is a spring (`touch`). Letting go puts the row in its place in `items`; Escape puts it back where it was.
- [ ] **Step 1: Failing tests**: `dragging_a_row_down_reorders`; `the_others_slide_aside` (mid-drag, the passed row is between its old and new place); `the_held_row_rises` (rect larger by 3%, 4 up); `escape_puts_it_back`; `the_grip_is_at_the_start` (English and Hebrew); `whole_row_drags_from_anywhere`; `the_list_changing_under_a_drag` (RF 4); `equal_rows_keep_apart` (RF 5); `reorder_looks_like_this` (mid-drag).
- [ ] **Step 2–4:** run, implement, run.
- [ ] **Step 5:** commit "Reorder".

### Task 4: reorder with the keyboard, read aloud

**Files:**
- Modify: `crates/photophore/src/layout/reorder.rs`
- Test: `crates/photophore/tests/layout_reorder.rs`

**Interfaces:**
- Produces: `.announce(impl Fn(usize, usize) -> String + 'a)` (place, count; default "Moved to place {place} of {count}"), `.grip_label(impl Fn(&T) -> String + 'a)` (default "Move"). The grip takes focus (Tab, focus ring); Alt+Up and Alt+Down move its row one place (focus stays on it); the words are said through an `Alert` node for two seconds.
- [ ] **Step 1: Failing tests**: `alt_arrows_move_the_focused_row`; `the_move_is_read_aloud` (`Alert` "Moved to place 2 of 4", and the app's own words); `the_grip_has_a_name`.
- [ ] **Step 2–4:** run, implement, run.
- [ ] **Step 5:** commit "Reorder with the keyboard".

### Task 5: gallery, catalogue, skill

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (the Motion page: a page with history to swipe, and a cue list to reorder), catalogue + its test (`Reorder`; `Pages` mentions the swipe), skill (Reorder for lists the user orders; `with_history` where there is a way back), `docs/component-looks.md` (rows 61, 62), README.
- [ ] **Step 1:** gallery and check suites pass. **Step 2:** commit "Swipe and reorder in the gallery".
