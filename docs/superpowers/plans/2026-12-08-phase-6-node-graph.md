# Phase 6: the node graph (Band) — build plan

Design: `docs/superpowers/specs/2026-12-08-phase-6-node-graph-design.md`. Board: `../squircle-ui/src/node_board.rs`, sheet `../squircle-ui/renders/nodes/`. Branch `graph-6` in `.superpowers/worktrees/graph-6`. Run inline, task by task, test first (each test seen failing).

Build with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. Single test files while working (`cargo test -p photophore --test graph_*` and `--lib graph`), the workspace once at the end. `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` before each commit.

Files: `crates/photophore/src/graph/{mod.rs, geometry.rs, draw.rs}`, `pub mod graph;` in `lib.rs`; tests `crates/photophore/tests/graph_*.rs`; snapshots in `tests/snapshots/`. Shared files (catalogue, gallery, skill, looks, README, CHANGELOG, decisions, Cargo.toml) are not touched: `docs/handoff/graph-6.md` carries what goes into them.

## Task 1: geometry
- `wire_points(from, to, rtl) -> Vec<Pos2>`: the board's cubic (pull = max(|dx|/2, 36)·zoom, leaving toward the reading end), 64 steps.
- `dashes(points, dash, gap) -> Vec<Vec<Pos2>>`: pieces measured along the polyline.
- `fits(a, b)` for two ports: output to input, other node, same kind or an empty kind.
- `near_polyline(points, p)`: the distance for choosing a wire.
- Tests (unit): every dash but the last is 6 long along the wire and the gaps are 5; the curve leaves and arrives level; fitting rules; distance.

## Task 2: the graph drawn (Band) and read
- `Node`, `Port`, `Wire`, `End`, `View`, `Chosen`, `Change`, `Graph`, `GraphResponse`.
- Layout from the board: width ≥ 122 (grows to the title and the widest row), head 34, rows 24, ports on the edges at head + 16 + 24·k, height head + 24·rows + 8; mirrored in Hebrew.
- Drawing: canvas and dots, wires under the nodes, nodes (surface lift 0.3 radius 14, band, hairline, chosen ring, icon, title, rows, ports), chosen nodes last.
- AccessKit: the graph a group named by the app, nodes by title (selected), ports as buttons by name.
- Tests: rects and port places as on the board; Hebrew mirrored; names; a lit port has a wire.

## Task 3: choosing, dragging, deleting
- Click chooses alone; Shift/Cmd toggles; empty canvas lets go; a click near a wire chooses it.
- Dragging a node moves every chosen node (`Change::Moved`, in graph points, x from the reading start).
- Delete/Backspace: `Change::Delete { nodes, wires }` with every wire touching a deleted node.

## Task 4: pulling wires
- From an output (or an empty input): the even dashes to the pointer, the end snapping to a fitting port within 18 points; release on it: `Connect` (and `Disconnect` of what a one-wire input held).
- From a connected input: the wire is lifted; dropped elsewhere fitting: `Disconnect` + `Connect`; on nothing: `Disconnect`; Escape: nothing.

## Task 5: moving about
- Dragging empty canvas pans; scrolling pans; pinch (`zoom_delta`) zooms about the pointer, clamped 0.3 to 3.
- Keys `=`, `-`, `0` with the graph focused: zoom about the middle on the travel spring (the kit's short glide with reduced motion).
- Tests: the point under the pointer stays under it; clamping; the glide settles quickly with reduced motion and not in one frame without.

## Task 6: the keyboard
- Nodes and ports take the focus in Tab order; a focused node is chosen alone; arrows move the chosen (4, Shift 22), by the screen in Hebrew; Enter/Space on a port starts a wire, Enter on a fitting port connects, Escape cancels; Cmd+A chooses all.

## Task 7: words that read
- Every word on a node at 4.5:1 or more in each of the 11 palette colours, night and day (from `photophore::record`); deepen the quiet ink where needed (as the table does).

## Task 8: snapshots
- `graph_band_night` (English), `graph_band_day_rtl` (Hebrew), `graph_pulling_night` (a wire being pulled from Tempo); at 2×, `.wgpu()`. Look at each against `nodes/2_night.png` and `2_day.png`; fix until they match.

## Task 9: handoff and review
- `docs/handoff/graph-6.md`: catalogue entries, NOT_PIECES helpers, the skill rule, the looks section, gallery "Graph" page code, rulings with costs, deferred minors.
- One fresh reviewer (Opus) over `git diff main...HEAD`; fix Critical and Important test-first.
