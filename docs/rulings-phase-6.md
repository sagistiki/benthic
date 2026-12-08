# Phase 6: rulings and deferred findings

The node graph (`photophore::graph`, Band, row 43), built in a session of its own (branch `graph-6`) and merged 8.12. Design `docs/superpowers/specs/2026-12-08-phase-6-node-graph-design.md`, plan `docs/superpowers/plans/2026-12-08-phase-6-node-graph.md`.

## Rulings (each with what it costs if wrong)

- Design: Ruling: the app keeps the graph; the graph asks with `Change` (moved, connect, disconnect, delete) — the app writes a few lines to make them; in return undo and loop checks are its own.
- Design: Ruling: no new looks: every state the board did not draw is built from its words (the chosen wire is its lit wire; no mark on fitting ports while pulling; everything scales with the zoom, words and dashes too) — if Sagi wants another, an options board and one colour or condition.
- Design: Ruling: wires are not coloured by kind (the brief said so; the board draws them grey, the kind shows at the ports) — one colour function and an options board.
- Design: Ruling: a port is lit when a wire joins it; the board's "Colour" output is lit without one, the other seven of eight follow the rule — one condition.
- Design: Ruling: no box selection, no snapping to the grid, no groups, notes, mini-map or undo — each an addition later; box selection needs a look first.
- Task 2: Ruling: in Hebrew the whole graph turns over: positions are measured from the reading start, inputs on the right, wires flowing left — an app whose graph means left and right in space would need a way to hold it Ltr (one setting).
- Task 2: Ruling: a node's width is at least the board's 122 and grows to its words; no word is cut inside a node — very long names make wide nodes.
- Task 2: Ruling: a port is hit in 24 points at zoom 1 and under (24 × zoom above), as every control of the kit — ports close together share their hit area's edges.
- Task 3: Ruling: a drag of nodes is measured from where the press was (egui's drag starts a few points later) — none.
- Task 3: Ruling: Shift and Cmd both add or let go of one node or wire — none.
- Task 4: Ruling: from a joined input the wire is lifted and carried; Escape puts it back with no change asked; dropped on nothing, it is disconnected — someone who wanted a second wire out of an input's source pulls from the output instead.
- Task 4: Ruling: a click on a port starts a wire as well (and a second click on a port that fits joins them): the same path as Enter from the keyboard — a stray click on a port leaves a wire following the pointer until Escape or a click on the canvas.
- Task 4: Ruling: a one-wire input that gets a new wire asks to disconnect the old one first (`Disconnect` then `Connect`) — none.
- Task 5: Ruling: the zoom keys are `=`/`+`, `-` and `0` with the graph focused (Cmd with them is egui's own zoom of the whole interface) — none.
- Task 5: Ruling: a zoom from the keys glides on SMOOTH (no bounce: a view should not overshoot), short with reduced motion; a pinch and the hand follow at once, always — one constant.
- Task 6: Ruling: nodes are drawn, hit and gone through with Tab in the app's order; a chosen node is not lifted to the top (Tab's order must hold still while choosing) — a dragged node passes under later ones; the app can put the chosen last.
- Task 6: Ruling: a node the keyboard comes to is chosen alone, and its chosen ring is the focus mark; ports get the kit's focus ring — none.
- Task 6: Ruling: arrows move the chosen by the screen, 4 points, with Shift one dot (22) — none.
- Task 8: Ruling: a mouse press on a port gives the focus to the graph, not the port, so no ring shows there (the board shows none while pulling) — none.
- Review: Ruling: Delete or Backspace on a focused port disconnects its wires (the keyboard's way to take a wire away; wires themselves take no focus) — a wire cannot be chosen from the keyboard, only cut at a port.
- Review: Ruling: a pull ends when another widget takes the focus or a press lands outside the graph (egui takes the focus from the canvas when a port is pressed, so losing the focus alone cannot end it) — a pull whose focus egui cleared without a press stays until Escape or a click, but no longer eats Escape.
- Review: Ruling: Escape belongs to the graph only while there is something to let go of (a pull, something chosen); otherwise it goes on to egui and lets the focus go — none.

### Fixed after the review

- Critical: hidden nodes and ports outside the graph took clicks (egui's hit area is the Ui's clip): the graph's Ui is clipped to its rect (`a_node_out_of_the_graph_takes_no_click`).
- Important: Escape was swallowed while the graph had the focus with nothing to clear, and while a stray pull was open anywhere (`escape_with_nothing_to_let_go_is_not_kept`, `a_pull_ends_when_the_focus_leaves_the_graph`).
- Important: Shift+Tab did not choose the node it reached (egui hands the focus over a frame later) (`shift_tab_chooses_the_node_it_comes_to`).
- Important: the band was 34 high, not the board's 30 (snapshots re-recorded and checked against `nodes/2_night.png`, `2_day.png`).
- Important: ports were read beside their node, not in it, and wires had no keyboard path (`ports_are_read_inside_their_node`, `delete_on_a_port_takes_its_wires`).
- Minors fixed too: a pull from a node or wire that went away ends (`a_pull_from_a_node_that_went_away_ends`); Enter or Space on the focused canvas no longer lets the choice go (`space_on_the_canvas_keeps_the_choice`).

## Deferred minors

- A pull begun from the keyboard follows the mouse while the pointer rests over the graph (it should end at the focused port).
- The arrows, Delete and Backspace are taken while the graph has the focus even with nothing chosen (a parent scroll area loses the arrows); `consume_key(NONE, ..)` also takes their Alt variants.
- A pinch's zoom is read but not used up, so a zoomable parent zooms too.
- A pinch during a drag of the canvas jumps back (the pan is measured from the press).
- A running key glide overrides a view the app sets meanwhile (a "fit" button).
- Hundreds of nodes: ports and nodes are found by scanning; nodes off the screen are laid out, hit and painted. An id-to-index map and skipping what is off the screen.
- Two nodes with one `NodeId` clash in egui's ids; a `debug_assert` or a line in the docs.
- `the_mouse_on_a_port_leaves_no_focus_ring` checks who has the focus, not what is painted (the snapshot shows it).
- A wire cannot be chosen from the keyboard (only cut at a port); wires are not in AccessKit.
- egui puts an unnamed container between a node and its ports in AccessKit (screen readers usually skip it).
