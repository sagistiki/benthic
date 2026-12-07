# Phase 2e: the window frame (Unified)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The window frame Sagi picked (row 56, Unified): no title strip; the page's toolbar is the title bar. The Mac's buttons stay at the left in any language; Windows' (minimise, maximise, close) stand at the window's far edge, mirrored to the left in a right-to-left app. The window is dragged by its bar, maximised by a double click on it, and resized from its edges.

**Architecture:** A new module `photophore::window` holds the platform parts: the viewport settings (`unified`), the drag area, the caption buttons, the room the Mac's buttons take, and resize edges for windows without the system's frame. The `Toolbar` and the `Sidebar` take `.title_bar(true)`: whichever of them stands at a corner of the window makes room for that corner's buttons and drags the window. The platform is `ctx.os()`, so tests can show either.

**Tech Stack:** Rust 1.95, egui/eframe 0.38, egui_kittest 0.38. Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-2-app-structure-design.md` ("מסגרת חלון": no system frame; drag by `StartDrag`, double click maximises, resize from the edges by `BeginResize`, the window's buttons where the system has them; on macOS the lights stay at the left in Hebrew too); row 56; the board `crates/photophore-gallery/tests/options_2.rs` `frame_options` option 2.

## Global Constraints

- egui/eframe 0.38, no fork, no new dependency. The Mac keeps its own (native) buttons: the kit only leaves room for them; it draws Windows/Linux caption buttons itself.
- Numbers: the Mac's lights take 78 from the window's left (their 12-point circles at 17, 37, 57, then 15 of air); caption buttons 46 wide each, the bar's full height, 138 in all, at the far edge; the Mac's sidebar under the lights starts its content one page-bar height (52) down.
- Every caption button named ("Minimize", "Maximize"/"Restore", "Close" unless the app names them); hit areas ≥ 24; both directions; night and day.
- Commits as before; nothing pushed.

## Review Focus

1. Hebrew on a Mac: the lights stay at the left; the bar that touches the window's top-left makes room for them, whichever piece it is (Task 2 `mac_lights_stay_left_in_hebrew`).
2. Hebrew on Windows: the caption buttons stand at the left, close first from the edge (Task 1 `captions_mirror_in_hebrew`).
3. A press on a tool inside the title bar works as a tool, not a drag (Task 2 `tools_in_the_title_bar_still_click`).
4. A double click on the empty bar maximises, and again restores (Task 1 `a_double_click_maximises_and_restores`).
5. On a Mac the kit draws no caption buttons and adds no resize edges (Task 1 `the_mac_keeps_its_own`).

---

### Task 1: The window module

**Files:**
- Create: `crates/photophore/src/window.rs`, `pub mod window` in `lib.rs`
- Test: `crates/photophore/tests/window_frame.rs`, snapshots `captions_day.png`, `captions_night_rtl.png`

**Interfaces:**
- Produces:
  - `pub fn unified(viewport: egui::ViewportBuilder) -> egui::ViewportBuilder` — on macOS (at build time): full-size content view, no title bar, no title; elsewhere: no decorations.
  - `pub fn drag_area(ui: &mut Ui, rect: Rect) -> Response` — behind what is drawn after it: a drag starts `ViewportCommand::StartDrag`; a double click sends `Maximized(!maximized)`.
  - `pub fn lights_room(ctx: &Context) -> f32` — 78 on a Mac, 0 elsewhere.
  - `pub struct Captions<'a>` with `Captions::new()`, `.labels(minimize, maximize, restore, close: &'a str)`, `.show(self, ui: &mut Ui, bar: Rect) -> Rect` — on a Mac nothing (returns `Rect::NOTHING`); elsewhere three 46-wide buttons the bar's height at its far edge (right; left in RTL, close nearest the edge), sending `Minimized(true)`, `Maximized(..)`, `Close`; returns where they stand. Their look (board option 2): minimise a 10-wide 1-point line, maximise a 10 × 10 1-point square (restore: two offset 8 × 8 squares), close the `close` icon 14, all in `text`; hover `mix(ground, text, 0.08)`, close's hover red `#e81123` with white ink.
  - `pub fn resize_edges(ctx: &Context)` — elsewhere than a Mac, a 5-point band on the window's edges and 10-point corners, with the resize cursors, sending `BeginResize(direction)` when dragged; nothing on a Mac, or while maximised.
- [ ] **Step 1: Failing tests**: `a_drag_starts_the_window_drag`; `a_double_click_maximises_and_restores` (RF 4, `viewport.maximized` fed through the harness input); `captions_send_their_commands` (names, 46 × bar height, Minimized/Maximized/Close); `captions_mirror_in_hebrew` (RF 2); `the_mac_keeps_its_own` (RF 5: no caption nodes, `lights_room` 78, no BeginResize); `an_edge_drag_resizes`; `captions_look_like_this` (Windows, day LTR and night RTL).
- [ ] **Step 2–5:** run (compile failure), implement, run, pictures (look, compare with `options/frame_*.png`), commit "Window frame".

### Task 2: The title bar in the toolbar and the sidebar

**Files:**
- Modify: `crates/photophore/src/navigation/toolbar.rs` (`.title_bar(bool)`), `crates/photophore/src/navigation/sidebar.rs` (`.title_bar(bool)`)
- Test: `crates/photophore/tests/navigation_title_bar.rs`, snapshots `title_bar_mac.png`, `title_bar_windows_rtl.png`

**Interfaces:**
- Consumes: Task 1's `drag_area`, `lights_room`, `Captions`.
- Produces: `Toolbar::title_bar(self, bool)`, `Sidebar::title_bar(self, bool)`. A title bar toolbar: the drag area behind its pieces; when its left edge is within the lights' room of the window's left on a Mac, its pieces start after it; when it reaches the window's far edge elsewhere, the caption buttons stand there and its pieces end before them. A title bar sidebar at the window's top-left on a Mac: its top 52 is a drag strip with room for the lights; its content starts under it.
- [ ] **Step 1: Failing tests**: `mac_lights_stay_left_in_hebrew` (RF 1: RTL, the page bar at the window's left gives its first piece room from 78; in LTR the sidebar at the left takes the lights and the bar does not); `windows_captions_end_the_bar` (the far edge of the bar holds three buttons; its last piece ends before them); `tools_in_the_title_bar_still_click` (RF 3); `the_empty_bar_drags`; `title_bar_looks_like_this` (screen C's top on a Mac in English and on Windows in Hebrew, against the board).
- [ ] **Step 2–5:** as Task 1; commit "Title bar".

### Task 3: The window example, gallery, catalogue, skill, check

**Files:**
- Create: `crates/photophore-gallery/examples/window.rs` (`cargo run -p photophore-gallery --example window`: screen C alone in a Unified window, `window::resize_edges` each frame)
- Modify: `crates/photophore-gallery/src/lib.rs` (the Window page builds its bars with `.title_bar(true)`; `pub fn window_screen(ui: &mut Ui, look: &Look)` for the example), `crates/photophore-gallery/tests/gallery.rs` (`the_unified_window_looks_like_this`: the example's screen at 1200 × 760 on a Mac in English and on Windows in Hebrew), `crates/photophore-check/tests/check.rs` (`title_bars_pass`: both platforms, both directions), the catalogue and its test (`Captions`; `NOT_PIECES`: `unified`, `drag_area`, `lights_room`, `resize_edges`), the skill (one rule: a desktop app's window is `window::unified` with its page bar `.title_bar(true)`; the kit leaves the Mac its own buttons), `docs/component-looks.md`, README.
- [ ] **Step 1:** `title_bars_pass` failing. **Step 2:** example, gallery, catalogue, skill, docs. **Step 3:** full suite, clippy, fmt; pictures refreshed after looking. **Step 4:** commit "Window example"; README line.
