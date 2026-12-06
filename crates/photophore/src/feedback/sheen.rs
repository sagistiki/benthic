//! The Soft sheen: a clean band of light that crosses a fill.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Painter, Pos2, Rect, Shape};

/// Half the band's width.
const HALF: f32 = 72.0;
/// The brightest the band gets.
const PEAK: f32 = 0.30;
/// A crossing takes 1.1 s, then the band rests for 0.9 s.
const CYCLE: f64 = 2.0;
const CROSS: f64 = 1.1;

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Draws the Soft sheen across `over` (clipped to it) at `time` seconds. With reduced motion
/// the band does not travel: the whole fill glows a little, slowly.
pub fn sheen(painter: &Painter, over: Rect, time: f64, reduced: bool) {
    let finite = [over.min.x, over.min.y, over.max.x, over.max.y]
        .iter()
        .all(|v| v.is_finite());
    if !finite || over.width() < 1.5 * over.height() || !time.is_finite() {
        return;
    }
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(over));
    if reduced {
        let glow = 0.06 + 0.06 * (std::f64::consts::TAU * time / 4.0).sin() as f32;
        painter.rect_filled(
            over,
            over.height() / 2.0,
            Color32::WHITE.gamma_multiply(glow),
        );
        return;
    }
    let u = (time.rem_euclid(CYCLE) / CROSS) as f32;
    if u >= 1.0 {
        return;
    }
    let at = over.left() - HALF + (over.width() + 2.0 * HALF) * smooth(u);
    let mut mesh = Mesh::default();
    let columns = 17;
    for i in 0..columns {
        let f = i as f32 / (columns - 1) as f32;
        let x = at - HALF + 2.0 * HALF * f;
        // Dimmed toward both ends of the fill, so it never shows past a round corner.
        let edge = smooth((x - over.left()).min(over.right() - x) / (over.height() * 0.5));
        let alpha = PEAK * (std::f32::consts::PI * f).sin().powi(2) * edge;
        let colour = Color32::WHITE.gamma_multiply(alpha.clamp(0.0, 1.0));
        let base = mesh.vertices.len() as u32;
        mesh.vertices.push(Vertex {
            pos: Pos2::new(x, over.top()),
            uv: WHITE_UV,
            color: colour,
        });
        mesh.vertices.push(Vertex {
            pos: Pos2::new(x, over.bottom()),
            uv: WHITE_UV,
            color: colour,
        });
        if i > 0 {
            mesh.add_triangle(base - 2, base - 1, base);
            mesh.add_triangle(base - 1, base, base + 1);
        }
    }
    painter.add(Shape::mesh(mesh));
}
