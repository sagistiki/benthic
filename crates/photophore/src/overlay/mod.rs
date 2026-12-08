//! What floats over the page: menus, the select's list, dialogs. Placed beside what opened
//! them, opened and closed by id, drawn in egui's foreground with the theme's arrival, and
//! modal when asked (the page dims and takes no clicks or focus).

mod combobox;
mod dialog;
pub(crate) mod menu;
pub(crate) mod palette;
mod place;
mod popover;
mod select;
mod sheet;

pub use combobox::Combobox;
pub use dialog::{Answer, Dialog};
pub use menu::{Menu, MenuItem, context_menu, dropdown, menu_id};
pub(crate) use menu::{open_menu, show_menu};
pub use palette::{Command, CommandPalette};
pub use place::{Side, place};
pub use popover::{Popover, popover_id};
pub use select::Select;
pub use sheet::Sheet;

use egui::emath::TSTransform;
use egui::{Area, Color32, Context, Id, LayerId, Order, Rect, Response, Sense, Ui};

use crate::motion::spring_from;

/// What kind of floating thing an entry is: opening a menu closes the other menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Other,
    Menu,
}

#[derive(Clone, Copy, Debug)]
struct Entry {
    id: Id,
    opener: Option<Id>,
    kind: Kind,
    /// Which opening this is: the arrival starts again on each.
    generation: u64,
    /// The last frame it was drawn in (or opened in).
    seen: u64,
    /// Whether it was last drawn modal.
    modal: bool,
}

#[derive(Clone, Default)]
struct Opened {
    list: Vec<Entry>,
    generation: u64,
}

fn key() -> Id {
    Id::unique("photophore-overlays")
}

fn frame(ctx: &Context) -> u64 {
    ctx.cumulative_frame_nr()
}

pub(crate) fn open_as(ctx: &Context, id: Id, opener: Option<Id>, kind: Kind) {
    let now = frame(ctx);
    // What opens now owns the focus: a give-back still waiting is dropped.
    ctx.data_mut(|d| d.remove::<GiveBack>(give_back_key()));
    ctx.data_mut(|d| {
        let mut opened = d.get_temp::<Opened>(key()).unwrap_or_default();
        if !opened.list.iter().any(|e| e.id == id) {
            opened.generation += 1;
            let generation = opened.generation;
            opened.list.push(Entry {
                id,
                opener,
                kind,
                generation,
                seen: now,
                modal: false,
            });
        }
        d.insert_temp(key(), opened);
    });
    ctx.request_repaint();
}

/// Opens the floating thing with `id`; it shows wherever it is drawn.
pub fn open(ctx: &Context, id: Id) {
    open_as(ctx, id, None, Kind::Other);
}

/// Opens it, remembering what opened it: the focus goes back there when it closes.
pub fn open_from(ctx: &Context, id: Id, opener: Id) {
    open_as(ctx, id, Some(opener), Kind::Other);
}

/// Closes it; the focus goes back to what opened it.
pub fn close(ctx: &Context, id: Id) {
    if let Some(opener) = remove(ctx, id).and_then(|e| e.opener) {
        give_focus_back(ctx, opener);
    }
    ctx.request_repaint();
}

/// Closes it without moving the focus (it closes because something modal now covers it).
pub(crate) fn close_quietly(ctx: &Context, id: Id) {
    let _ = remove(ctx, id);
    ctx.request_repaint();
}

/// What opened it (the focus goes back there when it closes).
pub(crate) fn set_opener(ctx: &Context, id: Id, opener: Option<Id>) {
    ctx.data_mut(|d| {
        let mut opened = d.get_temp::<Opened>(key()).unwrap_or_default();
        for e in opened.list.iter_mut().filter(|e| e.id == id) {
            e.opener = opener;
        }
        d.insert_temp(key(), opened);
    });
}

/// Whether it stands under something modal opened after it (it should close).
pub(crate) fn under_modal(ctx: &Context, id: Id) -> bool {
    let layer = LayerId::new(Order::Foreground, id);
    ctx.memory(|m| m.areas().visible_last_frame(&layer) && !m.allows_interaction(layer))
}

/// The focus going back to what opened a closed thing. On the frame a modal thing closes,
/// egui still keeps its dimmed page as the modal layer and drops a request for anything under
/// it; so the request is made again, once a frame, until it holds (or twelve frames pass).
/// Anything opened in the meantime takes the focus instead.
#[derive(Clone, Copy)]
struct GiveBack {
    to: Id,
    frame: u64,
    tries: u8,
}

fn give_back_key() -> Id {
    Id::unique("photophore-give-back")
}

fn give_focus_back(ctx: &Context, to: Id) {
    ctx.memory_mut(|m| m.request_focus(to));
    let now = frame(ctx);
    ctx.data_mut(|d| {
        d.insert_temp(
            give_back_key(),
            GiveBack {
                to,
                frame: now,
                tries: 0,
            },
        )
    });
}

/// The focus a closing thing is about to give back, taken over (the palette, opening over a
/// menu it closes, gives the focus back to the menu's opener when it closes itself).
pub(crate) fn take_give_back(ctx: &Context) -> Option<Id> {
    ctx.data_mut(|d| {
        let g = d.get_temp::<GiveBack>(give_back_key());
        d.remove::<GiveBack>(give_back_key());
        g.map(|g| g.to)
    })
}

/// Once a frame (from `is_open`, which every floating thing asks): ask again until it holds.
fn settle_focus(ctx: &Context) {
    let now = frame(ctx);
    let Some(mut g) = ctx.data(|d| d.get_temp::<GiveBack>(give_back_key())) else {
        return;
    };
    if g.frame == now {
        return;
    }
    // Done when it holds, after twelve frames, or when the focus went elsewhere by the
    // person's own hand (a click on a field): only a focus egui dropped is asked for again.
    let elsewhere = ctx.memory(|m| m.focused().is_some_and(|f| f != g.to));
    if ctx.memory(|m| m.has_focus(g.to)) || g.tries >= 12 || elsewhere {
        ctx.data_mut(|d| d.remove::<GiveBack>(give_back_key()));
        return;
    }
    g.frame = now;
    g.tries += 1;
    ctx.memory_mut(|m| m.request_focus(g.to));
    ctx.data_mut(|d| d.insert_temp(give_back_key(), g));
}

fn remove(ctx: &Context, id: Id) -> Option<Entry> {
    leave(ctx, id);
    ctx.data_mut(|d| {
        let mut opened = d.get_temp::<Opened>(key()).unwrap_or_default();
        let gone = opened
            .list
            .iter()
            .position(|e| e.id == id)
            .map(|i| opened.list.remove(i));
        d.insert_temp(key(), opened);
        gone
    })
}

/// Whether it is open. Something open that was not drawn in the last frame (what opened it
/// is gone) counts as closed.
pub fn is_open(ctx: &Context, id: Id) -> bool {
    settle_focus(ctx);
    let now = frame(ctx);
    let entry = ctx.data(|d| {
        d.get_temp::<Opened>(key())
            .and_then(|o| o.list.iter().find(|e| e.id == id).copied())
    });
    match entry {
        Some(e) if now.saturating_sub(e.seen) <= 1 => true,
        Some(_) => {
            ctx.data_mut(|d| {
                let mut opened = d.get_temp::<Opened>(key()).unwrap_or_default();
                opened.list.retain(|e| e.id != id);
                d.insert_temp(key(), opened);
            });
            false
        }
        None => false,
    }
}

/// Opens it if closed, closes it if open.
pub fn toggle(ctx: &Context, id: Id) {
    if is_open(ctx, id) {
        close(ctx, id);
    } else {
        open(ctx, id);
    }
}

/// The open things of `kind`, oldest first.
pub(crate) fn open_of(ctx: &Context, kind: Kind) -> Vec<Id> {
    ctx.data(|d| {
        d.get_temp::<Opened>(key())
            .map(|o| {
                o.list
                    .iter()
                    .filter(|e| e.kind == kind)
                    .map(|e| e.id)
                    .collect()
            })
            .unwrap_or_default()
    })
}

fn seen(ctx: &Context, id: Id, modal: bool) -> u64 {
    let now = frame(ctx);
    ctx.data_mut(|d| {
        let mut opened = d.get_temp::<Opened>(key()).unwrap_or_default();
        let mut generation = 0;
        for e in opened.list.iter_mut().filter(|e| e.id == id) {
            e.seen = now;
            e.modal = modal;
            generation = e.generation;
        }
        d.insert_temp(key(), opened);
        generation
    })
}

/// The open things that are not modal (menus, lists, months, popovers), but `id`.
pub(crate) fn open_floating_but(ctx: &Context, id: Id) -> Vec<Id> {
    ctx.data(|d| {
        d.get_temp::<Opened>(key())
            .map(|o| {
                o.list
                    .iter()
                    .filter(|e| e.id != id && !e.modal)
                    .map(|e| e.id)
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Which opening of `id` this is (0 when it is not open).
pub(crate) fn generation(ctx: &Context, id: Id) -> u64 {
    ctx.data(|d| {
        d.get_temp::<Opened>(key())
            .and_then(|o| o.list.iter().find(|e| e.id == id).map(|e| e.generation))
    })
    .unwrap_or(0)
}

/// Whether the pointer was pressed this frame somewhere in neither `rect` nor `anchor`.
pub fn clicked_outside(ctx: &Context, rect: Rect, anchor: Rect) -> bool {
    ctx.input(|i| {
        i.pointer.any_pressed()
            && i.pointer
                .press_origin()
                .is_some_and(|p| !rect.contains(p) && !anchor.contains(p))
    })
}

/// The page under a modal thing dims by this much (black), by night and by day.
fn scrim_alpha(night: f32) -> f32 {
    (96.0 + (150.0 - 96.0) * night) / 255.0
}

/// Draws a floating thing with `id` at `rect` in egui's foreground: it arrives with the
/// theme's `arrive` spring, fading in and growing from 0.96 about its top middle (only
/// fading with reduced motion). With `modal`, the page under it dims and takes no clicks
/// or focus. `add` draws what is in it, its own surface included.
pub fn show_floating(
    ctx: &Context,
    id: Id,
    rect: Rect,
    modal: bool,
    add: impl FnOnce(&mut Ui),
) -> Response {
    show_floating_as(ctx, id, rect, modal, Arrival::Grow, add)
}

/// How a floating thing arrives (with reduced motion, every one only fades).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Arrival {
    /// Grows from 0.96 about its top middle.
    Grow,
    /// Slides in from this far off, sideways (a sheet from the reading end).
    Slide(f32),
}

// ---------- Morph (glass, Sagi's pick 5.2) ----------

/// A floating thing in glass growing out of what opened it: the opener's rect, and how far
/// along it is (0 at the opener, 1 where it stands; past 1 when the spring overshoots). Its
/// glass is drawn there (`surface::floating`), and its content clipped to that glass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Morphing {
    pub from: Rect,
    pub o: f32,
    /// The radius its glass was drawn with (set by the surface), for going back.
    pub radius: f32,
}

/// The glass rect of a morph at `o`, between the opener and where it stands.
pub(crate) fn morph_rect(from: Rect, to: Rect, o: f32) -> Rect {
    Rect::from_min_max(
        from.min + (to.min - from.min) * o,
        from.max + (to.max - from.max) * o,
    )
}

/// The opener's corners: a button's (Sagi's board: 9).
pub(crate) const MORPH_FROM_RADIUS: f32 = 9.0;

fn morphing_key(layer: LayerId) -> Id {
    Id::unique("photophore-morphing").with(layer)
}

/// The morph being drawn in `layer` now, if any.
pub(crate) fn morphing(ctx: &Context, layer: LayerId) -> Option<Morphing> {
    ctx.data(|d| d.get_temp::<Morphing>(morphing_key(layer)))
}

/// Lets the surface say what radius it drew the morph's glass with.
pub(crate) fn morphed_radius(ctx: &Context, layer: LayerId, radius: f32) {
    ctx.data_mut(|d| {
        if let Some(m) = d.get_temp::<Morphing>(morphing_key(layer)) {
            d.insert_temp(morphing_key(layer), Morphing { radius, ..m });
        }
    });
}

/// The last glass of each morphing thing still open: where it stood, its opener, its radius.
#[derive(Clone, Default)]
struct Morphs(Vec<(Id, Rect, Morphing)>);

/// A morph going back into its opener after its thing closed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leaving {
    pub rect: Rect,
    pub from: Rect,
    pub radius: f32,
    pub since: f64,
}

#[derive(Clone, Default)]
pub(crate) struct Leavings(pub Vec<Leaving>);

fn morphs_key() -> Id {
    Id::unique("photophore-morphs")
}

pub(crate) fn leavings_key() -> Id {
    Id::unique("photophore-morphs-leaving")
}

/// When a thing that grew out of its opener closes, its glass goes back.
fn leave(ctx: &Context, id: Id) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| {
        let mut morphs = d.get_temp::<Morphs>(morphs_key()).unwrap_or_default();
        if let Some(i) = morphs.0.iter().position(|(k, ..)| *k == id) {
            let (_, rect, m) = morphs.0.remove(i);
            let mut leavings = d.get_temp::<Leavings>(leavings_key()).unwrap_or_default();
            leavings.0.push(Leaving {
                rect: morph_rect(m.from, rect, m.o.min(1.0)),
                from: m.from,
                radius: m.radius,
                since: now,
            });
            d.insert_temp(leavings_key(), leavings);
        }
        d.insert_temp(morphs_key(), morphs);
    });
}

/// Where a spring from 0 to 1 is `t` seconds after it starts.
pub(crate) fn spring_at(t: f32, motion: crate::motion::Motion) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let w = motion.stiffness.sqrt();
    let z = motion.damping;
    if z < 1.0 {
        let wd = w * (1.0 - z * z).sqrt();
        1.0 - (-z * w * t).exp() * ((wd * t).cos() + z * w / wd * (wd * t).sin())
    } else {
        1.0 - (-w * t).exp() * (1.0 + w * t)
    }
}

/// How far back a leaving glass is at `now` (1 where it stood, 0 at the opener); `None` once
/// it is home.
pub(crate) fn leaving_at(l: &Leaving, now: f64, motion: crate::motion::Motion) -> Option<f32> {
    let t = (now - l.since) as f32;
    let back = spring_at(t, motion);
    (t < 0.05 || back < 0.999 || t < 0.3).then_some(1.0 - back)
}

/// The glass rect and progress of the open thing `id` growing out of its opener (for tests).
#[doc(hidden)]
pub fn morph_of(ctx: &Context, id: Id) -> Option<(Rect, f32)> {
    let morphs = ctx.data(|d| d.get_temp::<Morphs>(morphs_key()))?;
    morphs
        .0
        .iter()
        .find(|(k, ..)| *k == id)
        .map(|(_, rect, m)| (morph_rect(m.from, *rect, m.o), m.o))
}

/// Where the glass of things that closed is on its way back (for tests).
#[doc(hidden)]
pub fn closing_rects(ctx: &Context) -> Vec<Rect> {
    let look = crate::theme::look_of(ctx);
    let now = ctx.input(|i| i.time);
    ctx.data(|d| d.get_temp::<Leavings>(leavings_key()))
        .unwrap_or_default()
        .0
        .iter()
        .filter_map(|l| {
            leaving_at(l, now, look.character.travel()).map(|o| morph_rect(l.from, l.rect, o))
        })
        .collect()
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn show_floating_as(
    ctx: &Context,
    id: Id,
    rect: Rect,
    modal: bool,
    arrival: Arrival,
    add: impl FnOnce(&mut Ui),
) -> Response {
    let generation = seen(ctx, id, modal);
    let look = crate::theme::look_of(ctx);
    let motion = look.character.arrive();
    // Glass grows out of what opened it (not a dialog, a sheet or the palette).
    let morph_from = (matches!(arrival, Arrival::Grow)
        && !modal
        && !look.reduced_motion
        && look.floating_finish == crate::theme::Finish::Glass
        && crate::glass::installed(ctx))
    .then(|| {
        ctx.data(|d| {
            d.get_temp::<Opened>(key())
                .and_then(|o| o.list.iter().find(|e| e.id == id).and_then(|e| e.opener))
        })
    })
    .flatten()
    .and_then(|opener| ctx.read_response(opener))
    .map(|r| r.rect);
    // Morphs of things no longer open (dropped when their opener went) are let go.
    ctx.data_mut(|d| {
        let open: Vec<Id> = d
            .get_temp::<Opened>(key())
            .map(|o| o.list.iter().map(|e| e.id).collect())
            .unwrap_or_default();
        if let Some(mut morphs) = d.get_temp::<Morphs>(morphs_key()) {
            morphs.0.retain(|(k, ..)| open.contains(k));
            d.insert_temp(morphs_key(), morphs);
        }
    });
    if let Some(from) = morph_from {
        return show_morphing(ctx, id, rect, from, generation, look, add);
    }
    if modal {
        let screen = ctx.content_rect();
        let night = look.night;
        let scrim = Area::new(id.with("photophore-scrim"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .movable(false)
            .show(ctx, |ui| {
                let t = spring_from(
                    ui,
                    id.with(("photophore-scrim", generation)),
                    0.0,
                    1.0,
                    motion,
                )
                .clamp(0.0, 1.0);
                // (It takes clicks, so nothing under it does; it never takes the focus.)
                let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::CLICK);
                ui.painter().rect_filled(
                    rect,
                    0.0,
                    Color32::BLACK.gamma_multiply(scrim_alpha(night) * t),
                );
            });
        ctx.memory_mut(|m| m.set_modal_layer(scrim.response.layer_id));
    }
    let shown = Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .movable(false)
        .show(ctx, |ui| {
            let t = spring_from(
                ui,
                id.with(("photophore-arrive", generation)),
                0.0,
                1.0,
                motion,
            );
            ui.multiply_opacity(t.clamp(0.0, 1.0));
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            add(ui);
            t
        });
    let layer = LayerId::new(Order::Foreground, id);
    let t = shown.inner;
    let transform = if look.reduced_motion || t >= 1.0 {
        TSTransform::IDENTITY
    } else {
        match arrival {
            Arrival::Grow => {
                let s = 0.96 + 0.04 * t.clamp(0.0, 1.0);
                let pivot = egui::pos2(rect.center().x, rect.top());
                TSTransform::new(pivot.to_vec2() * (1.0 - s), s)
            }
            Arrival::Slide(from) => {
                TSTransform::from_translation(egui::vec2(from * (1.0 - t), 0.0))
            }
        }
    };
    ctx.set_transform_layer(layer, transform);
    shown.response
}

/// A floating thing growing out of its opener: its glass from the opener's rect to its own on
/// the travel spring, its content clipped to the glass and fading in from 55 % to 90 % of the
/// way (Sagi's board 5.2).
fn show_morphing(
    ctx: &Context,
    id: Id,
    rect: Rect,
    from: Rect,
    generation: u64,
    look: crate::theme::Look,
    add: impl FnOnce(&mut Ui),
) -> Response {
    let layer = LayerId::new(Order::Foreground, id);
    ctx.set_transform_layer(layer, TSTransform::IDENTITY);
    let shown = Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .movable(false)
        .show(ctx, |ui| {
            let o = spring_from(
                ui,
                id.with(("photophore-morph", generation)),
                0.0,
                1.0,
                look.character.travel(),
            );
            let glass = morph_rect(from, rect, o);
            ctx.data_mut(|d| {
                d.insert_temp(
                    morphing_key(layer),
                    Morphing {
                        from,
                        o,
                        radius: MORPH_FROM_RADIUS,
                    },
                )
            });
            ui.multiply_opacity(smoothstep(0.55, 0.9, o));
            ui.set_clip_rect(glass);
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            add(ui);
            let m = ctx.data_mut(|d| {
                let m = d.get_temp::<Morphing>(morphing_key(layer));
                d.remove::<Morphing>(morphing_key(layer));
                m
            });
            if let Some(m) = m {
                ctx.data_mut(|d| {
                    let mut morphs = d.get_temp::<Morphs>(morphs_key()).unwrap_or_default();
                    morphs.0.retain(|(k, ..)| *k != id);
                    morphs.0.push((id, rect, m));
                    d.insert_temp(morphs_key(), morphs);
                });
            }
        });
    shown.response
}
