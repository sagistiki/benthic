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
    let gone = ctx.data_mut(|d| {
        let mut opened = d.get_temp::<Opened>(key()).unwrap_or_default();
        let gone = opened
            .list
            .iter()
            .position(|e| e.id == id)
            .map(|i| opened.list.remove(i));
        d.insert_temp(key(), opened);
        gone
    });
    if let Some(opener) = gone.and_then(|e| e.opener) {
        ctx.memory_mut(|m| m.request_focus(opener));
    }
    ctx.request_repaint();
}

/// Whether it is open. Something open that was not drawn in the last frame (what opened it
/// is gone) counts as closed.
pub fn is_open(ctx: &Context, id: Id) -> bool {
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
