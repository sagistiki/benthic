//! A pane of glass: a lens over what is beneath it (Sagi's pick 5.1 and its kin).

use std::sync::{Arc, Mutex};

use egui::{Color32, Painter, Rect, Shape, Ui};

use super::beneath::{Registered, register};
use super::gpu::{PANE_FLOATS, PaneCallback, PaneState};
use crate::palette::mix;
use crate::shape::Softness;
use crate::theme::Look;

/// How a pane of glass looks. The kit's three are `regular` (every floating surface, pick 5.1),
/// `marker` (the tab bar's marker, 5.3) and `lens` (5.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassLook {
    /// How blurred what is beneath is: 0 sharp, 1 lightly (about 4 points), 2 halfway (about
    /// 10), 3 deeply (about 38).
    pub blur: f32,
    /// How far the rim bends what is behind it, in points.
    pub bend: f32,
    /// How wide the rim is, in points.
    pub rim: f32,
    /// How much deeper the tint goes where what is beneath is far from it in lightness.
    pub adapt: f32,
    pub shadow: f32,
    /// How much fuller colours come through (1: as they are).
    pub saturation: f32,
    pub tint: Color32,
    pub tint_amount: f32,
    /// How far red and blue part from green at the rim.
    pub disperse: f32,
    /// How bright the lit rim is.
    pub rim_light: f32,
    /// How much the flat top magnifies (1: not at all).
    pub zoom: f32,
    /// Words sit on it: what shows through is kept dark enough by night (light enough by day)
    /// for the theme's text, over any backdrop.
    pub for_words: bool,
}

impl GlassLook {
    /// The tint of glass by day and by night.
    pub fn tint_of(look: &Look) -> Color32 {
        mix(
            Color32::from_rgb(250, 250, 252),
            Color32::from_rgb(18, 18, 22),
            look.night,
        )
    }

    /// Regular (pick 5.1): the glass of every floating surface.
    pub fn regular(look: &Look) -> GlassLook {
        GlassLook {
            blur: 2.1,
            bend: 20.0,
            rim: 16.0,
            adapt: 0.55,
            shadow: 0.42,
            saturation: 1.5,
            tint: GlassLook::tint_of(look),
            tint_amount: 0.30,
            disperse: 0.07,
            rim_light: 1.0,
            zoom: 1.0,
            for_words: true,
        }
    }

    /// The tab bar's marker (pick 5.3): clear glass over the bar.
    pub fn marker(look: &Look) -> GlassLook {
        GlassLook {
            blur: 0.0,
            bend: 10.0,
            rim: 12.0,
            adapt: 0.0,
            shadow: 0.25,
            saturation: 1.15,
            tint_amount: 0.06,
            disperse: 0.08,
            rim_light: 1.2,
            for_words: false,
            ..GlassLook::regular(look)
        }
    }

    /// The lens (pick 5.4): clear glass that is all rim.
    pub fn lens() -> GlassLook {
        GlassLook {
            blur: 0.0,
            bend: 46.0,
            rim: 42.0,
            adapt: 0.0,
            shadow: 0.45,
            saturation: 1.1,
            tint: Color32::WHITE,
            tint_amount: 0.03,
            disperse: 0.10,
            rim_light: 1.1,
            zoom: 1.0,
            for_words: false,
        }
    }
}

/// The corner of a pane as the shader takes it: how far it reaches, and its power (2 a circle).
fn corner(rect: Rect, radius: f32, softness: Softness) -> (f32, f32) {
    match softness.scale() {
        Some(k) => {
            let wanted = (radius * k * 1.5287).max(0.01);
            let extent = wanted.min(rect.width().min(rect.height()) / 2.0);
            (extent, 2.0 + 1.3 * extent / wanted)
        }
        // Round: circles of the radius asked for (a disc, a stadium), not capped as the
        // theme's Round corners are.
        None => (
            radius.min(rect.width().min(rect.height()) / 2.0).max(0.0),
            2.0,
        ),
    }
}

/// A pane of glass in `rect`, its corners the theme's. Without `install`, nothing is drawn:
/// surfaces draw their own stand-in (`surface::floating`).
pub fn pane(ui: &Ui, rect: Rect, radius: f32, look: GlassLook) {
    pane_ex(ui, rect, radius, look, 1.0, None);
}

/// As `pane`, at `alpha`, flowing like liquid into `other` (its rect, its radius, and how wide
/// the flow between them is, in points) when given.
pub fn pane_ex(
    ui: &Ui,
    rect: Rect,
    radius: f32,
    glass: GlassLook,
    alpha: f32,
    other: Option<(Rect, f32, f32)>,
) {
    paint_pane(
        ui.painter(),
        &crate::look(ui),
        rect,
        radius,
        glass,
        alpha,
        other,
    );
}

/// `pane_ex` with a painter and a look (what `surface` has). The painter's opacity reaches
/// the pane.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_pane(
    painter: &Painter,
    look: &Look,
    rect: Rect,
    radius: f32,
    glass: GlassLook,
    alpha: f32,
    other: Option<(Rect, f32, f32)>,
) {
    let ctx = painter.ctx();
    let alpha = (alpha * painter.opacity()).clamp(0.0, 1.0);
    if !super::installed(ctx) || alpha <= 0.0 || !rect.is_positive() {
        return;
    }
    let ppp = ctx.pixels_per_point();
    let screen = ctx.content_rect();
    let (extent, power) = corner(rect, radius, look.softness);
    let (o, oe, on, k) = match other {
        Some((o, oradius, k)) if o.is_positive() => {
            let (e, n) = corner(o, oradius, look.softness);
            (o, e, n, k)
        }
        _ => (rect, extent, power, 0.0),
    };
    let [r, g, b, _] = glass.tint.to_array();
    let c = rect.center();
    let data: [f32; PANE_FLOATS] = [
        c.x * ppp,
        c.y * ppp,
        rect.width() / 2.0 * ppp,
        rect.height() / 2.0 * ppp,
        extent * ppp,
        power,
        glass.rim,
        glass.bend,
        glass.blur,
        glass.adapt,
        glass.shadow,
        glass.saturation,
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        glass.tint_amount,
        glass.disperse,
        glass.rim_light,
        if glass.for_words { 1.0 } else { 0.0 },
        0.0,
        o.center().x * ppp,
        o.center().y * ppp,
        o.width() / 2.0 * ppp,
        o.height() / 2.0 * ppp,
        oe * ppp,
        on,
        k * ppp,
        alpha,
        glass.zoom,
        0.0,
        0.0,
        0.0,
        screen.width() * ppp,
        screen.height() * ppp,
        ppp,
        look.night,
        screen.left() * ppp,
        screen.top() * ppp,
        screen.width() * ppp,
        screen.height() * ppp,
    ];
    let state = Arc::new(Mutex::new(PaneState {
        data,
        uniform: None,
        views: None,
    }));
    let painted = egui_wgpu::Callback::new_paint_callback(screen, PaneCallback(state.clone()));
    // (The Arc it holds is how the plugin knows it again among the frame's shapes.)
    let callback = painted.callback.clone();
    painter.add(Shape::Callback(painted));
    let reach = glass.rim.max(44.0);
    let bounds = match other {
        Some((o, ..)) if k > 0.0 => rect.union(o),
        _ => rect,
    }
    .expand(reach);
    register(
        ctx,
        Registered::Pane {
            callback,
            state,
            drawn_at: screen,
            bounds,
        },
    );
}
