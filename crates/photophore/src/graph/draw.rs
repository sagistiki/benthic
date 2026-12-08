//! Drawing the graph as the board drew Band (`../squircle-ui/src/node_board.rs`): the canvas a
//! shade off the page with a grid of dots, wires under the nodes, nodes as raised cards with
//! their title on a band of their kind's colour.

use egui::{Align2, Color32, Pos2, Rect, Shape, Stroke, Ui, pos2, vec2};

use super::editor::{
    End, Frame, HEAD, Laid, Node, PAD, PITCH, RADIUS, Side, TITLE, TITLE_AFTER_ICON, WORDS,
};
use super::geometry::{dashes, wire_points};
use crate::palette::{contrast, mix};
use crate::shape::outline;
use crate::surface::{Role, surface};
use crate::text::paint_line;
use crate::theme::Look;

/// The dots of the canvas: their first place, in the graph's points (their pitch is `PITCH`).
const FIRST_DOT: f32 = 14.0;
/// How much shorter the band is than the head above the rows.
const BAND_SHORT: f32 = 4.0;
/// A pulled wire's dashes, measured along it.
pub(super) const DASH: f32 = 6.0;
pub(super) const GAP: f32 = 5.0;

/// The graph's colours in this look (night and day blended by `look.night`).
pub(crate) struct Ink {
    pub canvas: Color32,
    pub dot: Color32,
    /// A quiet wire, a pulled wire, an empty port's ring.
    pub quiet: Color32,
    pub empty: Color32,
    /// What is chosen: the ring round a node, a chosen wire.
    pub ring: Color32,
}

impl Ink {
    pub fn of(look: &Look) -> Self {
        let t = &look.tokens;
        let n = look.night.clamp(0.0, 1.0);
        Self {
            canvas: mix(t.bg, Color32::BLACK, 0.04 + (0.25 - 0.04) * n),
            dot: mix(t.line, t.muted, 0.2),
            quiet: mix(t.line, t.muted, 0.75),
            empty: mix(t.line, t.muted, 0.7),
            ring: mix(t.accent, mix(t.accent, Color32::WHITE, 0.3), n),
        }
    }
}

/// The kind's colour on the band, and the kind's colour as ink (the icon, a port).
pub(super) fn kind_colours(look: &Look, hue: Color32, under: Color32) -> (Color32, Color32) {
    let n = look.night.clamp(0.0, 1.0);
    let band = mix(under, hue, 0.26 + 0.10 * n);
    let ink = mix(
        mix(hue, Color32::BLACK, 0.35),
        mix(hue, Color32::WHITE, 0.3),
        n,
    );
    (band, ink)
}

/// The canvas and its dots, moving with the view.
pub(super) fn canvas(ui: &Ui, ink: &Ink, frame: &Frame) {
    let p = ui.painter();
    let rect = frame.rect;
    p.rect_filled(rect, 0.0, ink.canvas);
    // Dots no closer than 8 on the screen: at a small zoom every other one, and so on.
    let mut pitch = PITCH;
    while pitch * frame.view.zoom < 8.0 {
        pitch *= 2.0;
    }
    let step = pitch * frame.view.zoom;
    let first = frame.screen(pos2(FIRST_DOT, FIRST_DOT));
    let start = |from: f32, edge: f32| from - ((from - edge) / step).floor() * step;
    let mut y = start(first.y, rect.top());
    while y <= rect.bottom() {
        let mut x = start(first.x, rect.left());
        while x <= rect.right() {
            p.circle_filled(pos2(x, y), 1.0, ink.dot);
            x += step;
        }
        y += step;
    }
}

/// A wire from the output at `a` to the input at `b`: quiet, or lit when chosen.
pub(super) fn wire(ui: &Ui, ink: &Ink, frame: &Frame, a: Pos2, b: Pos2, lit: bool) {
    let z = frame.view.zoom;
    let points = wire_points(a, b, z, frame.toward());
    let (colour, width) = if lit {
        (ink.ring, 2.4)
    } else {
        (ink.quiet, 2.0)
    };
    ui.painter()
        .add(Shape::line(points, Stroke::new(width * z, colour)));
}

/// A wire being pulled: even dashes, from the output at `a` to the input at `b`.
pub(super) fn pulled(ui: &Ui, ink: &Ink, frame: &Frame, a: Pos2, b: Pos2) {
    let z = frame.view.zoom;
    let points = wire_points(a, b, z, frame.toward());
    let width = 2.0 * z;
    let p = ui.painter();
    for piece in dashes(&points, DASH * z, GAP * z) {
        for cap in [piece[0], piece[piece.len() - 1]] {
            p.circle_filled(cap, width / 2.0, ink.quiet);
        }
        p.add(Shape::line(piece, Stroke::new(width, ink.quiet)));
    }
}

/// The quiet ink for a port's name on `ground`: the theme's muted, deepened toward the text
/// where it would not read at 4.5:1.
fn quiet_on(look: &Look, ground: Color32) -> Color32 {
    let t = &look.tokens;
    let mut quiet = t.muted;
    let mut k = 0.0;
    while contrast(quiet, ground) < 4.5 && k < 1.0 {
        k += 0.05;
        quiet = mix(t.muted, t.text, k);
    }
    quiet
}

/// A node: the card, the band, the chosen ring, the icon and title, the rows and their ports.
#[allow(clippy::too_many_arguments)]
pub(super) fn node(
    ui: &Ui,
    look: &Look,
    ink: &Ink,
    frame: &Frame,
    n: &Node<'_>,
    l: &Laid,
    chosen: bool,
    connected: &dyn Fn(Side, End) -> bool,
) {
    let z = frame.view.zoom;
    let rect = l.rect;
    let rtl = frame.rtl;
    let painted = surface(ui, look, rect, RADIUS * z, Role::Surface, 0.3);
    let fill = painted.fill;
    let hue = n.colour.unwrap_or(look.tokens.accent);
    let (band, hue_ink) = kind_colours(look, hue, fill);
    let p = ui.painter();
    // The band takes the card's top corners and ends straight under the title.
    // (The board covers the card from 4 above the rows: the band is 30, the title in the
    // middle of the 34 above the rows.)
    let head = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + HEAD * z));
    let band_rect = Rect::from_min_max(
        rect.min,
        pos2(rect.right(), rect.top() + (HEAD - BAND_SHORT) * z),
    );
    let shape = |r: Rect, radius: f32| outline(r, radius, look.softness);
    p.with_clip_rect(band_rect.intersect(p.clip_rect()))
        .add(Shape::convex_polygon(
            shape(rect, RADIUS * z),
            band,
            Stroke::NONE,
        ));
    crate::surface::hairline(
        p,
        shape(rect.shrink(0.5), RADIUS * z),
        look.tokens.edge_top,
        look.tokens.edge_bottom,
    );
    if chosen {
        p.add(Shape::closed_line(
            shape(rect.expand(2.5 * z), (RADIUS + 2.5) * z),
            Stroke::new(2.0 * z, ink.ring),
        ));
    }
    // The icon and the title, from the reading start.
    let from_start = |x: f32| {
        if rtl {
            rect.right() - x * z
        } else {
            rect.left() + x * z
        }
    };
    let middle = head.center().y;
    let anchor = if rtl {
        Align2::RIGHT_CENTER
    } else {
        Align2::LEFT_CENTER
    };
    let clip = rect.intersect(p.clip_rect());
    let words = p.with_clip_rect(clip);
    let title_at = if let Some(icon) = n.icon {
        let side = 15.0 * z;
        crate::icon::Icon::new(icon).paint_on(
            &words,
            Rect::from_center_size(pos2(from_start(18.0), middle), vec2(side, side)),
            hue_ink,
            rtl,
        );
        TITLE_AFTER_ICON
    } else {
        PAD
    };
    paint_line(
        &words,
        pos2(from_start(title_at), middle),
        anchor,
        n.title,
        TITLE * z,
        620,
        look.tokens.text,
        Some(band),
    );
    // The rows: inputs from the start, outputs at the end.
    let quiet = quiet_on(look, fill);
    let end_anchor = if rtl {
        Align2::LEFT_CENTER
    } else {
        Align2::RIGHT_CENTER
    };
    let from_end = |x: f32| {
        if rtl {
            rect.left() + x * z
        } else {
            rect.right() - x * z
        }
    };
    for (side, ports, places) in [(Side::In, &n.ins, &l.ins), (Side::Out, &n.outs, &l.outs)] {
        for (k, (port, at)) in ports.iter().zip(places).enumerate() {
            let (x, a) = match side {
                Side::In => (from_start(PAD), anchor),
                Side::Out => (from_end(PAD), end_anchor),
            };
            paint_line(
                &words,
                pos2(x, at.y),
                a,
                port.name,
                WORDS * z,
                400,
                quiet,
                Some(fill),
            );
            let lit = connected(side, End::new(n.id, k));
            p.circle_filled(*at, 6.0 * z, fill);
            p.circle_stroke(
                *at,
                4.6 * z,
                Stroke::new(1.6 * z, if lit { hue_ink } else { ink.empty }),
            );
            if lit {
                p.circle_filled(*at, 2.2 * z, hue_ink);
            }
        }
    }
}
