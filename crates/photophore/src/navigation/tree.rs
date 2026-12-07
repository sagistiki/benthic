//! The tree, as drawn on the people board (row 39): folders that open by a chevron, indented
//! from the reading side; the chosen row raised, the row under the pointer washed.

use std::collections::BTreeSet;

use egui::{
    FontFamily, FontId, Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2, Widget,
    WidgetInfo, pos2, vec2,
};

use crate::icon::Icon;
use crate::layout::Piece;
use crate::palette::mix;
use crate::shape::outline;
use crate::text::{install_fonts, set_line};

const ROW: f32 = 32.0;
const STEP: f32 = 34.0;
const INDENT: f32 = 18.0;
const RADIUS: f32 = 9.6;

/// One node of a tree; the app holds them.
#[derive(Clone, Debug)]
pub struct TreeNode {
    id: String,
    icon: &'static str,
    open_icon: Option<&'static str>,
    label: String,
    children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, icon: &'static str, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            icon,
            open_icon: None,
            label: label.into(),
            children: Vec::new(),
        }
    }
    pub fn child(mut self, node: TreeNode) -> Self {
        self.children.push(node);
        self
    }
    /// The icon it shows while open (`folder-open`).
    pub fn open_icon(self, icon: &'static str) -> Self {
        Self {
            open_icon: Some(icon),
            ..self
        }
    }
}

/// Which node is chosen and which are open; the app keeps it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeState {
    pub chosen: Option<String>,
    pub open: BTreeSet<String>,
}

/// `ui.add(Tree::new(&mut state, &roots))`; its response is `changed()` when the choice changes.
pub struct Tree<'a> {
    state: &'a mut TreeState,
    roots: &'a [TreeNode],
}

/// A row as it stands: its node, its depth, the row of its parent.
struct Laid<'n> {
    node: &'n TreeNode,
    depth: usize,
    parent: Option<usize>,
}

fn lay<'n>(
    nodes: &'n [TreeNode],
    open: &BTreeSet<String>,
    depth: usize,
    parent: Option<usize>,
    out: &mut Vec<Laid<'n>>,
) {
    for node in nodes {
        let me = out.len();
        out.push(Laid {
            node,
            depth,
            parent,
        });
        if !node.children.is_empty() && open.contains(&node.id) {
            lay(&node.children, open, depth + 1, Some(me), out);
        }
    }
}

fn all_ids(nodes: &[TreeNode], out: &mut BTreeSet<String>) {
    for n in nodes {
        out.insert(n.id.clone());
        all_ids(&n.children, out);
    }
}

fn font(strong: bool) -> FontId {
    FontId::new(
        13.5,
        FontFamily::Name(
            if strong {
                "photophore-620"
            } else {
                "photophore-400"
            }
            .into(),
        ),
    )
}

impl<'a> Tree<'a> {
    pub fn new(state: &'a mut TreeState, roots: &'a [TreeNode]) -> Self {
        Self { state, roots }
    }

    fn rows(&self) -> usize {
        let mut out = Vec::new();
        lay(self.roots, &self.state.open, 0, None, &mut out);
        out.len()
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, rect: Rect) -> Response {
        install_fonts(ui.ctx());
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let mut response = ui.interact(rect, id, Sense::hover());
        // What the app no longer has is let go.
        let mut known = BTreeSet::new();
        all_ids(self.roots, &mut known);
        if self
            .state
            .chosen
            .as_ref()
            .is_some_and(|c| !known.contains(c))
        {
            self.state.chosen = None;
        }
        self.state.open.retain(|o| known.contains(o));
        let mut laid = Vec::new();
        lay(self.roots, &self.state.open, 0, None, &mut laid);
        let row_id = |n: &TreeNode| id.with(("photophore-tree", &n.id));
        // The keyboard, on the focused row.
        let focused = ui.memory(|m| m.focused());
        let at = focused.and_then(|f| laid.iter().position(|l| row_id(l.node) == f));
        let mut focus_to: Option<Id> = None;
        let mut toggle: Option<String> = None;
        let mut choose: Option<String> = None;
        if let Some(k) = at {
            let node = laid[k].node;
            let has_children = !node.children.is_empty();
            let open = self.state.open.contains(&node.id);
            let (inward, outward) = if rtl {
                (Key::ArrowLeft, Key::ArrowRight)
            } else {
                (Key::ArrowRight, Key::ArrowLeft)
            };
            let pressed = |k: Key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
            let mut arrow = false;
            if pressed(Key::ArrowDown) {
                arrow = true;
                if k + 1 < laid.len() {
                    focus_to = Some(row_id(laid[k + 1].node));
                }
            } else if pressed(Key::ArrowUp) {
                arrow = true;
                if k > 0 {
                    focus_to = Some(row_id(laid[k - 1].node));
                }
            } else if pressed(inward) {
                arrow = true;
                if has_children && !open {
                    toggle = Some(node.id.clone());
                } else if has_children && open && k + 1 < laid.len() {
                    focus_to = Some(row_id(laid[k + 1].node));
                }
            } else if pressed(outward) {
                arrow = true;
                if has_children && open {
                    toggle = Some(node.id.clone());
                } else if let Some(p) = laid[k].parent {
                    focus_to = Some(row_id(laid[p].node));
                }
            } else if pressed(Key::Enter) || pressed(Key::Space) {
                choose = Some(node.id.clone());
            }
            // (An arrow the tree answered is not also egui's: at its ends the focus stays.)
            if arrow {
                ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            }
        }
        for (i, l) in laid.iter().enumerate() {
            let node = l.node;
            let row = Rect::from_min_size(
                pos2(rect.left(), rect.top() + i as f32 * STEP),
                vec2(rect.width(), ROW),
            );
            // (Rows touch: each takes its full 34-point step to the pointer, drawn 32 high.)
            let resp = ui.interact(
                row.expand2(vec2(0.0, (STEP - ROW) / 2.0)),
                row_id(node),
                Sense::click(),
            );
            let chosen = self.state.chosen.as_deref() == Some(node.id.as_str());
            let open = self.state.open.contains(&node.id);
            let mut behind = t.surface;
            if chosen {
                behind = mix(mix(t.surface, t.bg, 0.6), t.raised, look.night);
            } else if resp.hovered() {
                behind = mix(t.surface, t.text, 0.07);
            }
            if chosen || resp.hovered() {
                ui.painter().add(egui::Shape::convex_polygon(
                    outline(row, RADIUS, look.softness),
                    behind,
                    Stroke::NONE,
                ));
            }
            // From the start side: the chevron, the icon, the label.
            let x = 10.0 + l.depth as f32 * INDENT;
            let at = |from: f32| {
                if rtl {
                    row.right() - from
                } else {
                    row.left() + from
                }
            };
            let chevron =
                Rect::from_center_size(pos2(at(x + 5.0), row.center().y), Vec2::splat(20.0));
            if !node.children.is_empty() {
                let name = if open {
                    "chevron-down"
                } else if rtl {
                    "chevron-left"
                } else {
                    "chevron-right"
                };
                Icon::new(name).paint_on(
                    ui.painter(),
                    Rect::from_center_size(chevron.center(), Vec2::splat(12.0)),
                    t.muted,
                    false,
                );
            }
            let icon = if open {
                node.open_icon.unwrap_or(node.icon)
            } else {
                node.icon
            };
            Icon::new(icon).paint_on(
                ui.painter(),
                Rect::from_center_size(pos2(at(x + 24.0), row.center().y), Vec2::splat(16.0)),
                if chosen { t.text } else { t.muted },
                false,
            );
            let line = set_line(ui.ctx(), &node.label, &font(chosen), t.text, None);
            let start = at(x + 38.0);
            let room = (row.width() - x - 38.0 - 8.0).max(0.0);
            let left = if rtl { start - line.width } else { start };
            let top = row.center().y - line.height / 2.0;
            let clip_left = if rtl { start - room } else { start };
            let clip = Rect::from_min_size(pos2(clip_left, top), vec2(room, line.height.max(1.0)));
            let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(clip));
            for (dx, galley) in line.runs.iter().filter(|(_, g)| g.num_vertices > 0) {
                painter.galley(pos2(left + dx, top), galley.clone(), t.text);
            }
            crate::record::line(
                ui.ctx(),
                pos2(left, top),
                &line,
                t.text,
                Some(behind),
                13.5,
                chosen,
                room,
            );
            if resp.has_focus() {
                crate::widgets::focus_ring(ui, &look, row, RADIUS);
            }
            if resp.clicked() {
                let on_chevron = !node.children.is_empty()
                    && resp
                        .interact_pointer_pos()
                        .is_some_and(|p| chevron.contains(p));
                if on_chevron {
                    toggle = Some(node.id.clone());
                } else {
                    choose = Some(node.id.clone());
                }
            }
            let label = node.label.clone();
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::TreeItem, true, label.clone()));
            // Screen readers hear its level, whether it is open, and whether it is chosen.
            let (depth, has_children) = (l.depth, !node.children.is_empty());
            ui.ctx().accesskit_node_builder(resp.id, |n| {
                n.set_level(depth + 1);
                if has_children {
                    n.set_expanded(open);
                }
                n.set_selected(chosen);
            });
        }
        if let Some(o) = toggle
            && !self.state.open.remove(&o)
        {
            self.state.open.insert(o);
        }
        if let Some(c) = choose
            && self.state.chosen.as_deref() != Some(c.as_str())
        {
            self.state.chosen = Some(c);
            response.mark_changed();
        }
        if let Some(f) = focus_to {
            ui.memory_mut(|m| {
                m.request_focus(f);
                m.move_focus(egui::FocusDirection::None);
            });
        }
        response
    }
}

impl Widget for Tree<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let rows = self.rows();
        let height = (rows as f32 * STEP - (STEP - ROW)).max(0.0);
        let (id, rect) = crate::widgets::place(ui, vec2(ui.available_width(), height));
        self.draw(ui, id, rect)
    }
}

impl Piece for Tree<'_> {
    fn measure(&mut self, _ui: &Ui, _id: Id, max: Vec2) -> Vec2 {
        let rows = self.rows();
        vec2(
            if max.x.is_finite() { max.x } else { 240.0 },
            (rows as f32 * STEP - (STEP - ROW)).max(0.0),
        )
    }
    fn show(&mut self, ui: &mut Ui, id: Id, rect: Rect) {
        let _ = self.draw(ui, id, rect);
    }
}
