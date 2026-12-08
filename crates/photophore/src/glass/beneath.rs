//! Finding what is beneath each pane of glass.
//!
//! The kit registers every pane and material it paints this frame. At the end of the frame an
//! egui plugin sees all the frame's shapes in paint order: for each pane it takes the shapes
//! before it (the app's own paint callbacks left out: they cannot be drawn twice), makes them
//! into triangles, and leaves them with the GPU, which draws them before egui's pass. It also
//! gives our renderer every change of texture egui makes, so text and icons look the same
//! beneath glass as on the screen.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::epaint::{Primitive, TextureId};
use egui::{Context, FullOutput, Id, Rect, Shape};
use egui_wgpu::{RenderState, wgpu};

use super::gpu::{Frame, Gpu, MAX_BACKDROPS, MaterialState, PaneState};

/// What the kit painted this frame.
#[derive(Clone)]
pub(crate) enum Registered {
    Pane {
        callback: Arc<dyn Any + Send + Sync>,
        state: Arc<Mutex<PaneState>>,
        /// The callback's rect as painted (before the layer's transform), and the pane's own.
        drawn_at: Rect,
        bounds: Rect,
    },
    Material {
        callback: Arc<dyn Any + Send + Sync>,
        state: Arc<Mutex<MaterialState>>,
    },
}

#[derive(Clone, Default)]
struct Registry(Arc<Mutex<Vec<Registered>>>);

/// Each viewport registers its own (an immediate viewport ends its frame inside its parent's).
fn registry_id(ctx: &Context) -> Id {
    Id::unique("photophore-glass-registry").with(ctx.viewport_id())
}

pub(crate) fn register(ctx: &Context, item: Registered) {
    // (The id first: the context is locked inside `data_mut`.)
    let id = registry_id(ctx);
    let registry = ctx.data_mut(|d| d.get_temp_mut_or_default::<Registry>(id).clone());
    if let Ok(mut list) = registry.0.lock() {
        list.push(item);
    }
}

fn take_registered(ctx: &Context) -> Vec<Registered> {
    // (The id first: the context is locked inside `data_mut`.)
    let id = registry_id(ctx);
    let registry = ctx.data_mut(|d| d.get_temp_mut_or_default::<Registry>(id).clone());
    registry
        .0
        .lock()
        .map(|mut list| std::mem::take(&mut *list))
        .unwrap_or_default()
}

/// App textures made with the GPU directly, and the id our renderer knows them by.
#[derive(Default)]
pub(crate) struct Shared(pub HashMap<TextureId, TextureId>);

pub(crate) struct GlassPlugin {
    pub state: RenderState,
}

impl egui::Plugin for GlassPlugin {
    fn debug_name(&self) -> &'static str {
        "photophore glass"
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        draw_leaving(ui.ctx());
    }

    fn output_hook(&mut self, ctx: &Context, output: &mut FullOutput) {
        let registered = take_registered(ctx);
        let mut renderer = self.state.renderer.write();
        let shared: HashMap<TextureId, TextureId> = renderer
            .callback_resources
            .get::<Shared>()
            .map(|s| s.0.clone())
            .unwrap_or_default();
        let Some(gpu) = renderer.callback_resources.get_mut::<Gpu>() else {
            return;
        };
        // The font atlas made before `install` (eframe makes it before the app): take it whole.
        if gpu.beneath.texture(&TextureId::default()).is_none()
            && let Some(options) = ctx
                .tex_manager()
                .read()
                .meta(TextureId::default())
                .map(|m| m.options)
        {
            let image = ctx.fonts(|f| f.image());
            gpu.beneath.update_texture(
                &self.state.device,
                &self.state.queue,
                TextureId::default(),
                &egui::epaint::ImageDelta::full(image, options),
            );
        }
        mirror_textures(gpu, &self.state, output);
        gpu.pending = plan(ctx, output, &registered, &shared);
        if gpu.pending.is_none() {
            // No glass in this viewport now: its backdrops (a screen's worth each) go.
            gpu.release(ctx.viewport_id());
        }
    }
}

/// Gives our renderer the frame's changes of texture, as egui's own renderer will get them.
fn mirror_textures(gpu: &mut Gpu, state: &RenderState, output: &FullOutput) {
    for (id, deltas) in &output.textures_delta.set {
        for delta in deltas {
            // A change in part of a texture our renderer never had (made before `install`)
            // cannot be applied: it stays unseen under glass until it is made again.
            if delta.pos.is_some() && gpu.beneath.texture(id).is_none() {
                continue;
            }
            gpu.beneath
                .update_texture(&state.device, &state.queue, *id, delta);
        }
    }
    for id in &output.textures_delta.free {
        gpu.beneath.free_texture(id);
    }
}

/// The frame's backdrops: which shapes each pane sees.
fn plan(
    ctx: &Context,
    output: &FullOutput,
    registered: &[Registered],
    shared: &HashMap<TextureId, TextureId>,
) -> Option<Frame> {
    let ppp = ctx.pixels_per_point();
    let ours = |shape: &Shape| -> Option<&Registered> {
        let Shape::Callback(cb) = shape else {
            return None;
        };
        registered.iter().find(|r| match r {
            Registered::Pane { callback, .. } | Registered::Material { callback, .. } => {
                Arc::ptr_eq(callback, &cb.callback)
            }
        })
    };
    // Where each pane and material ended up (a layer's transform moves its callbacks too).
    for clipped in &output.shapes {
        let Shape::Callback(cb) = &clipped.shape else {
            continue;
        };
        match ours(&clipped.shape) {
            Some(Registered::Pane {
                state, drawn_at, ..
            }) => moved(state, *drawn_at, cb.rect, ppp),
            Some(Registered::Material { state, .. }) => {
                if let Ok(mut m) = state.lock() {
                    let r = cb.rect;
                    m.data[..4].copy_from_slice(&[
                        r.left() * ppp,
                        r.top() * ppp,
                        r.width() * ppp,
                        r.height() * ppp,
                    ]);
                }
            }
            None => {}
        }
    }
    let last = output
        .shapes
        .iter()
        .rposition(|c| matches!(ours(&c.shape), Some(Registered::Pane { .. })))?;
    // The shapes up to the last pane, without the app's own callbacks.
    let kept: Vec<_> = output.shapes[..=last]
        .iter()
        .filter(|c| !matches!(c.shape, Shape::Callback(_)) || ours(&c.shape).is_some())
        .cloned()
        .collect();
    let mut primitives = ctx.tessellate(kept, ppp);
    for p in &mut primitives {
        if let Primitive::Mesh(mesh) = &mut p.primitive
            && let Some(id) = shared.get(&mesh.texture_id)
        {
            mesh.texture_id = *id;
        }
    }
    // Each pane: the primitives before it. A pane right after another that it does not
    // touch shares that one's backdrop.
    let mut backdrops: Vec<usize> = Vec::new();
    let mut panes = Vec::new();
    let mut previous: Option<(usize, Rect)> = None;
    for (i, p) in primitives.iter().enumerate() {
        let Primitive::Callback(cb) = &p.primitive else {
            continue;
        };
        let Some(Registered::Pane { state, bounds, .. }) = registered
            .iter()
            .find(|r| matches!(r, Registered::Pane { callback, .. } if Arc::ptr_eq(callback, &cb.callback)))
        else {
            continue;
        };
        let shares = previous.is_some_and(|(at, rect)| at + 1 == i && !rect.intersects(*bounds));
        if !shares {
            backdrops.push(i);
        }
        let k = (backdrops.len() - 1).min(MAX_BACKDROPS - 1);
        panes.push((state.clone(), k));
        previous = Some((i, *bounds));
    }
    if panes.is_empty() {
        return None;
    }
    let cut = backdrops
        .iter()
        .take(MAX_BACKDROPS)
        .max()
        .copied()
        .unwrap_or(0);
    primitives.truncate(cut);
    Some(Frame {
        viewport: ctx.viewport_id(),
        primitives,
        backdrops,
        clear: ctx.global_style().visuals.panel_fill,
        panes,
    })
}

/// Moves a pane's numbers (in pixels) as its callback's rect was moved from `drawn_at` to `now`.
fn moved(state: &Arc<Mutex<PaneState>>, drawn_at: Rect, now: Rect, ppp: f32) {
    let Ok(mut pane) = state.lock() else {
        return;
    };
    let s = if 0.0 < drawn_at.width() {
        now.width() / drawn_at.width()
    } else {
        1.0
    };
    let o = (now.min - drawn_at.min.to_vec2() * s) * ppp;
    let d = &mut pane.data;
    for at in [0, 20] {
        d[at] = d[at] * s + o.x;
        d[at + 1] = d[at + 1] * s + o.y;
        d[at + 2] *= s;
        d[at + 3] *= s;
    }
    d[4] *= s;
    d[24] *= s;
    d[26] *= s;
    // (`vp` stays the whole screen: the pane sets that viewport itself.)
}

/// Lets glass see an app texture made with wgpu directly (`register_native_texture`).
pub(crate) fn share(state: &RenderState, id: TextureId, view: &wgpu::TextureView) {
    let mut renderer = state.renderer.write();
    let Some(gpu) = renderer.callback_resources.get_mut::<Gpu>() else {
        return;
    };
    let ours = gpu
        .beneath
        .register_native_texture(&state.device, view, wgpu::FilterMode::Linear);
    let shared = renderer
        .callback_resources
        .entry::<Shared>()
        .or_insert_with(Shared::default);
    shared.0.insert(id, ours);
}

/// The glass of things that closed, going back into what opened them (Morph, pick 5.2): it
/// shrinks to the opener on the travel spring and fades in its last fifth.
fn draw_leaving(ctx: &Context) {
    use crate::overlay::{Leavings, MORPH_FROM_RADIUS, leaving_at, leavings_key, morph_rect};
    let Some(mut leavings) = ctx.data(|d| d.get_temp::<Leavings>(leavings_key())) else {
        return;
    };
    if leavings.0.is_empty() {
        return;
    }
    let look = crate::theme::look_of(ctx);
    // The theme changed meanwhile (no glass, or reduced motion): they just go.
    if look.floating_finish != crate::theme::Finish::Glass || look.reduced_motion {
        ctx.data_mut(|d| d.insert_temp(leavings_key(), Leavings::default()));
        return;
    }
    let now = ctx.input(|i| i.time);
    let motion = look.character.travel();
    leavings.0.retain(|l| leaving_at(l, now, motion).is_some());
    for (i, l) in leavings.0.iter().enumerate() {
        let Some(o) = leaving_at(l, now, motion) else {
            continue;
        };
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            Id::unique("photophore-glass-leaving").with(i),
        ));
        let rect = morph_rect(l.from, l.rect, o.max(0.0));
        let radius = MORPH_FROM_RADIUS + (l.radius - MORPH_FROM_RADIUS) * o.clamp(0.0, 1.0);
        let glass = super::GlassLook::regular(&look);
        super::paint_pane(
            &painter,
            &look,
            rect,
            radius,
            glass,
            (o / 0.2).clamp(0.0, 1.0),
            None,
        );
    }
    if !leavings.0.is_empty() {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(leavings_key(), leavings));
}
