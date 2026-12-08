//! The node graph (row 43): Band nodes on a dotted canvas, wires between their ports.

use egui::accesskit::Role;
use egui::{Color32, Pos2, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photophore::graph::{Change, Chosen, End, Graph, GraphResponse, Node, Port, View, Wire};
use photophore::theme::{Direction, Theme};

/// Where the graph is in the window.
const AREA: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(480.0, 440.0),
};

/// A node as the app keeps it.
#[derive(Clone)]
struct N {
    id: u64,
    title: &'static str,
    icon: &'static str,
    colour: u32,
    at: Pos2,
    ins: Vec<(&'static str, &'static str)>,
    outs: Vec<(&'static str, &'static str)>,
}

/// The app: its nodes and wires, the view and what is chosen, and what the graph asked for.
struct S {
    nodes: Vec<N>,
    wires: Vec<Wire>,
    view: View,
    chosen: Chosen,
    changes: Vec<Change>,
    out: Option<GraphResponse>,
    /// The app does what the graph asks.
    apply: bool,
}

fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// The board's four nodes: sound comes in and a beat is found in it; the beat and a slow wave
/// make a colour.
fn board() -> Vec<N> {
    vec![
        N {
            id: 1,
            title: "Audio in",
            icon: "mic",
            colour: 0x60d394,
            at: pos2(24.0, 40.0),
            ins: vec![],
            outs: vec![("Sound", "audio")],
        },
        N {
            id: 2,
            title: "Slow wave",
            icon: "sine",
            colour: 0xffd97d,
            at: pos2(24.0, 300.0),
            ins: vec![],
            outs: vec![("Value", "number")],
        },
        N {
            id: 3,
            title: "Beat",
            icon: "pulse",
            colour: 0xee6055,
            at: pos2(168.0, 110.0),
            ins: vec![("Sound", "audio")],
            outs: vec![("Beat", "pulse"), ("Tempo", "number")],
        },
        N {
            id: 4,
            title: "Colour",
            icon: "colours",
            colour: 0x8e7dbe,
            at: pos2(312.0, 200.0),
            ins: vec![("Beat", "pulse"), ("Shift", "number")],
            outs: vec![("Colour", "colour")],
        },
    ]
}

fn wire(a: u64, out: usize, b: u64, input: usize) -> Wire {
    Wire::new(End::new(a, out), End::new(b, input))
}

fn board_wires() -> Vec<Wire> {
    vec![wire(1, 0, 3, 0), wire(3, 0, 4, 0), wire(2, 0, 4, 1)]
}

fn nodes_of(s: &S) -> Vec<Node<'static>> {
    s.nodes
        .iter()
        .map(|n| {
            let mut node = Node::new(n.id, n.title)
                .icon(n.icon)
                .colour(rgb(n.colour))
                .at(n.at);
            for (name, kind) in &n.ins {
                // (The test app's own mark: a kind ending in '*' takes many wires.)
                node = node.input(match kind.strip_suffix('*') {
                    Some(kind) => Port::new(name, kind).many(),
                    None => Port::new(name, kind),
                });
            }
            for (name, kind) in &n.outs {
                node = node.output(Port::new(name, kind));
            }
            node
        })
        .collect()
}

/// What the app does with what the graph asks for.
fn apply(s: &mut S, changes: &[Change]) {
    for change in changes {
        match change {
            Change::Moved { node, to } => {
                if let Some(n) = s.nodes.iter_mut().find(|n| n.id == *node) {
                    n.at = *to;
                }
            }
            Change::Connect(w) => s.wires.push(*w),
            Change::Disconnect(w) => s.wires.retain(|x| x != w),
            Change::Delete { nodes, wires } => {
                s.nodes.retain(|n| !nodes.contains(&n.id));
                s.wires.retain(|w| !wires.contains(w));
            }
        }
    }
}

fn graph_with(theme: Theme, nodes: Vec<N>) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(480.0, 440.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
                let nodes = nodes_of(s);
                let out = Graph::new("patch")
                    .name("Patch")
                    .view(&mut s.view)
                    .chosen(&mut s.chosen)
                    .show(&mut child, &nodes, &s.wires);
                s.changes.extend(out.changes.iter().cloned());
                if s.apply {
                    apply(s, &out.changes);
                }
                s.out = Some(out);
            },
            S {
                nodes,
                wires: board_wires(),
                view: View::default(),
                chosen: Chosen::default(),
                changes: Vec::new(),
                out: None,
                apply: true,
            },
        )
}

fn graph(theme: Theme) -> Harness<'static, S> {
    graph_with(theme, board())
}

fn out<'h>(h: &'h Harness<'_, S>) -> &'h GraphResponse {
    h.state().out.as_ref().unwrap()
}

/// Where the words `text` were painted in the last frame (a title before a port's name).
fn words(h: &mut Harness<'_, S>, text: &str) -> photophore::record::TextRecord {
    photophore::record::start(&h.ctx);
    h.step();
    let all = photophore::record::take(&h.ctx);
    photophore::record::stop(&h.ctx);
    let mut all: Vec<_> = all.into_iter().filter(|r| r.text == text).collect();
    all.sort_by_key(|r| !r.strong);
    all.into_iter()
        .next()
        .unwrap_or_else(|| panic!("no words {text:?}"))
}

fn near(a: Pos2, b: Pos2) -> bool {
    a.distance(b) < 0.75
}

// ---- Laid out and read as on the board ----

#[test]
fn nodes_are_laid_out_as_on_the_board() {
    let mut h = graph(Theme::default());
    h.run();
    let beat = out(&h).rect_of(3).unwrap();
    assert_eq!(
        beat,
        Rect::from_min_size(pos2(168.0, 110.0), vec2(122.0, 90.0))
    );
    // A row of 24 for each port, the first 16 under the band of 34.
    let sound = out(&h).input_at(End::new(3, 0)).unwrap();
    let tempo = out(&h).output_at(End::new(3, 1)).unwrap();
    assert!(near(sound, pos2(168.0, 160.0)), "{sound:?}");
    assert!(near(tempo, pos2(290.0, 184.0)), "{tempo:?}");
    // A node with one row.
    let audio = out(&h).rect_of(1).unwrap();
    assert_eq!(audio.size(), vec2(122.0, 66.0));
}

#[test]
fn a_long_title_widens_its_node() {
    let mut nodes = board();
    nodes[2].title = "Beat and onset finder";
    let mut h = graph_with(Theme::default(), nodes);
    h.run();
    let beat = out(&h).rect_of(3).unwrap();
    let title = words(&mut h, "Beat and onset finder").rect;
    assert!(beat.width() > 122.0, "{beat:?}");
    assert!(
        title.right() <= beat.right() - 10.0,
        "{title:?} in {beat:?}"
    );
}

#[test]
fn in_hebrew_the_graph_turns_over() {
    let mut h = graph(Theme::default().direction(Direction::Rtl));
    h.run();
    let beat = out(&h).rect_of(3).unwrap();
    assert_eq!(
        beat,
        Rect::from_min_size(pos2(480.0 - 168.0 - 122.0, 110.0), vec2(122.0, 90.0))
    );
    // Inputs at the reading start (the right), outputs at the left.
    let sound = out(&h).input_at(End::new(3, 0)).unwrap();
    let tempo = out(&h).output_at(End::new(3, 1)).unwrap();
    assert!(near(sound, pos2(beat.right(), 160.0)), "{sound:?}");
    assert!(near(tempo, pos2(beat.left(), 184.0)), "{tempo:?}");
    // The title from the right.
    let title = words(&mut h, "Beat").rect;
    assert!(
        (title.right() - (beat.right() - 32.0)).abs() < 1.0,
        "{title:?} in {beat:?}"
    );
}

#[test]
fn nodes_and_ports_are_read_by_their_names() {
    let mut h = graph(Theme::default());
    h.state_mut().chosen.nodes = vec![4];
    h.run();
    assert!(h.query_by_role_and_label(Role::Group, "Patch").is_some());
    let colour = h.get_by_role_and_label(Role::Group, "Colour");
    assert_eq!(colour.accesskit_node().is_selected(), Some(true));
    let beat = h.get_by_role_and_label(Role::Group, "Beat");
    assert_eq!(beat.accesskit_node().is_selected(), Some(false));
    assert_eq!(
        h.query_all_by_role_and_label(Role::Button, "Sound").count(),
        2
    );
    assert_eq!(
        h.query_all_by_role_and_label(Role::Button, "Tempo").count(),
        1
    );
}

#[test]
fn a_port_is_hit_in_24_points() {
    let mut h = graph(Theme::default());
    h.run();
    let tempo = h.get_by_role_and_label(Role::Button, "Tempo").rect();
    assert!(tempo.width() >= 24.0 && tempo.height() >= 24.0, "{tempo:?}");
}

// ---- As on the board ----

use egui_kittest::SnapshotResults;
use photophore::theme::Mode;

fn snapshot_of(mode: Mode, direction: Direction) -> Harness<'static, S> {
    let theme = Theme::default().mode(mode).direction(direction);
    Harness::builder()
        .with_size(vec2(480.0, 440.0))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let nodes = nodes_of(s);
                let out = Graph::new("patch")
                    .view(&mut s.view)
                    .chosen(&mut s.chosen)
                    .show(ui, &nodes, &s.wires);
                s.changes.extend(out.changes.iter().cloned());
                s.out = Some(out);
            },
            S {
                nodes: board(),
                wires: board_wires(),
                view: View::default(),
                chosen: Chosen {
                    nodes: vec![4],
                    wires: vec![wire(3, 0, 4, 0)],
                },
                changes: Vec::new(),
                out: None,
                apply: false,
            },
        )
}

#[test]
fn the_graph_looks_like_the_board() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "graph_band_night"),
        (Mode::Light, Direction::Rtl, "graph_band_day_rtl"),
    ] {
        let mut h = snapshot_of(mode, direction);
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---- Choosing, dragging, deleting ----

use egui::{Event, Key, Modifiers, PointerButton};

fn press(h: &mut Harness<'_, S>, at: Pos2, pressed: bool, modifiers: Modifiers) {
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    });
}

fn click(h: &mut Harness<'_, S>, at: Pos2, modifiers: Modifiers) {
    h.event(Event::PointerMoved(at));
    h.step();
    press(h, at, true, modifiers);
    press(h, at, false, modifiers);
    h.run();
}

/// Presses at `from`, moves to `to` in steps, and lets go unless `hold`.
fn drag(h: &mut Harness<'_, S>, from: Pos2, to: Pos2, hold: bool) {
    h.event(Event::PointerMoved(from));
    h.step();
    press(h, from, true, Modifiers::NONE);
    h.step();
    for k in 1..=10 {
        h.event(Event::PointerMoved(from.lerp(to, k as f32 / 10.0)));
        h.step();
    }
    if !hold {
        press(h, to, false, Modifiers::NONE);
        h.run();
    }
}

fn key(h: &mut Harness<'_, S>, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    h.run();
}

/// A place on a node's band, away from its title's words.
fn band_of(h: &Harness<'_, S>, node: u64) -> Pos2 {
    let r = out(h).rect_of(node).unwrap();
    pos2(r.center().x, r.top() + 10.0)
}

fn node_at(h: &Harness<'_, S>, id: u64) -> Pos2 {
    h.state().nodes.iter().find(|n| n.id == id).unwrap().at
}

#[test]
fn a_click_chooses_a_node() {
    let mut h = graph(Theme::default());
    h.run();
    let beat = band_of(&h, 3);
    click(&mut h, beat, Modifiers::NONE);
    assert_eq!(h.state().chosen.nodes, [3]);
    let audio = band_of(&h, 1);
    click(&mut h, audio, Modifiers::NONE);
    assert_eq!(
        h.state().chosen.nodes,
        [1],
        "a click chooses that node alone"
    );
    click(&mut h, beat, Modifiers::SHIFT);
    assert_eq!(h.state().chosen.nodes, [1, 3], "with Shift it adds");
    click(&mut h, audio, Modifiers::COMMAND);
    assert_eq!(h.state().chosen.nodes, [3], "with Cmd it lets one go");
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    assert!(
        h.state().chosen.nodes.is_empty(),
        "the empty canvas lets all go"
    );
}

#[test]
fn a_click_near_a_wire_chooses_it() {
    let mut h = graph(Theme::default());
    h.run();
    // The middle of the wire from Slow wave to Shift.
    let a = out(&h).output_at(End::new(2, 0)).unwrap();
    let b = out(&h).input_at(End::new(4, 1)).unwrap();
    let middle = a.lerp(b, 0.5) + vec2(0.0, 3.0);
    click(&mut h, middle, Modifiers::NONE);
    assert_eq!(h.state().chosen.wires, [wire(2, 0, 4, 1)]);
    assert!(h.state().chosen.nodes.is_empty());
}

#[test]
fn dragging_a_node_moves_it() {
    let mut h = graph(Theme::default());
    h.run();
    let from = band_of(&h, 1);
    drag(&mut h, from, from + vec2(40.0, 30.0), false);
    assert!(
        near(node_at(&h, 1), pos2(64.0, 70.0)),
        "{:?}",
        node_at(&h, 1)
    );
    assert_eq!(h.state().chosen.nodes, [1], "the dragged node is chosen");
    let rect = out(&h).rect_of(1).unwrap();
    assert!(near(rect.min, pos2(64.0, 70.0)));
}

#[test]
fn dragging_moves_every_chosen_node() {
    let mut h = graph(Theme::default());
    h.run();
    let audio = band_of(&h, 1);
    let beat = band_of(&h, 3);
    click(&mut h, audio, Modifiers::NONE);
    click(&mut h, beat, Modifiers::SHIFT);
    drag(&mut h, beat, beat + vec2(-20.0, 10.0), false);
    assert!(
        near(node_at(&h, 1), pos2(4.0, 50.0)),
        "{:?}",
        node_at(&h, 1)
    );
    assert!(
        near(node_at(&h, 3), pos2(148.0, 120.0)),
        "{:?}",
        node_at(&h, 3)
    );
    assert!(near(node_at(&h, 2), pos2(24.0, 300.0)), "the others stay");
}

#[test]
fn in_hebrew_a_drag_to_the_left_is_toward_the_reading_end() {
    let mut h = graph(Theme::default().direction(Direction::Rtl));
    h.run();
    let from = band_of(&h, 1);
    drag(&mut h, from, from + vec2(-40.0, 0.0), false);
    assert!(
        near(node_at(&h, 1), pos2(64.0, 40.0)),
        "{:?}",
        node_at(&h, 1)
    );
}

#[test]
fn delete_takes_the_chosen_and_their_wires() {
    let mut h = graph(Theme::default());
    h.run();
    let beat = band_of(&h, 3);
    click(&mut h, beat, Modifiers::NONE);
    key(&mut h, Key::Delete, Modifiers::NONE);
    let deleted = h.state().changes.iter().find_map(|c| match c {
        Change::Delete { nodes, wires } => Some((nodes.clone(), wires.clone())),
        _ => None,
    });
    let (nodes, mut wires) = deleted.expect("a delete");
    assert_eq!(nodes, [3]);
    wires.sort_by_key(|w| (w.from.node, w.to.node));
    assert_eq!(wires, [wire(1, 0, 3, 0), wire(3, 0, 4, 0)]);
    assert_eq!(h.state().wires, [wire(2, 0, 4, 1)]);
    assert!(h.state().chosen.nodes.is_empty());
}

#[test]
fn backspace_takes_a_chosen_wire() {
    let mut h = graph(Theme::default());
    h.run();
    let a = out(&h).output_at(End::new(2, 0)).unwrap();
    let b = out(&h).input_at(End::new(4, 1)).unwrap();
    click(&mut h, a.lerp(b, 0.5), Modifiers::NONE);
    key(&mut h, Key::Backspace, Modifiers::NONE);
    assert_eq!(h.state().wires.len(), 2);
    assert_eq!(h.state().nodes.len(), 4);
}

// ---- Pulling wires ----

/// The board and a fifth node with an empty input of numbers.
fn with_mix() -> Vec<N> {
    let mut nodes = board();
    nodes.push(N {
        id: 5,
        title: "Mix",
        icon: "sliders",
        colour: 0x3e7da0,
        at: pos2(168.0, 330.0),
        ins: vec![("Level", "number")],
        outs: vec![],
    });
    nodes
}

fn input(h: &Harness<'_, S>, node: u64, port: usize) -> Pos2 {
    out(h).input_at(End::new(node, port)).unwrap()
}

fn output(h: &Harness<'_, S>, node: u64, port: usize) -> Pos2 {
    out(h).output_at(End::new(node, port)).unwrap()
}

#[test]
fn a_wire_pulled_to_a_fitting_input_joins_them() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let (from, to) = (output(&h, 3, 1), input(&h, 5, 0));
    drag(&mut h, from, to, false);
    assert_eq!(h.state().changes, [Change::Connect(wire(3, 1, 5, 0))]);
    assert!(h.state().wires.contains(&wire(3, 1, 5, 0)));
}

#[test]
fn the_end_finds_a_port_near_it() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let (from, to) = (output(&h, 3, 1), input(&h, 5, 0));
    drag(&mut h, from, to + vec2(-12.0, 9.0), false);
    assert_eq!(h.state().changes, [Change::Connect(wire(3, 1, 5, 0))]);
}

#[test]
fn a_port_of_another_kind_does_not_take_it() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    // Tempo (numbers) to Colour's Beat (pulses), and to nowhere.
    let (from, to) = (output(&h, 3, 1), input(&h, 4, 0));
    drag(&mut h, from, to, false);
    drag(&mut h, from, pos2(440.0, 40.0), false);
    assert!(h.state().changes.is_empty(), "{:?}", h.state().changes);
    assert_eq!(h.state().wires, board_wires());
}

#[test]
fn a_full_input_takes_the_new_wire_instead() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let (from, to) = (output(&h, 3, 1), input(&h, 4, 1));
    drag(&mut h, from, to, false);
    assert_eq!(
        h.state().changes,
        [
            Change::Disconnect(wire(2, 0, 4, 1)),
            Change::Connect(wire(3, 1, 4, 1))
        ]
    );
}

#[test]
fn from_a_joined_input_the_wire_is_lifted() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    // Shift's wire, carried to Mix's Level.
    let (from, to) = (input(&h, 4, 1), input(&h, 5, 0));
    drag(&mut h, from, to, false);
    assert_eq!(
        h.state().changes,
        [
            Change::Disconnect(wire(2, 0, 4, 1)),
            Change::Connect(wire(2, 0, 5, 0))
        ]
    );
    // Mix's wire, let go of on nothing.
    h.state_mut().changes.clear();
    let from = input(&h, 5, 0);
    drag(&mut h, from, pos2(440.0, 40.0), false);
    assert_eq!(h.state().changes, [Change::Disconnect(wire(2, 0, 5, 0))]);
}

#[test]
fn escape_puts_a_lifted_wire_back() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let (from, to) = (input(&h, 4, 1), input(&h, 5, 0));
    drag(&mut h, from, to, true);
    key(&mut h, Key::Escape, Modifiers::NONE);
    press(&mut h, to, false, Modifiers::NONE);
    h.run();
    assert!(h.state().changes.is_empty(), "{:?}", h.state().changes);
    assert_eq!(h.state().wires, board_wires());
}

#[test]
fn from_an_empty_input_to_an_output() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let (from, to) = (input(&h, 5, 0), output(&h, 3, 1));
    drag(&mut h, from, to, false);
    assert_eq!(h.state().changes, [Change::Connect(wire(3, 1, 5, 0))]);
}

#[test]
fn two_clicks_join_two_ports() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let (from, to) = (output(&h, 3, 1), input(&h, 5, 0));
    click(&mut h, from, Modifiers::NONE);
    assert!(h.state().changes.is_empty());
    click(&mut h, to, Modifiers::NONE);
    assert_eq!(h.state().changes, [Change::Connect(wire(3, 1, 5, 0))]);
}

#[test]
fn a_port_that_takes_many_keeps_the_old_wire() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    // Level takes many: two wires in.
    h.state_mut().wires.push(wire(2, 0, 5, 0));
    h.state_mut().nodes[4].ins = vec![("Level", "number*")];
    h.run();
    let (from, to) = (output(&h, 3, 1), input(&h, 5, 0));
    drag(&mut h, from, to, false);
    assert_eq!(h.state().changes, [Change::Connect(wire(3, 1, 5, 0))]);
}
