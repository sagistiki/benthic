# Phase 2b: sidebar, toolbar, tabs, breadcrumbs, tree, and the whole window

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The pieces that hold an app together, each in the look Sagi chose (sidebar Plain, toolbar Floating, tabs Raised, breadcrumbs and tree as drawn on the people board), and a gallery page that builds the chosen whole window (screen C) from them.

**Architecture:** A new module `photophore::navigation` with `Sidebar`, `Toolbar` and `ToolButton`, `Tabs`, `Breadcrumbs`, `Tree`. Each is a `Piece` (and a `Widget` where it has a natural size), drawn with the numbers read from `../squircle-ui/src/{sidebar_board,toolbar_board,people_board,window_board}.rs`, starting from the reading side, and driven by the keyboard. The whole window is a gallery page, not a kit piece.

**Tech Stack:** Rust 1.95, egui 0.38, egui_kittest 0.38 (wgpu, snapshot). Builds with `CARGO_INCREMENTAL=0`.

**Spec:** `docs/superpowers/specs/2026-12-07-phase-2-app-structure-design.md` (approved 7.12): "סרגל צד", "סרגל כלים", "לשוניות", "פירורי לחם", "עץ", "עמוד חלון".

## Global Constraints

- egui 0.38, no fork; only crates.io dependencies; no new dependency.
- Draw only through egui's painter. Colours from the look's tokens; fixed colours as in phase 1.
- Everything starts from the reading side: in Hebrew the sidebar stands at the right with its line at its left, chevrons point the other way, the tree indents from the right.
- Gaps between pieces from the spacing scale (the check enforces it); a piece's inner measures are the board's.
- Names and roles for screen readers on every control; hit areas at least 24.
- The whole-window page shows nothing of phase 4 (inspector folding, colour swatches, avatars) and no stand-in shapes for them.
- Commits as in 2a; nothing pushed.

## Review Focus

1. A sidebar row whose label is longer than the sidebar: it is cut at its far end (the left in Hebrew), the count badge stays whole (Task 1, `a_long_row_label_is_cut_and_its_count_stays`).
2. Breadcrumbs with more steps than fit: the middle ones fold into "…", which opens a menu of them; the first and the last stay (Task 4, `crumbs_that_do_not_fit_fold_into_a_menu`).
3. A tree whose chosen or open nodes are removed by the app between frames: no panic, the choice is dropped (Task 5, `a_tree_whose_nodes_go_away_does_not_panic`).
4. Tabs whose chosen value is not among them (the app changed the list): nothing is shown as chosen and nothing panics (Task 3, `tabs_with_no_chosen_tab`).
5. The whole window at a narrow size (800 wide): no two controls overlap and the check stays clean (Task 6, `the_window_page_passes_at_800`).

---

### Task 1: Sidebar (Plain)

**Files:**
- Create: `crates/photophore/src/navigation/mod.rs`, `crates/photophore/src/navigation/sidebar.rs`
- Modify: `crates/photophore/src/lib.rs` (`pub mod navigation;`), `docs/component-looks.md` (a "Sidebar: Plain (rows 33, 37)" section)
- Test: `crates/photophore/tests/navigation_sidebar.rs`, snapshots `sidebar_night.png`, `sidebar_day_rtl.png`, `sidebar_rail_night.png`

**Interfaces:**
- Produces: `pub struct Sidebar<'a, T: PartialEq + Clone>` with `Sidebar::new(chosen: &'a mut T)`, `.app(icon: &'static str, name: &'a str)`, `.section(title: &'a str)`, `.row(value: T, icon: &'static str, label: &'a str)`, `.count(n: u32)` (on the last row), `.folded(&'a mut bool)` (the fold button toggles it; folded it is a rail), `.footer(piece: impl Piece + 'a)`; `impl Piece` (width 236, or 62 folded; the height given) and `.show(self, ui: &mut Ui) -> Response` (`changed()` when a row is chosen).

The look, from `sidebar_board.rs` (Plain) and `window_board.rs` (C): the page's own ground, a 1-point `line` at its edge toward the work. Padding 12 (folded 9). The app's mark 30 × 30, radius 9, in the accent with its icon 17 in `on_accent`; the name 15 Strong 10 after it; the fold button (icon `sidebar` 17 in `muted`) at the far end, a 30 × 30 quiet icon button. Then 16, sections: the title 11 Strong `muted` 8 in (folded: a 1-point line), 22 below it the rows; rows 36 high, 38 apart, radius 10.5; the icon 18 centred 19 in, the label 13.5 38 in (Strong when chosen). The chosen row is a raised piece (night `raised`, day white, the raised hairline, the tight shadow); the row under the pointer `mix(bg, text, 0.07)`. A count is a solid badge 19 high, `12 + 7 × digits` wide, 10 from the far end, fill `mix(bg, text, 0.78)`, the number 11 Strong in `bg`. 12 after each section. The footer stands 16 from the bottom. Folded: the icons alone, centred, with the label as a tooltip.

The behaviour: a click chooses a row; Up and Down move between rows while one has the focus; each row is a button with its label as its name and `selected` set on the chosen one.

- [ ] **Step 1: Failing tests**: `a_click_chooses_a_row` (`changed()`, the value); `the_arrows_move_between_rows`; `the_line_and_the_rows_start_from_the_reading_side` (RTL: the line at the sidebar's left edge, a row's icon right of its label); `folded_it_is_a_rail_with_tooltips` (width 62; a row has its label as its name); `a_long_row_label_is_cut_and_its_count_stays` (Review Focus 1: the label's record has `cut > 0`, the badge's number is recorded whole); `sidebar_looks_like_this` (snapshots against `../squircle-ui/renders/windows/C_night.png`'s column).
- [ ] **Step 2:** Run `CARGO_INCREMENTAL=0 cargo test -p photophore --test navigation_sidebar`. Expected: compile failure.
- [ ] **Step 3:** Implement; numbers into `component-looks.md`.
- [ ] **Step 4:** Run (with `UPDATE_SNAPSHOTS=1` once, look at the pictures, then without). Expected: all pass.
- [ ] **Step 5:** Commit "Sidebar: Plain".

### Task 2: Toolbar (Floating) and tool buttons

**Files:**
- Create: `crates/photophore/src/navigation/toolbar.rs`
- Test: `crates/photophore/tests/navigation_toolbar.rs`, snapshots `toolbar_night.png`, `toolbar_day_rtl.png`

**Interfaces:**
- Produces: `pub struct Toolbar<'a>` with `Toolbar::new()`, `.add(piece: impl Piece + 'a)`, `.height(f32)` (default 48), `.show(self, ui: &mut Ui, rect: Rect)` and `impl Piece` (as wide as its room, its height): a raised floating card, radius 16 (15 at height 46), lift 0.6, its pieces in a row 9 in from each end and centred on its middle line (from the reading side; `Spacer::grow()` pushes to the end). `pub struct ToolButton<'a>` with `ToolButton::new(icon: &'static str, label: &'a str)`, `.chosen(bool)`; a 30 × 30 cell on 32: the icon 18 in `muted`; under the pointer `mix(ground, text, 0.08)` and the icon in `text`; chosen `mix(ground, accent, 0.26 night / 0.16 day)` and the icon in the accent's text colour (night `mix(accent, white, 0.5)`, day `mix(accent, black, 0.2)`); radius 9. `pub struct ToolSeparator`: a 1-point `line` 20 high in an 8-wide slot.

- [ ] **Step 1: Failing tests**: `a_tool_button_is_a_named_button_with_its_state` (role Button, its label, `selected` when chosen; clicked); `pieces_start_from_the_reading_side` (RTL: the first piece is at the right); `a_toolbar_is_a_floating_card_of_its_height` (rect height 48, pieces centred on its middle line); `toolbar_looks_like_this` (the page bar: breadcrumbs placeholder text, undo, redo, share, Publish; and the tool bar: cursor chosen, text, shapes, bezier, a separator, eyedropper, ruler).
- [ ] **Step 2–5:** As Task 1; commit "Toolbar: Floating".

### Task 3: Tabs

**Files:**
- Create: `crates/photophore/src/navigation/tabs.rs`
- Modify: `crates/photophore/src/widgets/segmented.rs` (a crate-private role switch so segments can be `Role::Tab`)
- Test: `crates/photophore/tests/navigation_tabs.rs`

**Interfaces:**
- Produces: `pub struct Tabs<'a, T: PartialEq + Clone>` with `Tabs::new(current: &'a mut T)`, `.tab(value: T, label: &'a str)`, `.look(SegmentedLook)` (Raised by default; Block as the option), `.show(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &T)) -> Response`: the Segmented control as tabs (each segment `Role::Tab`, `selected` on the current), and under it, 16 apart, the content for the current value in a `Role::TabPanel` named by the current tab's label. Left and Right move between tabs (mirrored in Hebrew) while one has the focus.

- [ ] **Step 1: Failing tests**: `the_tabs_are_tabs_and_the_panel_follows` (roles; clicking the second shows its content); `the_arrows_move_between_tabs` (LTR Right → next; RTL Left → next); `tabs_with_no_chosen_tab` (Review Focus 4).
- [ ] **Step 2–5:** As Task 1; commit "Tabs".

### Task 4: Breadcrumbs

**Files:**
- Create: `crates/photophore/src/navigation/breadcrumbs.rs`
- Test: `crates/photophore/tests/navigation_breadcrumbs.rs`, snapshot `breadcrumbs_day_rtl.png`

**Interfaces:**
- Consumes: 2a's `Menu`, `MenuItem`, `dropdown`.
- Produces: `pub struct Breadcrumbs<'a>` with `Breadcrumbs::new(steps: &'a [&'a str])`; `impl Widget` and `impl Piece`; `.show(self, ui) -> Option<usize>` (the step clicked, never the last). The look, from `people_board.rs`: each step 13.5, the earlier ones Body `muted` and links (under the pointer: `text`), the last Strong `text` and not a link; between them a chevron 13 `muted` (`chevron-right`, `chevron-left` in Hebrew), 8 after a step and 18 for the chevron. When they do not fit the room, the middle steps fold into a "…" step that opens a menu of them; the first and the last always stay.

- [ ] **Step 1: Failing tests**: `a_click_returns_its_step` (and the last is not a link); `in_hebrew_they_run_from_the_right` (the first step's record is right of the second's); `crumbs_that_do_not_fit_fold_into_a_menu` (Review Focus 2: six steps in 220 points → "…" shown, a click on it opens a menu holding the hidden steps; picking one returns its index); `breadcrumbs_look_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Breadcrumbs".

### Task 5: Tree

**Files:**
- Create: `crates/photophore/src/navigation/tree.rs`
- Test: `crates/photophore/tests/navigation_tree.rs`, snapshots `tree_night.png`, `tree_day_rtl.png`

**Interfaces:**
- Produces: `pub struct TreeNode` with `TreeNode::new(id: impl Into<String>, icon: &'static str, label: impl Into<String>)`, `.child(TreeNode)`, `.open_icon(&'static str)` (e.g. `folder-open` while open); `pub struct TreeState { pub chosen: Option<String>, pub open: BTreeSet<String> }` (Default); `pub struct Tree<'a>` with `Tree::new(state: &'a mut TreeState, roots: &'a [TreeNode])`, `impl Piece` (as wide as its room, rows × 34 high) and `impl Widget`; the response is `changed()` when the choice changes.

The look, from `people_board.rs`: rows 32 high, 34 apart, radius 9.6, indent 18 a level from the reading side, the chevron 12 `muted` at 10 + 5 in (`chevron-down` open, `chevron-right` closed, `chevron-left` closed in Hebrew), the icon 16 at 24 in (`text` when chosen, else `muted`), the label 13.5 at 38 in (Strong when chosen). The chosen row `raised` by night, `mix(surface, bg, 0.6)` by day; under the pointer `mix(surface, text, 0.07)`. It stands on whatever surface it is put on (the board shows it in a raised card).

The behaviour: a click on the chevron opens or closes; a click on a row chooses it; Up and Down move; the reading-end arrow opens a closed node or moves to its first child, the other closes an open node or moves to its parent; Enter chooses. Rows are `Role::TreeItem` with `expanded` set for nodes with children, `selected` on the chosen.

- [ ] **Step 1: Failing tests**: `a_chevron_opens_and_a_row_chooses`; `the_keyboard_walks_the_tree` (Down, Right opens, Right into the child, Left to the parent, Left closes); `in_hebrew_it_indents_from_the_right` (a child's icon left of its parent's); `a_tree_whose_nodes_go_away_does_not_panic` (Review Focus 3); `tree_looks_like_this`.
- [ ] **Step 2–5:** As Task 1; commit "Tree".

### Task 6: The whole window, the catalogue, the skill, the check

**Files:**
- Modify: `crates/photophore-gallery/src/lib.rs` (a page "Window": screen C from the kit: the Sidebar with Library and Tools sections and counts, the work area with three surfaces and one chosen (accent edge as on the board), a Toolbar page bar (Breadcrumbs, undo, redo, share, Publish) and a Toolbar tool bar (cursor, text, shapes, bezier, separator, eyedropper, ruler) floating over it, and a right column of plain sections (titles, two number placeholders as `Text` values, the Slider, two Toggles, the Segmented) with a fine line at its edge; in Hebrew all mirrored), `crates/photophore-gallery/tests/{check,gallery}.rs` (add `Page::Window`), `crates/photophore/src/catalogue.rs` + `crates/photophore/tests/catalogue.rs` (entries `Sidebar`, `Toolbar`, `ToolButton`, `Tabs`, `Breadcrumbs`, `Tree`; module `navigation`; `NOT_PIECES`: `ToolSeparator`, `TreeNode`, `TreeState`), `skills/photophore/SKILL.md` (a rule: an app's frame is `Sidebar` + `Toolbar` over the work; tabs switch views of one thing, the sidebar moves between things), regenerated `components.md`.
- Test: the gallery check includes the Window page; `crates/photophore-gallery/tests/check.rs` gains `the_window_page_passes_at_800` (Review Focus 5).

- [ ] **Step 1:** Write `the_window_page_passes_at_800`; run; expected failure (no page).
- [ ] **Step 2:** The page, catalogue, skill; regenerate the list.
- [ ] **Step 3:** Run `CARGO_INCREMENTAL=0 cargo test --workspace`, clippy `-D warnings`, `cargo fmt --all --check`. Refresh only the gallery pictures that change for the new tab, after looking at them. Expected: all pass.
- [ ] **Step 4:** Commit "The whole window"; README status line for 2b.
