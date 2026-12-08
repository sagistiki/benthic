//! Surfaces: every plate the interface stands on, in the theme's finish.
//!
//! A component never knows which finish is on: it asks for a surface of a role and a lift.
//! Floating surfaces (toolbar, menu, dialog, toast, command palette) take a finish of their own,
//! so that in phase 5 glass can be one more finish with no component changed.

use egui::epaint::{PathStroke, Shadow};
use egui::{Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, Ui, vec2};

use crate::palette::{contrast, mix};
use crate::shape::{corner_radius, outline};
use crate::theme::{Finish, Look};

/// What a surface is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    /// A card, a panel.
    Surface,
    /// Something standing on a surface.
    Raised,
    /// A hollow: where text is typed, where a slider runs.
    Well,
    /// The accent: the main button.
    Accent,
}

/// What `surface` painted, for callers that put something on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Painted {
    pub fill: Color32,
    pub ink: Color32,
}

/// A surface of `role` in `rect`, drawn in the theme's finish. `lift` 0 rests on the page, 1 floats.
pub fn surface(ui: &Ui, look: &Look, rect: Rect, radius: f32, role: Role, lift: f32) -> Painted {
    draw(ui.painter(), look, look.finish, rect, radius, role, lift)
}

/// A floating surface (toolbar, menu, dialog, toast, command palette): as `surface`, in `look.floating_finish`.
pub fn floating(ui: &Ui, look: &Look, rect: Rect, radius: f32, role: Role, lift: f32) -> Painted {
    draw(
        ui.painter(),
        look,
        look.floating_finish,
        rect,
        radius,
        role,
        lift,
    )
}

/// As `floating`, with a fill and ink of the caller's own (a menu's panel by night).
#[allow(clippy::too_many_arguments)]
pub fn floating_in(
    ui: &Ui,
    look: &Look,
    rect: Rect,
    radius: f32,
    role: Role,
    lift: f32,
    fill: Color32,
    ink: Color32,
) -> Painted {
    draw_with(
        ui.painter(),
        look,
        look.floating_finish,
        rect,
        radius,
        role,
        lift,
        Some(Painted { fill, ink }),
    )
}

/// As `surface`, with a fill and ink of the caller's own: a control whose plate
/// changes with hover and press, drawn in the theme's finish all the same.
#[allow(clippy::too_many_arguments)]
pub fn surface_in(
    ui: &Ui,
    look: &Look,
    rect: Rect,
    radius: f32,
    role: Role,
    lift: f32,
    fill: Color32,
    ink: Color32,
) -> Painted {
    draw_with(
        ui.painter(),
        look,
        look.finish,
        rect,
        radius,
        role,
        lift,
        Some(Painted { fill, ink }),
    )
}

/// The fill a role gets in this look, before any finish is applied.
pub fn fill_of(look: &Look, role: Role) -> Color32 {
    fill_in(look, look.finish, role)
}

fn fill_in(look: &Look, finish: Finish, role: Role) -> Color32 {
    let t = &look.tokens;
    match (role, finish) {
        (Role::Surface, Finish::Clay) => t.bg,
        (Role::Surface, _) => t.surface,
        // In clay a raised thing is the page, a little lighter: more so by day than by night.
        (Role::Raised, Finish::Clay) => mix(t.bg, Color32::WHITE, 0.3 + (0.04 - 0.3) * look.night),
        (Role::Raised, _) => t.raised,
        (Role::Well, _) => t.well,
        (Role::Accent, _) => t.accent,
    }
}

fn draw(
    p: &Painter,
    look: &Look,
    finish: Finish,
    rect: Rect,
    radius: f32,
    role: Role,
    lift: f32,
) -> Painted {
    draw_with(p, look, finish, rect, radius, role, lift, None)
}

#[allow(clippy::too_many_arguments)]
fn draw_with(
    p: &Painter,
    look: &Look,
    finish: Finish,
    rect: Rect,
    radius: f32,
    role: Role,
    lift: f32,
    own: Option<Painted>,
) -> Painted {
    let painted = own.unwrap_or_else(|| Painted {
        fill: fill_in(look, finish, role),
        ink: if role == Role::Accent {
            look.tokens.on_accent
        } else {
            look.tokens.text
        },
    });
    let (fill, ink) = (painted.fill, painted.ink);
    let has_area = |v: f32| v.is_finite() && v > 0.0;
    if !has_area(rect.width()) || !has_area(rect.height()) {
        return painted;
    }
    let radius = if radius.is_finite() {
        radius.max(0.0)
    } else {
        0.0
    };
    let lift = if lift.is_finite() {
        lift.clamp(0.0, 1.5)
    } else {
        0.0
    };
    if finish == Finish::Glass {
        if role == Role::Surface {
            return glass(p, look, rect, radius, lift, painted.ink);
        }
        // Things raised inside a floating surface (keycaps) stay Soft.
        return draw_with(p, look, Finish::Soft, rect, radius, role, lift, own);
    }
    let shape = |r: Rect| outline(r, radius, look.softness);
    let corner =
        CornerRadius::same(corner_radius(rect, radius, look.softness).clamp(0.0, 255.0) as u8);
    let night = look.night.clamp(0.0, 1.0);

    if role == Role::Well {
        p.add(Shape::convex_polygon(shape(rect), fill, Stroke::NONE));
        if finish == Finish::Clay {
            // Shaded along its upper left, as a dent is.
            let shade = Color32::from_black_alpha(lerp(46.0, 130.0, night));
            let light = Color32::from_white_alpha(lerp(200.0, 22.0, night));
            hairline(p, shape(rect.shrink(0.5)), shade, light);
        } else {
            p.add(Shape::closed_line(
                shape(rect.shrink(0.5)),
                Stroke::new(1.0, look.tokens.line),
            ));
        }
        return painted;
    }

    if 0.0 < lift {
        match finish {
            Finish::Clay => {
                // Lit from the upper left, shaded to the lower right.
                let light = Color32::from_white_alpha(lerp(210.0, 20.0, night));
                let shade = Color32::from_black_alpha(lerp(46.0, 150.0, night));
                p.add(
                    Shadow {
                        offset: [-5, -5],
                        blur: 12,
                        spread: 0,
                        color: light,
                    }
                    .as_shape(rect, corner),
                );
                p.add(
                    Shadow {
                        offset: [6, 6],
                        blur: 14,
                        spread: 0,
                        color: shade,
                    }
                    .as_shape(rect, corner),
                );
            }
            _ => shadow(p, rect, corner, lift, look.tokens.shadow),
        }
    }
    if finish == Finish::Satin {
        let (top, bottom) = satin_ends(fill, role, ink);
        fill_down(p, shape(rect), top, bottom);
    } else {
        p.add(Shape::convex_polygon(shape(rect), fill, Stroke::NONE));
    }
    if finish != Finish::Clay {
        hairline(
            p,
            shape(rect.shrink(0.5)),
            look.tokens.edge_top,
            look.tokens.edge_bottom,
        );
    }
    painted
}

/// A floating surface in glass: a pane over what is beneath it, or, without the GPU, a card of
/// the glass's tint at 0.92. Its `fill` is what words on it are read against: the tint over
/// the page.
fn glass(p: &Painter, look: &Look, rect: Rect, radius: f32, lift: f32, ink: Color32) -> Painted {
    let tint = mix(
        Color32::from_rgb(250, 250, 252),
        Color32::from_rgb(18, 18, 22),
        look.night,
    );
    #[cfg(feature = "glass")]
    if crate::glass::installed(p.ctx()) {
        let glass = crate::glass::GlassLook::regular(look);
        match crate::overlay::morphing(p.ctx(), p.layer_id()) {
            // Growing out of its opener (Morph): the glass between the two, at full strength
            // while its content fades in, its shadow free of the content's clip.
            Some(m) => {
                let o = m.o;
                let shown = crate::overlay::morph_rect(m.from, rect, o);
                let r = crate::overlay::MORPH_FROM_RADIUS
                    + (radius - crate::overlay::MORPH_FROM_RADIUS) * o.clamp(0.0, 1.0);
                // (`with_clip_rect` would only narrow the clip.)
                let mut free = p.clone();
                free.set_clip_rect(p.ctx().content_rect());
                free.set_opacity(1.0);
                crate::glass::paint_pane(
                    &free,
                    look,
                    shown,
                    r,
                    glass,
                    (5.0 * o).clamp(0.0, 1.0),
                    None,
                );
                crate::overlay::morphed_radius(p.ctx(), p.layer_id(), radius);
            }
            None => crate::glass::paint_pane(p, look, rect, radius, glass, 1.0, None),
        }
        return Painted {
            fill: mix(look.tokens.bg, tint, glass.tint_amount),
            ink,
        };
    }
    let corner =
        CornerRadius::same(corner_radius(rect, radius, look.softness).clamp(0.0, 255.0) as u8);
    if 0.0 < lift {
        shadow(p, rect, corner, lift, look.tokens.shadow);
    }
    let [r, g, b, _] = mix(look.tokens.surface, tint, 0.30).to_array();
    let fill = Color32::from_rgba_unmultiplied(r, g, b, 235);
    p.add(Shape::convex_polygon(
        outline(rect, radius, look.softness),
        fill,
        Stroke::NONE,
    ));
    hairline(
        p,
        outline(rect.shrink(0.5), radius, look.softness),
        look.tokens.edge_top,
        look.tokens.edge_bottom,
    );
    Painted { fill, ink }
}

fn lerp(a: f32, b: f32, t: f32) -> u8 {
    (a + (b - a) * t).round().clamp(0.0, 255.0) as u8
}

/// Two shadows: a tight one that grounds the surface and a wide one that lifts it.
fn shadow(p: &Painter, rect: Rect, corner: CornerRadius, lift: f32, strength: f32) {
    let black = |a: f32| Color32::from_black_alpha((a * strength * 255.0).clamp(0.0, 255.0) as u8);
    p.add(
        Shadow {
            offset: [0, 1],
            blur: 3,
            spread: 0,
            color: black(0.22),
        }
        .as_shape(rect, corner),
    );
    p.add(
        Shadow {
            offset: [0, (4.0 + 8.0 * lift) as i8],
            blur: (12.0 + 20.0 * lift) as u8,
            spread: 0,
            color: black(0.20 + 0.12 * lift),
        }
        .as_shape(rect, corner),
    );
}

/// A one-pixel line along an outline, one colour at its top and another at its bottom.
pub(crate) fn hairline(p: &Painter, points: Vec<Pos2>, top: Color32, bottom: Color32) {
    if points.is_empty() {
        return;
    }
    let stroke = PathStroke::new_uv(1.0, move |bounds: Rect, at: Pos2| {
        mix(
            top,
            bottom,
            (at.y - bounds.top()) / bounds.height().max(1.0),
        )
    });
    p.add(Shape::closed_line(points, stroke));
}

/// The top and bottom of a Satin fill under text of colour `ink`. On an accent one end is
/// the fill itself and the other moves away from the ink, so the text keeps its contrast.
pub fn satin_ends(fill: Color32, role: Role, ink: Color32) -> (Color32, Color32) {
    let (top, bottom) = (
        mix(fill, Color32::WHITE, 0.075),
        mix(fill, Color32::BLACK, 0.075 * 1.3),
    );
    if role != Role::Accent {
        return (top, bottom);
    }
    // (The sheen only ever moves away from the text on it: light text, the bottom darkens; dark text, the top lightens.)
    if contrast(ink, bottom) >= contrast(ink, top) {
        (fill, bottom)
    } else {
        (top, fill)
    }
}

/// A fill that runs from `top` at the top of the shape to `bottom` at its bottom.
fn fill_down(p: &Painter, points: Vec<Pos2>, top: Color32, bottom: Color32) {
    if points.is_empty() {
        return;
    }
    let (lo, hi) = points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), at| {
        (lo.min(at.y), hi.max(at.y))
    });
    let at_y = move |y: f32| mix(top, bottom, (y - lo) / (hi - lo).max(1.0));
    let centre = points
        .iter()
        .fold(vec2(0.0, 0.0), |sum, at| sum + at.to_vec2())
        / points.len() as f32;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centre.to_pos2(), at_y(centre.y));
    for at in &points {
        mesh.colored_vertex(*at, at_y(at.y));
    }
    let n = points.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(mesh));
    // The mesh has a hard edge; a line of the same colours over it smooths it.
    p.add(Shape::closed_line(
        points,
        PathStroke::new_uv(1.0, move |_bounds: Rect, at: Pos2| at_y(at.y)),
    ));
}
