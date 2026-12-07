//! Dragging to reorder (Lift, row 62): a list of the app's rows, each a card with a grip at
//! its start. The held row rises off the list (a shadow, a touch larger) and follows the
//! pointer; the others slide aside on the spring; letting go settles it in its place.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use egui::accesskit::Role;
use egui::emath::TSTransform;
use egui::{
    Align, Color32, Id, Key, LayerId, Layout, Modifiers, Rect, Response, Sense, Shape, Stroke, Ui,
    UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use crate::motion::{Spring, as_set};
use crate::palette::mix;
use crate::shape::outline;
use crate::widgets::focus_ring;

/// A row's least height, the room between rows, and where things sit from the row's start.
const ROW: f32 = 32.0;
const GAP: f32 = 6.0;
const GRIP_AT: f32 = 16.0;
const GRIP_SIZE: f32 = 14.0;
const GRIP_ROOM: f32 = 32.0;
const CONTENT_AT: f32 = 34.0;
const END_ROOM: f32 = 12.0;
/// Above and below the content of a row taller than `ROW`.
const ROW_PAD: f32 = 6.0;

/// A row: its value's hash, and which of the equal ones it is.
type RowKey = (u64, u32);

/// What a list keeps between frames.
#[derive(Clone, Default)]
struct Kept {
    /// Each row's content, as tall as it was last drawn.
    heights: HashMap<RowKey, f32>,
    /// Each row's top, below the list's top, on its spring.
    tops: HashMap<RowKey, Spring>,
    /// How far each row is lifted (0 resting, 1 held).
    lift: HashMap<RowKey, Spring>,
    drag: Option<Drag>,
    /// A drag put back with Escape: nothing until the pointer is let go.
    cancelled: bool,
    /// What a screen reader is told of the last move, and when.
    said: Option<(String, f64, u64)>,
    /// How many moves have been said: each its own alert, so readers say it anew.
    said_nr: u64,
    /// The rows' keys last frame, to follow each row when the app changes the list.
    keys: Vec<RowKey>,
}

/// Rows held still near a scroll area's edge scroll it: within this far, up to this fast.
const EDGE: f32 = 28.0;
const EDGE_SPEED: f32 = 700.0;

/// How long the words of a move stay for screen readers (seconds).
const SAID_FOR: f64 = 2.0;

#[derive(Clone, Copy)]
struct Drag {
    key: RowKey,
    /// The pointer below the row's top when it was pressed.
    grab: f32,
    /// The row's top below the list's, and how fast it moves.
    y: f32,
    v: f32,
}

/// `Reorder::new(&mut cues).show(ui, |ui, cue| { ui.add(Text::new(&cue.name)); })`: the rows
/// in the order of `items`, which a drag changes. Its response is `changed()` when it did.
pub struct Reorder<'a, T> {
    items: &'a mut Vec<T>,
    whole_row: bool,
    salt: Option<u64>,
    announce: Option<Words<'a>>,
    grip_label: Option<Label<'a, T>>,
}

/// The app's words for a move (place and count, from 1) and a grip's name.
type Words<'a> = Box<dyn Fn(usize, usize) -> String + 'a>;
type Label<'a, T> = Box<dyn Fn(&T) -> String + 'a>;

impl<'a, T: Hash> Reorder<'a, T> {
    pub fn new(items: &'a mut Vec<T>) -> Self {
        Self {
            items,
            whole_row: false,
            salt: None,
            announce: None,
            grip_label: None,
        }
    }
    /// Drag a row from anywhere on it, not only by its grip.
    pub fn whole_row(self, whole_row: bool) -> Self {
        Self { whole_row, ..self }
    }
    /// What screen readers hear when a row has moved, from its place and the count (both from
    /// 1): "Moved to place 3 of 4" unless the app says it in its own words.
    pub fn announce(self, words: impl Fn(usize, usize) -> String + 'a) -> Self {
        Self {
            announce: Some(Box::new(words)),
            ..self
        }
    }
    /// The name of a row's grip for screen readers: "Move" unless the app names it.
    pub fn grip_label(self, label: impl Fn(&T) -> String + 'a) -> Self {
        Self {
            grip_label: Some(Box::new(label)),
            ..self
        }
    }
    /// A lasting name, for a list whose place among its neighbours changes.
    pub fn id_salt(self, salt: impl Hash) -> Self {
        Self {
            salt: Some(hashed(&salt)),
            ..self
        }
    }

    pub fn show(self, ui: &mut Ui, mut add: impl FnMut(&mut Ui, &T)) -> Response {
        let id = match self.salt {
            Some(salt) => ui.make_persistent_id(salt),
            None => {
                let id = ui.next_auto_id().with("photophore-reorder");
                ui.skip_ahead_auto_ids(1);
                id
            }
        };
        let items = self.items;
        let ctx = ui.ctx().clone();
        let look = crate::look(ui);
        let t = look.tokens;
        let rtl = look.rtl;
        let dt = ctx.input(|i| i.stable_dt).clamp(1e-3, 0.05);
        let travel = as_set(ui, look.character.travel());
        let touch = as_set(ui, look.character.touch());
        let origin = ui.available_rect_before_wrap().min;
        let width = ui.available_width().max(GRIP_ROOM + END_ROOM);
        let mut kept: Kept = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let mut changed = false;

        let mut keys = row_keys(items);
        if !kept.keys.is_empty() && kept.keys != keys {
            // The app changed the list: each row keeps its place, lift and height (and the
            // held row stays held), matched by its order among the rows, not its key alone.
            let old = std::mem::take(&mut kept.keys);
            realign(&mut kept, &old, &keys);
        }
        // A page leaving draws the list as it was and takes nothing.
        let inert = crate::motion::pages::is_inert(ui);
        let live: HashSet<RowKey> = keys.iter().copied().collect();
        kept.heights.retain(|k, _| live.contains(k));
        kept.tops.retain(|k, _| live.contains(k));
        kept.lift.retain(|k, _| live.contains(k));
        if kept.drag.is_some_and(|d| !keys.contains(&d.key)) {
            kept.drag = None;
        }
        let (down, pointer) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.interact_pos()));
        // Escape puts a held row back, and is the drag's: a dialog around stays open.
        let escape = !inert
            && kept.drag.is_some()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let reduced = crate::theme(&ctx).reduced_motion;
        if !down {
            kept.cancelled = false;
        }
        let grip_id = |k: &RowKey| id.with(("photophore-reorder-grip", k));
        let mut moved_to = None;

        // ---- Alt+Up and Alt+Down move the row whose grip has the focus ----
        if !inert
            && kept.drag.is_none()
            && let Some(from) = keys
                .iter()
                .position(|k| ctx.memory(|m| m.has_focus(grip_id(k))))
        {
            let (up, down) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::ALT, Key::ArrowUp),
                    i.consume_key(Modifiers::ALT, Key::ArrowDown),
                )
            });
            let to = if up && from > 0 {
                Some(from - 1)
            } else if down && from + 1 < items.len() {
                Some(from + 1)
            } else {
                None
            };
            if let Some(to) = to {
                items.swap(from, to);
                let old = std::mem::replace(&mut keys, row_keys(items));
                carry_over(&mut kept, &old, &keys, from, to);
                // The focus goes with the row (an equal neighbour's key is now its own).
                ctx.memory_mut(|m| m.request_focus(grip_id(&keys[to])));
                changed = true;
                moved_to = Some(to);
            }
        }

        // ---- The held row: let go, put back, or following the pointer ----
        if let Some(mut d) = kept.drag.filter(|_| !inert) {
            if escape {
                kept.drag = None;
                kept.cancelled = true;
                kept.tops.insert(d.key, Spring { x: d.y, v: d.v });
            } else if !down {
                kept.drag = None;
                let order = shown(&keys, &kept.heights, Some(d));
                let to = order.iter().position(|&i| keys[i] == d.key);
                let from = keys.iter().position(|k| *k == d.key);
                let mut landed = d.key;
                if let (Some(from), Some(to)) = (from, to)
                    && from != to
                {
                    let item = items.remove(from);
                    items.insert(to, item);
                    let old = std::mem::replace(&mut keys, row_keys(items));
                    carry_over(&mut kept, &old, &keys, from, to);
                    landed = keys[to];
                    changed = true;
                    moved_to = Some(to);
                }
                kept.tops.insert(landed, Spring { x: d.y, v: d.v });
            } else if let Some(p) = pointer {
                let y = p.y - origin.y - d.grab;
                d.v = 0.5 * d.v + 0.5 * (y - d.y) / dt;
                d.y = y;
                kept.drag = Some(d);
                // Held near the edge of what shows: a scroll area around scrolls on.
                let clip = ui.clip_rect();
                let near = if p.y > clip.bottom() - EDGE {
                    -((p.y - (clip.bottom() - EDGE)) / EDGE).min(1.0)
                } else if p.y < clip.top() + EDGE {
                    ((clip.top() + EDGE - p.y) / EDGE).min(1.0)
                } else {
                    0.0
                };
                // Only a real scroll area around (not pages that only call themselves one):
                // egui's scroll goes to whichever scroll area ends next.
                let in_scroll = ui.stack().iter().any(|frame| {
                    frame.kind() == Some(egui::UiKind::ScrollArea)
                        && !frame.tags().contains(crate::motion::pages::PAGES)
                });
                if near != 0.0 && in_scroll {
                    ui.scroll_with_delta_animation(
                        vec2(0.0, near * EDGE_SPEED * dt),
                        egui::style::ScrollAnimation::none(),
                    );
                    ctx.request_repaint();
                }
            }
        }

        // ---- Where each row goes ----
        let order = shown(&keys, &kept.heights, kept.drag);
        let height_of = |k: &RowKey| row_height(&kept.heights, k);
        let mut target = HashMap::new();
        let mut y = 0.0;
        for &i in &order {
            target.insert(keys[i], y);
            y += height_of(&keys[i]) + GAP;
        }
        let total = (y - GAP).max(0.0);
        let held = kept.drag.map(|d| d.key);
        let mut moving = false;
        for k in &keys {
            if let Some(d) = kept.drag.filter(|d| d.key == *k) {
                kept.tops.insert(*k, Spring { x: d.y, v: d.v });
            } else {
                let to = target.get(k).copied().unwrap_or(0.0);
                let s = kept.tops.entry(*k).or_insert(Spring::at(to));
                if reduced {
                    // Reduced motion: each row is at its place at once.
                    *s = Spring::at(to);
                } else {
                    moving |= !s.step(to, dt, travel);
                }
            }
            let up = if held == Some(*k) { 1.0 } else { 0.0 };
            let s = kept.lift.entry(*k).or_insert(Spring::at(0.0));
            moving |= !s.step(up, dt, touch);
        }
        kept.lift.retain(|_, s| *s != Spring::at(0.0));

        // ---- The rows ----
        let fill = mix(t.surface, t.text, 0.03);
        let mut heights = HashMap::new();
        let mut lifted = Vec::new();
        for (i, k) in keys.iter().enumerate() {
            let lift = kept.lift.get(k).map_or(0.0, |s| s.x);
            let top = kept.tops.get(k).map_or(0.0, |s| s.x);
            let rect =
                Rect::from_min_size(pos2(origin.x, origin.y + top), vec2(width, height_of(k)));
            // The grip (or the whole row) takes the drag, where the row rests.
            let handle = if self.whole_row {
                rect
            } else if rtl {
                Rect::from_x_y_ranges(rect.right() - GRIP_ROOM..=rect.right(), rect.y_range())
            } else {
                Rect::from_x_y_ranges(rect.left()..=rect.left() + GRIP_ROOM, rect.y_range())
            };
            let grip = ui.interact(handle, grip_id(k), Sense::click_and_drag());
            let name = self.grip_label.as_ref().map_or_else(
                || format!("Move row {} of {}", i + 1, items.len()),
                |label| label(&items[i]),
            );
            grip.widget_info(|| WidgetInfo::labeled(Role::Button, true, name.clone()));
            if grip.has_focus() {
                focus_ring(ui, &look, rect, 8.0);
            }
            if grip.drag_started()
                && !inert
                && kept.drag.is_none()
                && !kept.cancelled
                && let Some(pressed) = ctx.input(|i| i.pointer.press_origin())
            {
                let grab = pressed.y - (origin.y + top);
                kept.drag = Some(Drag {
                    key: *k,
                    grab,
                    y: top,
                    v: 0.0,
                });
                moving = true;
            }
            if lift > 1e-3 {
                lifted.push((i, *k, rect, lift));
                continue;
            }
            let content = kept.heights.get(k).copied();
            let h = row(
                ui, id, *k, rect, content, 0.0, fill, &look, &items[i], &mut add,
            );
            heights.insert(*k, h);
        }
        // The lifted rows, each in a layer of its own over the list, a touch larger.
        for (i, k, rect, lift) in lifted {
            // Reduced motion: no rise and no growing; the shadow and the fill still show it.
            let grow = if reduced { 0.0 } else { lift };
            let rect = rect.translate(vec2(0.0, -4.0 * grow));
            let layer = LayerId::new(ui.layer_id().order, id.with(("photophore-reorder-held", k)));
            ctx.set_sublayer(ui.layer_id(), layer);
            let c = rect.center().to_vec2();
            ctx.set_transform_layer(
                layer,
                TSTransform::from_translation(c)
                    * TSTransform::from_scaling(1.0 + 0.03 * grow)
                    * TSTransform::from_translation(-c),
            );
            let mut over = ui.new_child(UiBuilder::new().layer_id(layer).max_rect(rect));
            let content = kept.heights.get(&k).copied();
            let h = row(
                &mut over, id, k, rect, content, lift, fill, &look, &items[i], &mut add,
            );
            heights.insert(k, h);
        }
        if heights != kept.heights {
            moving = true;
        }
        // The words of the last move, for screen readers.
        let now = ctx.input(|i| i.time);
        if let Some(to) = moved_to {
            let words = match &self.announce {
                Some(words) => words(to + 1, items.len()),
                None => format!("Moved to place {} of {}", to + 1, items.len()),
            };
            kept.said_nr += 1;
            kept.said = Some((words, now, kept.said_nr));
        }
        if let Some((words, at, nr)) = kept.said.clone() {
            if now - at < SAID_FOR {
                let alert = ui.interact(
                    Rect::from_min_size(origin, Vec2::ZERO),
                    id.with(("photophore-reorder-said", nr)),
                    Sense::hover(),
                );
                alert.widget_info(|| WidgetInfo::labeled(Role::Alert, true, words.clone()));
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(SAID_FOR));
            } else {
                kept.said = None;
            }
        }
        kept.heights = heights;
        if moving {
            ctx.request_repaint();
        }
        kept.keys = keys;
        ctx.data_mut(|d| d.insert_temp(id, kept));
        let mut response = ui.allocate_rect(
            Rect::from_min_size(origin, vec2(width, total)),
            Sense::hover(),
        );
        if changed {
            response.mark_changed();
        }
        response
    }
}

/// A row the kit moved from `from` to `to` keeps its place, lift and height (by place, so an
/// equal neighbour's key, which it now has, carries them).
fn carry_over(kept: &mut Kept, old: &[RowKey], new: &[RowKey], from: usize, to: usize) {
    let moved = |i: usize| {
        if i == from {
            to
        } else if from < to && i > from && i <= to {
            i - 1
        } else if to < from && i >= to && i < from {
            i + 1
        } else {
            i
        }
    };
    let remap = |map: &HashMap<RowKey, Spring>| {
        old.iter()
            .enumerate()
            .filter_map(|(i, k)| Some((new[moved(i)], *map.get(k)?)))
            .collect::<HashMap<_, _>>()
    };
    kept.tops = remap(&kept.tops);
    kept.lift = remap(&kept.lift);
    kept.heights = old
        .iter()
        .enumerate()
        .filter_map(|(i, k)| Some((new[moved(i)], *kept.heights.get(k)?)))
        .collect();
}

/// The app changed the list: matches the rows before and after by the longest run of hashes in
/// order (from the end, so a row put in front of its twin is the new one) and carries each
/// matched row's place, lift and height, and the drag, to its new key.
fn realign(kept: &mut Kept, old: &[RowKey], new: &[RowKey]) {
    let (n, m) = (old.len(), new.len());
    let mut to_new: HashMap<RowKey, RowKey> = HashMap::new();
    if n * m <= 250_000 {
        // lcs[i][j]: the longest common run of old[i..] and new[j..].
        let mut lcs = vec![vec![0u32; m + 1]; n + 1];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                lcs[i][j] = if old[i].0 == new[j].0 {
                    lcs[i + 1][j + 1] + 1
                } else {
                    lcs[i + 1][j].max(lcs[i][j + 1])
                };
            }
        }
        // Walk it, preferring to match a row with the later of equal rows.
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if old[i].0 == new[j].0
                && lcs[i][j] == lcs[i + 1][j + 1] + 1
                && lcs[i][j + 1] < lcs[i][j]
            {
                to_new.insert(old[i], new[j]);
                i += 1;
                j += 1;
            } else if lcs[i][j + 1] >= lcs[i + 1][j] {
                j += 1;
            } else {
                i += 1;
            }
        }
    }
    // A row the walk left out keeps its own key when that is still in the list: only equal
    // rows (one hash, several keys) need the walk to tell them apart. (Past the walk's size,
    // every row keeps its key.)
    let in_new: HashSet<RowKey> = new.iter().copied().collect();
    let taken: HashSet<RowKey> = to_new.values().copied().collect();
    for k in old {
        if !to_new.contains_key(k) && in_new.contains(k) && !taken.contains(k) {
            to_new.insert(*k, *k);
        }
    }
    let carry = |map: &HashMap<RowKey, Spring>| {
        map.iter()
            .filter_map(|(k, v)| Some((*to_new.get(k)?, *v)))
            .collect::<HashMap<_, _>>()
    };
    kept.tops = carry(&kept.tops);
    kept.lift = carry(&kept.lift);
    kept.heights = kept
        .heights
        .iter()
        .filter_map(|(k, v)| Some((*to_new.get(k)?, *v)))
        .collect();
    kept.drag = kept.drag.and_then(|d| {
        Some(Drag {
            key: *to_new.get(&d.key)?,
            ..d
        })
    });
}

/// Each row's key: its hash, and which of the equal ones it is.
fn row_keys<T: Hash>(items: &[T]) -> Vec<RowKey> {
    let mut seen: HashMap<u64, u32> = HashMap::new();
    items
        .iter()
        .map(|item| {
            let h = hashed(item);
            let n = seen.entry(h).or_insert(0);
            *n += 1;
            (h, *n - 1)
        })
        .collect()
}

fn hashed<T: Hash + ?Sized>(v: &T) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// A row's height: its content and some room, at least `ROW`.
fn row_height(content: &HashMap<RowKey, f32>, k: &RowKey) -> f32 {
    content.get(k).map_or(ROW, |h| (h + 2.0 * ROW_PAD).max(ROW))
}

/// The order shown: the items', with a held row put in the place nearest it.
fn shown(keys: &[RowKey], heights: &HashMap<RowKey, f32>, drag: Option<Drag>) -> Vec<usize> {
    let height_of = |k: &RowKey| row_height(heights, k);
    let Some(d) = drag else {
        return (0..keys.len()).collect();
    };
    let Some(held) = keys.iter().position(|k| *k == d.key) else {
        return (0..keys.len()).collect();
    };
    let mut order: Vec<usize> = (0..keys.len()).filter(|&i| i != held).collect();
    // The place whose top (the held row put there) is nearest the held row's top.
    let mut y = 0.0;
    let mut slot = 0;
    let mut nearest = f32::INFINITY;
    for s in 0..=order.len() {
        if (y - d.y).abs() < nearest {
            nearest = (y - d.y).abs();
            slot = s;
        }
        if let Some(&i) = order.get(s) {
            y += height_of(&keys[i]) + GAP;
        }
    }
    order.insert(slot, held);
    order
}

/// Draws one row (its shadow when lifted, the card, the grip, the app's content, in the middle
/// by its height last time) and returns its content's height.
#[allow(clippy::too_many_arguments)]
fn row<T>(
    ui: &mut Ui,
    id: Id,
    key: RowKey,
    rect: Rect,
    content_height: Option<f32>,
    lift: f32,
    fill: Color32,
    look: &crate::theme::Look,
    item: &T,
    add: &mut impl FnMut(&mut Ui, &T),
) -> f32 {
    let t = look.tokens;
    let painter = ui.painter().clone();
    if lift > 0.0 {
        painter.add(Shape::convex_polygon(
            outline(
                rect.translate(vec2(0.0, 6.0 * lift)).expand(2.0 * lift),
                10.0,
                look.softness,
            ),
            Color32::BLACK.gamma_multiply(0.28 * lift),
            Stroke::NONE,
        ));
    }
    painter.add(Shape::convex_polygon(
        outline(rect, 8.0, look.softness),
        mix(fill, t.text, 0.06 * lift),
        Stroke::new(1.0, t.line),
    ));
    let grip_x = if look.rtl {
        rect.right() - GRIP_AT
    } else {
        rect.left() + GRIP_AT
    };
    crate::icon::Icon::new("grip").paint_on(
        &painter,
        Rect::from_center_size(pos2(grip_x, rect.center().y), Vec2::splat(GRIP_SIZE)),
        t.muted,
        false,
    );
    let tall = content_height.unwrap_or(0.0);
    let top = rect.center().y - tall / 2.0;
    let y = top..=rect.bottom().max(top + tall);
    let content = if look.rtl {
        Rect::from_x_y_ranges(rect.left() + END_ROOM..=rect.right() - CONTENT_AT, y)
    } else {
        Rect::from_x_y_ranges(rect.left() + CONTENT_AT..=rect.right() - END_ROOM, y)
    };
    // Top-aligned, so the content is as tall as it is (not the row).
    let layout = if look.rtl {
        Layout::right_to_left(Align::Min)
    } else {
        Layout::left_to_right(Align::Min)
    };
    let mut inside = ui.new_child(
        UiBuilder::new()
            // The same Ui (and its widgets' state) whether the row rests or is lifted.
            .scope_id(id.with(("photophore-reorder-row", key)))
            .max_rect(content)
            .layout(layout),
    );
    add(&mut inside, item);
    inside.min_rect().height()
}
