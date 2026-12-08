//! The graph itself: what the app describes, and the `Graph` that shows it and asks for changes.

use std::hash::Hash;

use super::draw::{self, Ink};
use super::geometry;

use egui::{Color32, Key, Modifiers, Pos2, Rect, Response, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

/// The app's number for a node.
pub type NodeId = u64;

/// A port of a node: its number among the node's inputs or among its outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct End {
    pub node: NodeId,
    pub port: usize,
}

impl End {
    pub fn new(node: NodeId, port: usize) -> Self {
        Self { node, port }
    }
}

/// A wire from an output to an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wire {
    pub from: End,
    pub to: End,
}

impl Wire {
    /// From the output `from` to the input `to`.
    pub fn new(from: End, to: End) -> Self {
        Self { from, to }
    }
}

/// A thing going into a node or out of it: `Port::new("Sound", "audio")`. A wire joins an
/// output to an input of the same kind (an empty kind takes any).
#[derive(Clone, Debug, PartialEq)]
pub struct Port<'a> {
    pub(super) name: &'a str,
    pub(super) kind: &'a str,
    pub(super) many: bool,
}

impl<'a> Port<'a> {
    /// `name` is shown and read aloud; `kind` decides what it joins.
    pub fn new(name: &'a str, kind: &'a str) -> Self {
        Self {
            name,
            kind,
            many: false,
        }
    }
    /// An input that takes more than one wire (one is the rule: a new wire replaces the old).
    pub fn many(self) -> Self {
        Self { many: true, ..self }
    }
}

/// A node as the app describes it: `Node::new(id, "Beat").icon("pulse").colour(red).at(pos)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Node<'a> {
    pub(super) id: NodeId,
    pub(super) title: &'a str,
    pub(super) icon: Option<&'a str>,
    pub(super) colour: Option<Color32>,
    pub(super) at: Pos2,
    pub(super) ins: Vec<Port<'a>>,
    pub(super) outs: Vec<Port<'a>>,
}

impl<'a> Node<'a> {
    pub fn new(id: NodeId, title: &'a str) -> Self {
        Self {
            id,
            title,
            icon: None,
            colour: None,
            at: Pos2::ZERO,
            ins: Vec::new(),
            outs: Vec::new(),
        }
    }
    /// An icon of the kit's set before the title, in the kind's colour.
    pub fn icon(self, icon: &'a str) -> Self {
        Self {
            icon: Some(icon),
            ..self
        }
    }
    /// The colour of its kind: the band, the icon and the ports (the theme's accent if none).
    pub fn colour(self, colour: Color32) -> Self {
        Self {
            colour: Some(colour),
            ..self
        }
    }
    /// Where its top corner at the reading start is, in the graph's points.
    pub fn at(self, at: Pos2) -> Self {
        Self { at, ..self }
    }
    pub fn input(mut self, port: Port<'a>) -> Self {
        self.ins.push(port);
        self
    }
    pub fn output(mut self, port: Port<'a>) -> Self {
        self.outs.push(port);
        self
    }
}

/// Where the graph is looked at from: `pan` in points (along the reading line, then down) and
/// `zoom`. The app may keep it (`Graph::view`) to restore it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub pan: Vec2,
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl View {
    /// A pan that is a number, and a zoom within its ends (1 if it is not a number above 0).
    fn mended(self) -> Self {
        let zoom = if self.zoom.is_finite() && self.zoom > 0.0 {
            self.zoom.clamp(ZOOM.0, ZOOM.1)
        } else {
            1.0
        };
        let number = |v: f32| if v.is_finite() { v } else { 0.0 };
        Self {
            pan: vec2(number(self.pan.x), number(self.pan.y)),
            zoom,
        }
    }
}

/// What is chosen: nodes and wires.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chosen {
    pub nodes: Vec<NodeId>,
    pub wires: Vec<Wire>,
}

/// What the graph asks the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Move a node's corner to `to` (in the graph's points).
    Moved { node: NodeId, to: Pos2 },
    /// Join two ports.
    Connect(Wire),
    /// Take a wire away.
    Disconnect(Wire),
    /// Delete these nodes and these wires (every wire touching them is among the wires).
    Delete {
        nodes: Vec<NodeId>,
        wires: Vec<Wire>,
    },
}

/// What a frame of the graph did, and where things are on the screen.
#[derive(Clone)]
pub struct GraphResponse {
    pub changes: Vec<Change>,
    pub response: Response,
    nodes: Vec<(NodeId, Rect)>,
    ins: Vec<(End, Pos2)>,
    outs: Vec<(End, Pos2)>,
}

impl GraphResponse {
    /// A node's rect on the screen.
    pub fn rect_of(&self, node: NodeId) -> Option<Rect> {
        self.nodes.iter().find(|(n, _)| *n == node).map(|(_, r)| *r)
    }
    /// The middle of an input port on the screen.
    pub fn input_at(&self, end: End) -> Option<Pos2> {
        self.ins.iter().find(|(e, _)| *e == end).map(|(_, p)| *p)
    }
    /// The middle of an output port on the screen.
    pub fn output_at(&self, end: End) -> Option<Pos2> {
        self.outs.iter().find(|(e, _)| *e == end).map(|(_, p)| *p)
    }
}

/// `Graph::new("patch").view(&mut view).chosen(&mut chosen).show(ui, &nodes, &wires)`.
pub struct Graph<'a> {
    salt: u64,
    name: Option<&'a str>,
    view: Option<&'a mut View>,
    chosen: Option<&'a mut Chosen>,
}

impl<'a> Graph<'a> {
    pub fn new(id_salt: impl Hash) -> Self {
        use std::hash::Hasher;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        id_salt.hash(&mut h);
        Self {
            salt: h.finish(),
            name: None,
            view: None,
            chosen: None,
        }
    }
    /// What screen readers call the graph.
    pub fn name(self, name: &'a str) -> Self {
        Self {
            name: Some(name),
            ..self
        }
    }
    /// The app keeps the view (otherwise the graph keeps it).
    pub fn view(self, view: &'a mut View) -> Self {
        Self {
            view: Some(view),
            ..self
        }
    }
    /// The app keeps what is chosen (otherwise the graph keeps it).
    pub fn chosen(self, chosen: &'a mut Chosen) -> Self {
        Self {
            chosen: Some(chosen),
            ..self
        }
    }

    /// Fills the room left in `ui`.
    pub fn show(self, ui: &mut Ui, nodes: &[Node<'_>], wires: &[Wire]) -> GraphResponse {
        let salt = self.salt;
        ui.scope_builder(UiBuilder::new().id_salt(("photophore-graph", salt)), |ui| {
            self.show_inside(ui, nodes, wires)
        })
        .inner
    }

    fn show_inside(self, ui: &mut Ui, nodes: &[Node<'_>], wires: &[Wire]) -> GraphResponse {
        let id = ui.make_persistent_id(("photophore-graph", self.salt));
        let look = crate::look(ui);
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        // Nothing of the graph takes the pointer outside it (a node panned away, a port at the edge).
        ui.set_clip_rect(rect.intersect(ui.clip_rect()));
        let name = self.name.unwrap_or_default().to_owned();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, name.clone()));

        let mut state: State = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
        if let Some(view) = self.view.as_deref() {
            state.view = *view;
        }
        state.view = state.view.mended();
        if let Some(chosen) = self.chosen.as_deref() {
            state.chosen = chosen.clone();
        }
        let mut changes = Vec::new();
        // What the app no longer has is no longer chosen.
        state
            .chosen
            .nodes
            .retain(|c| nodes.iter().any(|n| n.id == *c));
        state.chosen.wires.retain(|w| wires.contains(w));
        // A pull from a port that went away ends.
        if let Some(pull) = &state.pull
            && (port_of(nodes, pull.side, pull.end).is_none()
                || pull.lifted.is_some_and(|w| !wires.contains(&w)))
        {
            state.pull = None;
        }
        // Tab this frame or the last (Shift+Tab hands the focus over a frame later).
        let tab_now = ui.input(|i| i.key_pressed(Key::Tab));
        let tabbed = tab_now || state.tabbed;
        state.tabbed = tab_now;

        // ---- Moving about: the hand on the canvas, scrolling, a pinch, a glide from the keys ----
        let rtl = look.rtl;
        let along = |d: Vec2| vec2(if rtl { -d.x } else { d.x }, d.y);
        if response.drag_started() {
            let from = ui.input(|i| i.pointer.press_origin());
            state.pan_from = from.map(|from| (from, state.view.pan));
        }
        if response.dragged() {
            if let (Some((from, pan)), Some(at)) = (state.pan_from, response.interact_pointer_pos())
            {
                state.view.pan = pan + along(at - from);
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else {
            state.pan_from = None;
        }
        if ui.rect_contains_pointer(rect) {
            let (zoom, scroll, at) = ui.input(|i| {
                (
                    i.zoom_delta(),
                    i.smooth_scroll_delta,
                    i.pointer.latest_pos(),
                )
            });
            if zoom != 1.0
                && let Some(at) = at
            {
                state.glide = None;
                state.view = zoom_about(rect, rtl, state.view, at, state.view.zoom * zoom);
            }
            if scroll != Vec2::ZERO {
                state.view.pan += along(scroll);
                ui.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
            }
        }
        if let Some(mut glide) = state.glide.take() {
            let dt = ui.input(|i| i.stable_dt);
            let motion = crate::motion::as_set(ui, crate::motion::SMOOTH);
            let rests = glide.spring.step(glide.target, dt, motion);
            state.view = zoom_about(rect, rtl, state.view, rect.center(), glide.spring.x);
            if !rests {
                state.glide = Some(glide);
                ui.ctx().request_repaint();
            }
        }

        let frame = Frame {
            rect,
            view: state.view,
            rtl: look.rtl,
        };
        let laid: Vec<Laid> = nodes
            .iter()
            .map(|n| lay(ui.ctx(), &frame, n, n.at))
            .collect();
        let modifiers = pointer_modifiers(ui);
        let adds = modifiers.shift || modifiers.command;
        // Everything of the graph that takes the focus: while one has it, the keys are the graph's.
        let mut ours = vec![response.id];

        // ---- What takes the pointer: nodes over the canvas, ports over their nodes ----
        // Nodes are drawn, hit and gone through with Tab in the app's order (a node is not
        // lifted when chosen, so the order the keyboard goes in holds still; an app that wants
        // the chosen on top puts them last).
        let order: Vec<usize> = (0..nodes.len()).collect();
        let mut dragged = None;
        let mut port_hits: Vec<(Side, End, Response)> = Vec::new();
        for &i in &order {
            let (n, l) = (&nodes[i], &laid[i]);
            let hit = ui.interact(l.rect, id.with(("node", n.id)), Sense::click_and_drag());
            ours.push(hit.id);
            let title = n.title.to_owned();
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, title.clone()));
            let chosen = &mut state.chosen;
            if hit.gained_focus() && tabbed {
                // A node the keyboard comes to is chosen alone (its ring shows the focus).
                chosen.nodes = vec![n.id];
                chosen.wires.clear();
            }
            if hit.clicked() {
                // Alone, or with Shift or Cmd added or let go.
                if adds {
                    toggle(&mut chosen.nodes, n.id);
                } else {
                    chosen.nodes = vec![n.id];
                    chosen.wires.clear();
                }
                ui.memory_mut(|m| m.request_focus(hit.id));
            }
            if hit.drag_started() {
                if !chosen.nodes.contains(&n.id) {
                    if adds {
                        chosen.nodes.push(n.id);
                    } else {
                        chosen.nodes = vec![n.id];
                        chosen.wires.clear();
                    }
                }
                ui.memory_mut(|m| m.request_focus(hit.id));
            }
            if hit.drag_started() {
                // Measured from where the press was, so what moved before the drag began counts.
                let from = ui.input(|i| i.pointer.press_origin());
                let starts = nodes
                    .iter()
                    .filter(|m| chosen.nodes.contains(&m.id))
                    .map(|m| (m.id, m.at))
                    .collect();
                state.drag = from.map(|from| NodeDrag { from, starts });
            }
            if hit.dragged() {
                dragged = hit.interact_pointer_pos();
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            } else if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            let is_chosen = chosen.nodes.contains(&n.id);
            ui.ctx()
                .accesskit_node_builder(hit.id, |node| node.set_selected(is_chosen));
            // The ports, read inside their node.
            let ports_ui = ui.new_child(
                UiBuilder::new()
                    .id_salt(("photophore-ports", n.id))
                    .max_rect(l.rect)
                    .accessibility_parent(hit.id),
            );
            for (side, ports, places) in [(Side::In, &n.ins, &l.ins), (Side::Out, &n.outs, &l.outs)]
            {
                for (k, (port, at)) in ports.iter().zip(places).enumerate() {
                    let room = PORT_HIT * frame.view.zoom.max(1.0);
                    let hit = ports_ui.interact(
                        Rect::from_center_size(*at, vec2(room, room)),
                        id.with(("port", n.id, side, k)),
                        Sense::click_and_drag(),
                    );
                    ours.push(hit.id);
                    let name = port.name.to_owned();
                    hit.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone())
                    });
                    if hit.hovered() || hit.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    port_hits.push((side, End::new(n.id, k), hit));
                }
            }
        }

        // ---- Moving what is chosen ----
        let mut moved: Vec<(NodeId, Pos2)> = Vec::new();
        match (dragged, &state.drag) {
            (Some(pointer), Some(drag)) => {
                let by = frame.graph_delta(pointer - drag.from);
                for (node, start) in &drag.starts {
                    let to = *start + by;
                    if nodes.iter().any(|n| n.id == *node && n.at != to) {
                        moved.push((*node, to));
                    }
                }
            }
            (None, Some(_)) => state.drag = None,
            _ => {}
        }

        // Whether the graph has the focus (one of its parts).
        let has_focus = ui.memory(|m| m.focused()).filter(|f| ours.contains(f));
        // A pull ends when another widget takes the focus, or a press lands outside the graph
        // (Escape is then another's). (A press on a port takes the focus from the canvas.)
        let focus_elsewhere = ui.memory(|m| m.focused()).is_some() && has_focus.is_none();
        let pressed_outside = ui.input(|i| {
            i.pointer.any_pressed() && i.pointer.press_origin().is_some_and(|p| !rect.contains(p))
        });
        if focus_elsewhere || pressed_outside {
            state.pull = None;
        }

        // ---- Pulling wires ----
        let pointer = ui.input(|i| i.pointer.latest_pos());
        // The port that fits the pull, nearest to `at` within reach.
        let target = |pull: &Pull, at: Pos2| -> Option<(Side, End)> {
            port_hits
                .iter()
                .filter(|(side, end, _)| fits(nodes, pull, *side, *end))
                .filter_map(|(side, end, _)| {
                    let p = place_in(nodes, &laid, *side, *end)?;
                    Some((p.distance(at), (*side, *end)))
                })
                .filter(|(d, _)| *d <= SNAP)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, t)| t)
        };
        if state.pull.is_some()
            && has_focus.is_some()
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            state.pull = None;
        }
        for (side, end, hit) in &port_hits {
            if hit.drag_started() {
                // From a joined input the wire is lifted and carried from its output.
                let lifted = (*side == Side::In)
                    .then(|| wires.iter().rev().find(|w| w.to == *end).copied())
                    .flatten();
                state.pull = Some(match lifted {
                    Some(w) => Pull {
                        side: Side::Out,
                        end: w.from,
                        lifted: Some(w),
                        by_click: false,
                    },
                    None => Pull {
                        side: *side,
                        end: *end,
                        lifted: None,
                        by_click: false,
                    },
                });
                // The graph takes the focus (a port shows a ring only when the keyboard is on it).
                ui.memory_mut(|m| m.request_focus(response.id));
            }
            if hit.drag_stopped()
                && let Some(pull) = state.pull.take()
                && !pull.by_click
            {
                let to = pointer.and_then(|at| target(&pull, at));
                finish(&pull, to, nodes, wires, &mut changes);
            }
            if hit.clicked() {
                match state.pull.take() {
                    // A click on a port that fits finishes a pull begun by a click.
                    Some(pull) if pull.by_click && fits(nodes, &pull, *side, *end) => {
                        finish(&pull, Some((*side, *end)), nodes, wires, &mut changes);
                    }
                    // A click on the same port lets it go; on one that does not fit, nothing.
                    Some(pull) if pull.end == *end && pull.side == *side => {}
                    Some(pull) => state.pull = Some(pull),
                    None => {
                        state.pull = Some(Pull {
                            side: *side,
                            end: *end,
                            lifted: None,
                            by_click: true,
                        })
                    }
                }
                if !hit.has_focus() {
                    ui.memory_mut(|m| m.request_focus(response.id));
                }
            }
        }

        // Where a pulled wire ends: at a port that fits near the pointer, or at the pointer; a
        // pull begun from the keyboard ends at the port that has the focus.
        let pull_end = state.pull.as_ref().and_then(|pull| {
            let focused = port_hits.iter().find(|(side, end, hit)| {
                hit.has_focus() && !(pull.side == *side && pull.end == *end)
            });
            let at = match focused {
                Some((side, end, _)) if pull.by_click && !ui.rect_contains_pointer(rect) => {
                    place_in(nodes, &laid, *side, *end)
                }
                _ => pointer.filter(|p| rect.contains(*p)),
            }?;
            Some(
                target(pull, at)
                    .and_then(|(side, end)| place_in(nodes, &laid, side, end))
                    .unwrap_or(at),
            )
        });

        // ---- The canvas: a click chooses the wire beside it, or lets everything go ----
        // (A key on the focused canvas is a click without a place: it chooses nothing.)
        if response.clicked() && response.interact_pointer_pos().is_some() {
            let at = response.interact_pointer_pos();
            let nearest = at.and_then(|at| {
                wires
                    .iter()
                    .filter_map(|w| {
                        let a = place_in(nodes, &laid, Side::Out, w.from)?;
                        let b = place_in(nodes, &laid, Side::In, w.to)?;
                        let points = geometry::wire_points(a, b, frame.view.zoom, frame.toward());
                        Some((geometry::distance_to(&points, at), *w))
                    })
                    .filter(|(d, _)| *d <= WIRE_HIT)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, w)| w)
            });
            let chosen = &mut state.chosen;
            match nearest {
                Some(w) if adds => toggle(&mut chosen.wires, w),
                Some(w) => {
                    chosen.nodes.clear();
                    chosen.wires = vec![w];
                }
                None if adds => {}
                None => {
                    chosen.nodes.clear();
                    chosen.wires.clear();
                }
            }
            ui.memory_mut(|m| m.request_focus(response.id));
            state.pull = None;
        }

        // ---- The keys, while the graph has the focus ----
        let has_focus = ui.memory(|m| m.focused()).filter(|f| ours.contains(f));
        let focused = has_focus.is_some();
        let something = state.pull.is_some()
            || !state.chosen.nodes.is_empty()
            || !state.chosen.wires.is_empty();
        if let Some(f) = has_focus {
            // The arrows and Escape are the graph's while it has the focus.
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    f,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        // Escape only while there is something to let go of.
                        escape: something,
                        tab: false,
                    },
                )
            });
            let (all, escape) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::COMMAND, Key::A),
                    something && i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            if all {
                state.chosen.nodes = nodes.iter().map(|n| n.id).collect();
            }
            if escape {
                state.chosen = Chosen::default();
            }
            // Arrows move what is chosen by the screen: 4, or a dot of the grid with Shift.
            let by = ui.input_mut(|i| {
                let mut by = Vec2::ZERO;
                for (step, modifiers) in [(PITCH, Modifiers::SHIFT), (NUDGE, Modifiers::NONE)] {
                    for (key, d) in [
                        (Key::ArrowLeft, vec2(-1.0, 0.0)),
                        (Key::ArrowRight, vec2(1.0, 0.0)),
                        (Key::ArrowUp, vec2(0.0, -1.0)),
                        (Key::ArrowDown, vec2(0.0, 1.0)),
                    ] {
                        while i.consume_key(modifiers, key) {
                            by += d * step;
                        }
                    }
                }
                by
            });
            if by != Vec2::ZERO {
                let by = vec2(if rtl { -by.x } else { by.x }, by.y);
                for n in nodes.iter().filter(|n| state.chosen.nodes.contains(&n.id)) {
                    let to = moved
                        .iter()
                        .find(|(m, _)| *m == n.id)
                        .map_or(n.at, |(_, p)| *p)
                        + by;
                    moved.retain(|(m, _)| *m != n.id);
                    moved.push((n.id, to));
                }
            }
        }
        if focused {
            // Zoom in, out, and back to one, about the middle (Cmd with them is egui's own zoom).
            let to = ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::Equals)
                    | i.consume_key(Modifiers::NONE, Key::Plus)
                {
                    Some(ZOOM_STEP)
                } else if i.consume_key(Modifiers::NONE, Key::Minus) {
                    Some(1.0 / ZOOM_STEP)
                } else if i.consume_key(Modifiers::NONE, Key::Num0) {
                    Some(0.0)
                } else {
                    None
                }
            });
            if let Some(by) = to {
                let from = state.glide.as_ref().map_or(state.view.zoom, |g| g.target);
                let target = if by == 0.0 { 1.0 } else { from * by };
                let spring = state
                    .glide
                    .as_ref()
                    .map_or(crate::motion::Spring::at(state.view.zoom), |g| g.spring);
                state.glide = Some(Glide {
                    target: target.clamp(ZOOM.0, ZOOM.1),
                    spring,
                });
                ui.ctx().request_repaint();
            }
            let delete = ui.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Delete)
                    | i.consume_key(Modifiers::NONE, Key::Backspace)
            });
            // On a port: its wires go.
            let on_port = port_hits.iter().find(|(_, _, h)| h.has_focus());
            if let (true, Some((side, end, _))) = (delete, on_port) {
                for w in wires {
                    let joined = match side {
                        Side::In => w.to == *end,
                        Side::Out => w.from == *end,
                    };
                    if joined {
                        changes.push(Change::Disconnect(*w));
                    }
                }
            }
            let delete = delete && on_port.is_none();
            let chosen = &mut state.chosen;
            if delete && !(chosen.nodes.is_empty() && chosen.wires.is_empty()) {
                let mut gone: Vec<Wire> = chosen.wires.clone();
                for w in wires {
                    let touches =
                        chosen.nodes.contains(&w.from.node) || chosen.nodes.contains(&w.to.node);
                    if touches && !gone.contains(w) {
                        gone.push(*w);
                    }
                }
                changes.push(Change::Delete {
                    nodes: std::mem::take(&mut chosen.nodes),
                    wires: gone,
                });
                chosen.wires.clear();
            }
        }

        // Moved nodes are drawn where they go this frame.
        let laid: Vec<Laid> = if moved.is_empty() {
            laid
        } else {
            nodes
                .iter()
                .zip(laid)
                .map(|(n, l)| match moved.iter().find(|(m, _)| *m == n.id) {
                    Some((_, to)) => lay(ui.ctx(), &frame, n, *to),
                    None => l,
                })
                .collect()
        };
        changes.extend(
            moved
                .into_iter()
                .map(|(node, to)| Change::Moved { node, to }),
        );

        // ---- Drawing ----
        let mut inside = ui.new_child(UiBuilder::new().max_rect(rect));
        inside.set_clip_rect(rect.intersect(ui.clip_rect()));
        let ink = Ink::of(&look);
        draw::canvas(&inside, &ink, &frame);
        let lifted = state.pull.as_ref().and_then(|p| p.lifted);
        let shown: Vec<Wire> = wires
            .iter()
            .filter(|w| Some(**w) != lifted)
            .copied()
            .collect();
        let connected = |side: Side, end: End| {
            shown.iter().any(|w| match side {
                Side::In => w.to == end,
                Side::Out => w.from == end,
            })
        };
        let place = |side: Side, end: End| place_in(nodes, &laid, side, end);
        let (quiet, lit): (Vec<&Wire>, Vec<&Wire>) =
            shown.iter().partition(|w| !state.chosen.wires.contains(w));
        for (group, is_lit) in [(quiet, false), (lit, true)] {
            for w in group {
                if let (Some(a), Some(b)) = (place(Side::Out, w.from), place(Side::In, w.to)) {
                    draw::wire(&inside, &ink, &frame, a, b, is_lit);
                }
            }
        }
        if let (Some(pull), Some(end)) = (&state.pull, pull_end)
            && let Some(anchor) = place(pull.side, pull.end)
        {
            match pull.side {
                Side::Out => draw::pulled(&inside, &ink, &frame, anchor, end),
                Side::In => draw::pulled(&inside, &ink, &frame, end, anchor),
            }
        }
        for &i in &order {
            let n = &nodes[i];
            let chosen = state.chosen.nodes.contains(&n.id);
            draw::node(
                &inside, &look, &ink, &frame, n, &laid[i], chosen, &connected,
            );
        }

        // The focus: a ring round a port, or round a node that is not chosen (a chosen node's
        // ring shows it).
        if let Some(f) = has_focus {
            let z = frame.view.zoom;
            for (side, end, hit) in &port_hits {
                if hit.id == f
                    && let Some(at) = place(*side, *end)
                {
                    let ring = Rect::from_center_size(at, vec2(12.0, 12.0) * z);
                    crate::widgets::focus_ring(&inside, &look, ring, 6.0 * z);
                }
            }
            for (n, l) in nodes.iter().zip(&laid) {
                if id.with(("node", n.id)) == f && !state.chosen.nodes.contains(&n.id) {
                    crate::widgets::focus_ring(&inside, &look, l.rect, RADIUS * z);
                }
            }
        }

        ui.ctx().data_mut(|d| d.insert_temp(id, state.clone()));
        if let Some(view) = self.view {
            *view = state.view;
        }
        if let Some(chosen) = self.chosen {
            *chosen = state.chosen;
        }
        let mut ins = Vec::new();
        let mut outs = Vec::new();
        for (n, l) in nodes.iter().zip(&laid) {
            ins.extend(
                l.ins
                    .iter()
                    .enumerate()
                    .map(|(k, p)| (End::new(n.id, k), *p)),
            );
            outs.extend(
                l.outs
                    .iter()
                    .enumerate()
                    .map(|(k, p)| (End::new(n.id, k), *p)),
            );
        }
        GraphResponse {
            changes,
            response,
            nodes: nodes
                .iter()
                .zip(&laid)
                .map(|(n, l)| (n.id, l.rect))
                .collect(),
            ins,
            outs,
        }
    }
}

/// The side of a node a port is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Side {
    In,
    Out,
}

/// What the graph keeps between frames.
#[derive(Clone, Default)]
struct State {
    view: View,
    chosen: Chosen,
    drag: Option<NodeDrag>,
    pull: Option<Pull>,
    /// Tab was pressed in the last frame.
    tabbed: bool,
    /// Where the hand took the canvas, and the pan then.
    pan_from: Option<(Pos2, Vec2)>,
    glide: Option<Glide>,
}

/// A zoom gliding to `target` (from the keys).
#[derive(Clone, Copy)]
struct Glide {
    target: f32,
    spring: crate::motion::Spring,
}

/// The view zoomed to `zoom` (within its ends) with the screen point `at` kept where it is.
fn zoom_about(rect: Rect, rtl: bool, view: View, at: Pos2, zoom: f32) -> View {
    let zoom = if zoom.is_finite() {
        zoom.clamp(ZOOM.0, ZOOM.1)
    } else {
        view.zoom
    };
    // The graph point under `at`, along the reading line.
    let x = if rtl {
        rect.right() - at.x
    } else {
        at.x - rect.left()
    };
    let y = at.y - rect.top();
    let g = (vec2(x, y) - view.pan) / view.zoom;
    View {
        pan: vec2(x, y) - g * zoom,
        zoom,
    }
}

/// A wire being pulled from a port (`side`, `end`); `lifted` is a wire carried off an input.
#[derive(Clone)]
struct Pull {
    side: Side,
    end: End,
    lifted: Option<Wire>,
    /// Begun by a click (or Enter): a second click on a port that fits finishes it.
    by_click: bool,
}

/// A port of the app's nodes.
fn port_of<'n>(nodes: &'n [Node<'_>], side: Side, end: End) -> Option<&'n Port<'n>> {
    let n = nodes.iter().find(|n| n.id == end.node)?;
    match side {
        Side::In => n.ins.get(end.port),
        Side::Out => n.outs.get(end.port),
    }
}

/// Whether the port (`side`, `end`) takes the wire being pulled: the other side, another node,
/// the same kind (or an empty one).
fn fits(nodes: &[Node<'_>], pull: &Pull, side: Side, end: End) -> bool {
    let (Some(a), Some(b)) = (
        port_of(nodes, pull.side, pull.end),
        port_of(nodes, side, end),
    ) else {
        return false;
    };
    side != pull.side
        && end.node != pull.end.node
        && (a.kind == b.kind || a.kind.is_empty() || b.kind.is_empty())
}

/// What a pull ends in: a wire to `to` (the one an input held going, unless it takes many), or
/// the lifted wire going when it ends on nothing.
fn finish(
    pull: &Pull,
    to: Option<(Side, End)>,
    nodes: &[Node<'_>],
    wires: &[Wire],
    changes: &mut Vec<Change>,
) {
    let Some((_, end)) = to else {
        if let Some(w) = pull.lifted {
            changes.push(Change::Disconnect(w));
        }
        return;
    };
    let new = match pull.side {
        Side::Out => Wire::new(pull.end, end),
        Side::In => Wire::new(end, pull.end),
    };
    if pull.lifted == Some(new) {
        return;
    }
    if let Some(w) = pull.lifted {
        changes.push(Change::Disconnect(w));
    }
    if wires.contains(&new) {
        return;
    }
    let many = port_of(nodes, Side::In, new.to).is_some_and(|p| p.many);
    if !many {
        for w in wires
            .iter()
            .filter(|w| w.to == new.to && Some(**w) != pull.lifted)
        {
            changes.push(Change::Disconnect(*w));
        }
    }
    changes.push(Change::Connect(new));
}

/// Nodes being dragged: where the press was, and where each chosen node was then.
#[derive(Clone)]
struct NodeDrag {
    from: Pos2,
    starts: Vec<(NodeId, Pos2)>,
}

/// Where the graph is on the screen and how it is looked at.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub rect: Rect,
    pub view: View,
    pub rtl: bool,
}

impl Frame {
    /// The screen point of a graph point (its x from the reading start).
    pub fn screen(&self, p: Pos2) -> Pos2 {
        let x = self.view.pan.x + p.x * self.view.zoom;
        let y = self.rect.top() + self.view.pan.y + p.y * self.view.zoom;
        if self.rtl {
            pos2(self.rect.right() - x, y)
        } else {
            pos2(self.rect.left() + x, y)
        }
    }
    /// A move on the screen as a move in the graph's points.
    fn graph_delta(&self, delta: Vec2) -> Vec2 {
        let z = self.view.zoom;
        vec2(if self.rtl { -delta.x } else { delta.x } / z, delta.y / z)
    }
    /// +1 when the reading end is at the right.
    pub fn toward(&self) -> f32 {
        if self.rtl { -1.0 } else { 1.0 }
    }
}

/// A node on the screen: its rect and its ports' middles.
pub(super) struct Laid {
    pub rect: Rect,
    pub ins: Vec<Pos2>,
    pub outs: Vec<Pos2>,
}

/// The board's sizes, in the graph's points.
const WIDTH: f32 = 122.0;
pub(super) const HEAD: f32 = 34.0;
const ROW: f32 = 24.0;
const FIRST_ROW: f32 = 16.0;
const BELOW: f32 = 8.0;
pub(super) const RADIUS: f32 = 14.0;
/// The words: the title, and a port's name; the room at the sides and between.
pub(super) const TITLE: f32 = 12.5;
pub(super) const WORDS: f32 = 11.5;
pub(super) const PAD: f32 = 13.0;
pub(super) const TITLE_AFTER_ICON: f32 = 32.0;
const BETWEEN: f32 = 16.0;
/// A port's hit area: as every control of the kit, 24.
const PORT_HIT: f32 = 24.0;

/// Lays a node out at `at` (graph points) on the screen.
fn lay(ctx: &egui::Context, frame: &Frame, n: &Node<'_>, at: Pos2) -> Laid {
    let width_of = |text: &str, size: f32, weight: u16| {
        crate::text::set_line(
            ctx,
            text,
            &crate::text::font_at(size, weight),
            Color32::WHITE,
            None,
        )
        .width
    };
    let title_room = if n.icon.is_some() {
        TITLE_AFTER_ICON
    } else {
        PAD
    } + width_of(n.title, TITLE, 620)
        + PAD;
    let rows = n.ins.len().max(n.outs.len());
    let row_room = (0..rows)
        .map(|k| {
            let a = n.ins.get(k).map_or(0.0, |p| width_of(p.name, WORDS, 400));
            let b = n.outs.get(k).map_or(0.0, |p| width_of(p.name, WORDS, 400));
            PAD + a + BETWEEN + b + PAD
        })
        .fold(0.0, f32::max);
    let size = vec2(
        WIDTH.max(title_room).max(row_room),
        HEAD + rows as f32 * ROW + BELOW,
    );
    let z = frame.view.zoom;
    // A place that is not a number is the graph's corner.
    let number = |v: f32| if v.is_finite() { v } else { 0.0 };
    let corner = frame.screen(pos2(number(at.x), number(at.y)));
    let rect = if frame.rtl {
        Rect::from_min_size(pos2(corner.x - size.x * z, corner.y), size * z)
    } else {
        Rect::from_min_size(corner, size * z)
    };
    let (start, end) = if frame.rtl {
        (rect.right(), rect.left())
    } else {
        (rect.left(), rect.right())
    };
    let row_y = |k: usize| rect.top() + (HEAD + FIRST_ROW + k as f32 * ROW) * z;
    Laid {
        rect,
        ins: (0..n.ins.len()).map(|k| pos2(start, row_y(k))).collect(),
        outs: (0..n.outs.len()).map(|k| pos2(end, row_y(k))).collect(),
    }
}

/// The grid's pitch (a Shift+arrow moves a node by one dot) and an arrow's step.
pub(super) const PITCH: f32 = 22.0;
const NUDGE: f32 = 4.0;
/// How far the view zooms out and in, and a key's step.
const ZOOM: (f32, f32) = (0.3, 3.0);
const ZOOM_STEP: f32 = 1.25;
/// How near a pulled wire's end must come to a port to find it.
const SNAP: f32 = 18.0;
/// How near a click must be to a wire to choose it.
const WIRE_HIT: f32 = 6.0;

/// Adds `x`, or takes it away if it is there.
fn toggle<T: PartialEq>(list: &mut Vec<T>, x: T) {
    if let Some(i) = list.iter().position(|y| *y == x) {
        list.remove(i);
    } else {
        list.push(x);
    }
}

/// The keys held at the last press of a pointer button (or now).
fn pointer_modifiers(ui: &Ui) -> Modifiers {
    ui.input(|i| {
        i.events
            .iter()
            .rev()
            .find_map(|e| match e {
                egui::Event::PointerButton { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or(i.modifiers)
    })
}

/// Where a port of the app's nodes is on the screen.
fn place_in(nodes: &[Node<'_>], laid: &[Laid], side: Side, end: End) -> Option<Pos2> {
    let i = nodes.iter().position(|n| n.id == end.node)?;
    match side {
        Side::In => laid[i].ins.get(end.port).copied(),
        Side::Out => laid[i].outs.get(end.port).copied(),
    }
}
