# Handoff: the node graph (branch `graph-6`)

For the main session to merge into the shared files this branch did not touch. Design: `docs/superpowers/specs/2026-12-08-phase-6-node-graph-design.md`; plan: `docs/superpowers/plans/2026-12-08-phase-6-node-graph.md`. The module is `photophore::graph` (`crates/photophore/src/graph/`); tests are `crates/photophore/tests/graph.rs` and the unit tests in `graph/geometry.rs`; snapshots `graph_band_night.png`, `graph_band_day_rtl.png`, `graph_pulling_night.png`.

## `crates/photophore/src/catalogue.rs`

One entry, after `Table` (and `"graph"` in the modules list of `components_markdown`, after `"data"`):

```rust
    e(
        "Graph",
        "graph",
        "A node graph (Band): nodes the app describes, as raised cards with their title on a band of their kind's colour and a row for each port; wires between ports of one kind; a canvas that pans and pinches. The graph asks for changes (moved, connect, disconnect, delete) and the app makes them",
        "let out = photophore::graph::Graph::new(\"patch\").view(&mut graph_view).chosen(&mut graph_chosen).show(ui, &nodes, &wires);",
    ),
```

## `crates/photophore/tests/catalogue.rs`

- Add `"graph"` to the modules of `every_component_is_in_the_catalogue`.
- `NOT_PIECES` (raise the array's length by 9), under a `// graph` line: `"Change"`, `"Chosen"`, `"End"`, `"GraphResponse"`, `"Node"`, `"NodeId"`, `"Port"`, `"View"`, `"Wire"`.
- In `examples(..)` (full paths, because `examples` has an `enum View` of its own):

```rust
    {
        let nodes = [photophore::graph::Node::new(1, "Beat").icon("pulse").output(photophore::graph::Port::new("Tempo", "number"))];
        let wires: Vec<photophore::graph::Wire> = Vec::new();
        let (mut graph_view, mut graph_chosen) = (photophore::graph::View::default(), photophore::graph::Chosen::default());
        let out = photophore::graph::Graph::new("patch").view(&mut graph_view).chosen(&mut graph_chosen).show(ui, &nodes, &wires);
    }
```

(Built and run in a throwaway test on this branch, then removed.)

## `skills/photophore/SKILL.md`, a rule after **Data**

- **A node graph** (`photophore::graph`): where the user joins things (a sound to a beat to a colour), a `Graph` of `Node`s (Band) with `Port`s of a kind (`Port::new("Tempo", "number")`; an empty kind takes any; `.many()` for an input of many wires). The app keeps the nodes and wires and makes every `Change` the graph asks for (`Moved`, `Connect`, `Disconnect`, `Delete`), so its own undo sees them and it can refuse a join (a loop); keep the view and what is chosen with `.view(&mut view)` and `.chosen(&mut chosen)` to restore them. Name it with `.name(..)` in the app's language. Nodes are drawn and gone through with Tab in the app's order: put the chosen last to draw them on top. Never draw nodes or wires by hand.

## `docs/component-looks.md`, a section

```markdown
## Node graph: Band (row 43)

Read from `../squircle-ui/src/node_board.rs`. Every size is in the graph's points and scales with the zoom (0.3 to 3).

- Canvas: `mix(bg, black, 0.04 day / 0.25 night)`; dots of radius 1 in `mix(line, muted, 0.2)`, 22 apart from (14, 14), moving with the view (every other one where they would be closer than 8 on the screen).
- Node: a surface (Role::Surface, lift 0.3, radius 14), width at least 122 (grows to the title and the widest row: 13 + in + 16 + out + 13), height 34 + 24 per row + 8.
- Band: the card's outline in `mix(surface, kind, 0.26 day / 0.36 night)`, cut straight at 30 (the board covers the card from 4 above the rows); the surface's hairline over it.
- Icon 15 at 18 from the start, its middle at 17 (the middle of the 34 above the rows), in the kind's ink (`mix(kind, black, 0.35)` by day, `mix(kind, white, 0.3)` by night); title 12.5 weight 620 at 32 (13 without an icon), text colour.
- Rows: a port's name 11.5 weight 400 at 13 from its side, in muted (deepened toward the text where under 4.5:1), the first row's middle 16 under the band, then every 24.
- Port: on the card's edge (inputs at the reading start); a circle of 6 in the card's fill, a ring of 4.6 at 1.6 wide; joined: the ring in the kind's ink and a dot of 2.2; empty: the ring in `mix(line, muted, 0.7)`. Hit in 24.
- Wire: a cubic leaving toward the reading end, pull max(|dx|/2, 36), 64 steps; quiet `mix(line, muted, 0.75)` 2.0; chosen: the ring colour 2.4.
- Pulled wire: quiet, 2.0, dashes 6 with gaps 5 measured along the wire, round ends; its end snaps to a port of its kind within 18.
- Chosen node: a ring of 2.0 at 2.5 outside, radius 16.5, `accent` by day, `mix(accent, white, 0.3)` by night. The focus: the kit's ring round a port, or round a node that is not chosen.
```

## Gallery: a "Graph" page

`Page::Graph` (after `Data`), `(Page::Graph, "Graph")` in the bar, `Page::Graph => graph_page(&mut page, &look),` in the match, and this function (built and run on this branch in a throwaway test):

```rust
/// The node graph (Band, row 43): the board's patch, which the page keeps and changes as the
/// graph asks.
fn graph_page(ui: &mut Ui, look: &Look) {
    use photophore::graph::{Change, Chosen, End, Graph, Node, Port, View, Wire};
    let _ = look;
    #[derive(Clone)]
    struct Kept {
        at: Vec<(u64, egui::Pos2)>,
        wires: Vec<Wire>,
        view: View,
        chosen: Chosen,
    }
    let kept_id = Id::unique("gallery-graph");
    let mut kept: Kept = ui.ctx().data(|d| d.get_temp(kept_id)).unwrap_or_else(|| Kept {
        at: vec![
            (1, pos2(24.0, 40.0)),
            (2, pos2(24.0, 300.0)),
            (3, pos2(168.0, 110.0)),
            (4, pos2(312.0, 200.0)),
        ],
        wires: vec![
            Wire::new(End::new(1, 0), End::new(3, 0)),
            Wire::new(End::new(3, 0), End::new(4, 0)),
            Wire::new(End::new(2, 0), End::new(4, 1)),
        ],
        view: View::default(),
        chosen: Chosen {
            nodes: vec![4],
            wires: Vec::new(),
        },
    });
    let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    // What each node is; where it is, the page keeps.
    let describe = |id: u64| -> Option<Node<'static>> {
        Some(match id {
            1 => Node::new(1, "Audio in")
                .icon("mic")
                .colour(rgb(0x60d394))
                .output(Port::new("Sound", "audio")),
            2 => Node::new(2, "Slow wave")
                .icon("sine")
                .colour(rgb(0xffd97d))
                .output(Port::new("Value", "number")),
            3 => Node::new(3, "Beat")
                .icon("pulse")
                .colour(rgb(0xee6055))
                .input(Port::new("Sound", "audio"))
                .output(Port::new("Beat", "pulse"))
                .output(Port::new("Tempo", "number")),
            4 => Node::new(4, "Colour")
                .icon("colours")
                .colour(rgb(0x8e7dbe))
                .input(Port::new("Beat", "pulse"))
                .input(Port::new("Shift", "number"))
                .output(Port::new("Colour", "colour")),
            _ => return None,
        })
    };
    let nodes: Vec<Node<'static>> = kept
        .at
        .iter()
        .filter_map(|(id, at)| Some(describe(*id)?.at(*at)))
        .collect();
    let out = Graph::new("gallery-graph")
        .name("Patch")
        .view(&mut kept.view)
        .chosen(&mut kept.chosen)
        .show(ui, &nodes, &kept.wires);
    // The page is the app here: it makes what the graph asks for.
    for change in out.changes {
        match change {
            Change::Moved { node, to } => {
                if let Some((_, p)) = kept.at.iter_mut().find(|(n, _)| *n == node) {
                    *p = to;
                }
            }
            Change::Connect(w) => kept.wires.push(w),
            Change::Disconnect(w) => kept.wires.retain(|x| *x != w),
            Change::Delete { nodes, wires } => {
                kept.at.retain(|(n, _)| !nodes.contains(n));
                kept.wires.retain(|w| !wires.contains(w));
            }
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(kept_id, kept));
}
```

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
