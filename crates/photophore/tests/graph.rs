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
    /// Where the graph is in the window.
    area: Rect,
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
                let mut child = ui.new_child(UiBuilder::new().max_rect(s.area));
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
                area: AREA,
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
                area: AREA,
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
    // A wire being pulled out of Tempo, not yet let go (as on the board).
    let mut h = snapshot_of(Mode::Dark, Direction::Ltr);
    h.run();
    let tempo = output(&h, 3, 1);
    drag(&mut h, tempo, tempo + vec2(84.0, -92.0), true);
    h.snapshot("graph_pulling_night");
    results.extend_harness(&mut h);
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

// ---- Moving about ----

fn view(h: &Harness<'_, S>) -> View {
    h.state().view
}

#[test]
fn dragging_the_canvas_moves_the_view() {
    let mut h = graph(Theme::default());
    h.run();
    let before = out(&h).rect_of(3).unwrap();
    drag(&mut h, pos2(440.0, 40.0), pos2(400.0, 60.0), false);
    assert!(
        near(view(&h).pan.to_pos2(), pos2(-40.0, 20.0)),
        "{:?}",
        view(&h)
    );
    let after = out(&h).rect_of(3).unwrap();
    assert!(near(after.min, before.min + vec2(-40.0, 20.0)));
    assert!(
        h.state().changes.is_empty(),
        "the nodes stay where they are in the graph"
    );
}

#[test]
fn in_hebrew_the_view_moves_with_the_hand_too() {
    let mut h = graph(Theme::default().direction(Direction::Rtl));
    h.run();
    let before = out(&h).rect_of(3).unwrap();
    drag(&mut h, pos2(40.0, 40.0), pos2(0.0, 40.0), false);
    let after = out(&h).rect_of(3).unwrap();
    assert!(near(after.min, before.min + vec2(-40.0, 0.0)), "{after:?}");
}

#[test]
fn scrolling_moves_the_view() {
    let mut h = graph(Theme::default());
    h.run();
    h.event(Event::PointerMoved(pos2(440.0, 40.0)));
    h.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(-30.0, -50.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Trackpad,
        modifiers: Modifiers::NONE,
    });
    h.run();
    assert!(
        near(view(&h).pan.to_pos2(), pos2(-30.0, -50.0)),
        "{:?}",
        view(&h)
    );
}

#[test]
fn a_pinch_zooms_about_the_fingers() {
    let mut h = graph(Theme::default());
    h.run();
    let at = pos2(200.0, 150.0);
    let before = out(&h).rect_of(3).unwrap();
    h.event(Event::PointerMoved(at));
    h.step();
    h.event(Event::Zoom(1.5));
    h.run();
    assert!((view(&h).zoom - 1.5).abs() < 1e-4, "{:?}", view(&h));
    let after = out(&h).rect_of(3).unwrap();
    let expected = at + (before.min - at) * 1.5;
    assert!(near(after.min, expected), "{after:?}, not at {expected:?}");
    assert!((after.width() - 122.0 * 1.5).abs() < 0.5);
}

#[test]
fn the_zoom_has_ends() {
    let mut h = graph(Theme::default());
    h.run();
    h.event(Event::PointerMoved(pos2(200.0, 150.0)));
    h.step();
    h.event(Event::Zoom(100.0));
    h.run();
    assert!((view(&h).zoom - 3.0).abs() < 1e-4, "{:?}", view(&h));
    h.event(Event::Zoom(0.0001));
    h.run();
    assert!((view(&h).zoom - 0.3).abs() < 1e-4, "{:?}", view(&h));
}

#[test]
fn keys_zoom_about_the_middle() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    let middle = AREA.center();
    key(&mut h, Key::Equals, Modifiers::NONE);
    assert!((view(&h).zoom - 1.25).abs() < 1e-3, "{:?}", view(&h));
    // The middle of the graph stays in the middle.
    let v = view(&h);
    let graph_middle = (middle.to_vec2() - v.pan) / v.zoom;
    assert!(near(graph_middle.to_pos2(), middle), "{graph_middle:?}");
    key(&mut h, Key::Minus, Modifiers::NONE);
    assert!((view(&h).zoom - 1.0).abs() < 1e-3, "{:?}", view(&h));
    key(&mut h, Key::Equals, Modifiers::NONE);
    key(&mut h, Key::Equals, Modifiers::NONE);
    key(&mut h, Key::Num0, Modifiers::NONE);
    assert!((view(&h).zoom - 1.0).abs() < 1e-3, "{:?}", view(&h));
}

#[test]
fn with_reduced_motion_a_key_zoom_is_short() {
    let zoom_after = |reduced: bool, steps: usize| {
        let mut h = graph(Theme::default().reduced_motion(reduced));
        h.run();
        click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
        for pressed in [true, false] {
            h.event(Event::Key {
                key: Key::Equals,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
        }
        for _ in 0..steps {
            h.step();
        }
        view(&h).zoom
    };
    assert!(
        (zoom_after(true, 12) - 1.25).abs() < 0.01,
        "reduced: over in a fifth of a second"
    );
    let glide = zoom_after(false, 3);
    assert!(glide > 1.0 && glide < 1.2, "it glides: {glide}");
}

// ---- The keyboard ----

fn tab(h: &mut Harness<'_, S>, times: usize) {
    for _ in 0..times {
        key(h, Key::Tab, Modifiers::NONE);
    }
}

fn focused_label(h: &Harness<'_, S>) -> Option<String> {
    h.query_all(egui_kittest::kittest::by())
        .find(|n| n.accesskit_node().is_focused())
        .and_then(|n| n.accesskit_node().label())
}

#[test]
fn tab_goes_through_the_nodes_and_their_ports() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    tab(&mut h, 1);
    assert_eq!(focused_label(&h).as_deref(), Some("Audio in"));
    assert_eq!(
        h.state().chosen.nodes,
        [1],
        "a node the keyboard comes to is chosen"
    );
    tab(&mut h, 1);
    assert_eq!(focused_label(&h).as_deref(), Some("Sound"));
    assert_eq!(h.state().chosen.nodes, [1]);
    tab(&mut h, 1);
    assert_eq!(focused_label(&h).as_deref(), Some("Slow wave"));
    assert_eq!(h.state().chosen.nodes, [2]);
}

#[test]
fn arrows_move_the_chosen() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    tab(&mut h, 1);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    assert!(
        near(node_at(&h, 1), pos2(28.0, 40.0)),
        "{:?}",
        node_at(&h, 1)
    );
    key(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    assert!(
        near(node_at(&h, 1), pos2(28.0, 62.0)),
        "{:?}",
        node_at(&h, 1)
    );
    assert_eq!(
        focused_label(&h).as_deref(),
        Some("Audio in"),
        "the focus stays"
    );
}

#[test]
fn in_hebrew_the_arrows_go_by_the_screen() {
    let mut h = graph(Theme::default().direction(Direction::Rtl));
    h.run();
    click(&mut h, pos2(40.0, 40.0), Modifiers::NONE);
    tab(&mut h, 1);
    let before = out(&h).rect_of(1).unwrap();
    key(&mut h, Key::ArrowLeft, Modifiers::NONE);
    let after = out(&h).rect_of(1).unwrap();
    assert!(near(after.min, before.min - vec2(4.0, 0.0)), "{after:?}");
}

#[test]
fn a_wire_from_the_keyboard() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    // Audio in, Sound, Slow wave, Value, Beat, Sound, Beat, Tempo.
    tab(&mut h, 8);
    assert_eq!(focused_label(&h).as_deref(), Some("Tempo"));
    key(&mut h, Key::Enter, Modifiers::NONE);
    // Colour, Beat, Shift, Colour, Mix, Level.
    tab(&mut h, 6);
    assert_eq!(focused_label(&h).as_deref(), Some("Level"));
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(h.state().changes, [Change::Connect(wire(3, 1, 5, 0))]);
}

#[test]
fn escape_lets_a_keyboard_wire_go() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    tab(&mut h, 8);
    key(&mut h, Key::Space, Modifiers::NONE);
    key(&mut h, Key::Escape, Modifiers::NONE);
    tab(&mut h, 6);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(h.state().changes.is_empty(), "{:?}", h.state().changes);
}

#[test]
fn cmd_a_chooses_every_node() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    key(&mut h, Key::A, Modifiers::COMMAND);
    assert_eq!(h.state().chosen.nodes, [1, 2, 3, 4]);
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(h.state().chosen.nodes.is_empty(), "Escape lets them go");
}

// ---- Words that read ----

#[test]
fn every_word_reads_in_every_colour() {
    use photophore::palette::{Scheme, contrast};
    let mut low = Vec::new();
    for mode in [Mode::Dark, Mode::Light] {
        for (name, scheme) in Scheme::PALETTE {
            let mut nodes = board();
            for n in &mut nodes {
                n.colour = {
                    let c = scheme.colour();
                    u32::from_be_bytes([0, c.r(), c.g(), c.b()])
                };
            }
            let mut h = graph_with(Theme::default().mode(mode), nodes);
            h.run();
            photophore::record::start(&h.ctx);
            h.step();
            let words = photophore::record::take(&h.ctx);
            photophore::record::stop(&h.ctx);
            assert!(words.len() >= 12, "{}", words.len());
            for w in words {
                let under = w.under.expect("the graph knows what is under its words");
                let c = contrast(w.ink, under);
                if c < 4.5 {
                    low.push(format!("{mode:?} {name} {:?}: {c:.2}", w.text));
                }
            }
        }
    }
    assert!(low.is_empty(), "{low:#?}");
}

#[test]
fn the_mouse_on_a_port_leaves_no_focus_ring() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let tempo = output(&h, 3, 1);
    drag(&mut h, tempo, tempo + vec2(84.0, -92.0), true);
    assert_eq!(
        focused_label(&h).as_deref(),
        Some("Patch"),
        "the graph has the focus"
    );
    press(&mut h, tempo + vec2(84.0, -92.0), false, Modifiers::NONE);
    h.run();
    click(&mut h, tempo, Modifiers::NONE);
    assert_eq!(focused_label(&h).as_deref(), Some("Patch"));
    key(&mut h, Key::Escape, Modifiers::NONE);
    let level = input(&h, 5, 0);
    click(&mut h, level, Modifiers::NONE);
    assert!(
        h.state().changes.is_empty(),
        "Escape let the clicked wire go"
    );
}

mod common;

#[test]
fn a_broken_view_is_mended() {
    for zoom in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let mut h = graph(Theme::default());
        h.state_mut().view = View {
            pan: vec2(f32::NAN, 10.0),
            zoom,
        };
        h.run();
        let shapes = h.output().shapes.clone();
        let bad = common::bad_points(&shapes);
        assert!(
            bad.is_empty(),
            "zoom {zoom}: {:?}",
            &bad[..bad.len().min(3)]
        );
        let v = view(&h);
        assert!(
            v.zoom >= 0.3 && v.zoom <= 3.0 && v.pan.x.is_finite(),
            "{v:?}"
        );
    }
}

#[test]
fn a_node_at_no_place_is_drawn_at_the_corner() {
    let mut nodes = board();
    nodes[0].at = pos2(f32::NAN, f32::INFINITY);
    let mut h = graph_with(Theme::default(), nodes);
    h.run();
    let shapes = h.output().shapes.clone();
    assert!(common::bad_points(&shapes).is_empty());
    assert_eq!(out(&h).rect_of(1).unwrap().min, pos2(0.0, 0.0));
}

// ---- From the review ----

#[test]
fn a_node_out_of_the_graph_takes_no_click() {
    let mut h = graph(Theme::default());
    h.state_mut().area = Rect::from_min_max(pos2(0.0, 100.0), pos2(480.0, 440.0));
    // Audio in, moved up past the graph's top: it would be at 40 to 106 on the screen.
    h.state_mut().view.pan = vec2(0.0, -100.0);
    h.run();
    assert!(out(&h).rect_of(1).unwrap().bottom() < 100.0 + 8.0);
    click(&mut h, pos2(80.0, 50.0), Modifiers::NONE);
    assert!(h.state().chosen.nodes.is_empty(), "{:?}", h.state().chosen);
    // An input's port sticks out of the graph's start edge.
    h.state_mut().view.pan = vec2(-10.0, 0.0);
    h.state_mut().area = Rect::from_min_max(pos2(20.0, 0.0), pos2(480.0, 440.0));
    h.run();
    let sound = input(&h, 3, 0);
    assert!(
        h.query_all_by_role_and_label(Role::Button, "Sound")
            .all(|n| n.rect().left() >= 20.0 - 0.5)
            || sound.x > 32.0
    );
}

#[test]
fn escape_with_nothing_to_let_go_is_not_kept() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    assert_eq!(focused_label(&h).as_deref(), Some("Patch"));
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert_eq!(
        focused_label(&h),
        None,
        "Escape goes on to egui and lets the focus go"
    );
}

#[test]
fn a_pull_ends_when_the_focus_leaves_the_graph() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.state_mut().area = Rect::from_min_max(pos2(0.0, 0.0), pos2(470.0, 440.0));
    h.run();
    let tempo = output(&h, 3, 1);
    click(&mut h, tempo, Modifiers::NONE);
    // A click on another part of the app.
    click(&mut h, pos2(476.0, 200.0), Modifiers::NONE);
    let level = input(&h, 5, 0);
    click(&mut h, level, Modifiers::NONE);
    assert!(h.state().changes.is_empty(), "{:?}", h.state().changes);
}

#[test]
fn shift_tab_chooses_the_node_it_comes_to() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    tab(&mut h, 3);
    assert_eq!(h.state().chosen.nodes, [2]);
    key(&mut h, Key::Tab, Modifiers::SHIFT);
    key(&mut h, Key::Tab, Modifiers::SHIFT);
    assert_eq!(focused_label(&h).as_deref(), Some("Audio in"));
    assert_eq!(h.state().chosen.nodes, [1]);
}

#[test]
fn ports_are_read_inside_their_node() {
    let mut h = graph(Theme::default());
    h.run();
    let tempo = h.get_by_role_and_label(Role::Button, "Tempo");
    // The first named one above it (egui puts a container without a name between).
    let mut above = tempo.accesskit_node().parent();
    while let Some(node) = above
        && node.label().is_none()
    {
        above = node.parent();
    }
    assert_eq!(above.and_then(|n| n.label()).as_deref(), Some("Beat"));
}

#[test]
fn delete_on_a_port_takes_its_wires() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    // Audio in, Sound, Slow wave, Value, Beat, Sound, Beat, Tempo, Colour, Beat, Shift.
    tab(&mut h, 11);
    assert_eq!(focused_label(&h).as_deref(), Some("Shift"));
    key(&mut h, Key::Delete, Modifiers::NONE);
    assert_eq!(h.state().changes, [Change::Disconnect(wire(2, 0, 4, 1))]);
    assert_eq!(h.state().nodes.len(), 4, "the node stays");
}

#[test]
fn a_pull_from_a_node_that_went_away_ends() {
    let mut h = graph_with(Theme::default(), with_mix());
    h.run();
    let tempo = output(&h, 3, 1);
    click(&mut h, tempo, Modifiers::NONE);
    h.state_mut().nodes.retain(|n| n.id != 3);
    h.state_mut()
        .wires
        .retain(|w| w.from.node != 3 && w.to.node != 3);
    h.run();
    let (value, level) = (output(&h, 2, 0), input(&h, 5, 0));
    click(&mut h, value, Modifiers::NONE);
    click(&mut h, level, Modifiers::NONE);
    assert_eq!(h.state().changes, [Change::Connect(wire(2, 0, 5, 0))]);
}

#[test]
fn space_on_the_canvas_keeps_the_choice() {
    let mut h = graph(Theme::default());
    h.run();
    click(&mut h, pos2(440.0, 40.0), Modifiers::NONE);
    key(&mut h, Key::A, Modifiers::COMMAND);
    key(&mut h, Key::Space, Modifiers::NONE);
    assert_eq!(h.state().chosen.nodes, [1, 2, 3, 4]);
}
