//! Shapes: the squircle, and how soft every corner is.

use egui::{Pos2, Rect, pos2};

/// How soft every corner of the interface is. Sagi chose Soft (`docs/design-decisions.md` row 5).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Softness {
    Crisp,
    #[default]
    Soft,
    Softer,
    /// Circular corners, as round as the shape allows, up to 28 points.
    Round,
}

impl Softness {
    /// What every radius is multiplied by; `None` for `Round`, whose corners take their own size.
    pub fn scale(self) -> Option<f32> {
        match self {
            Softness::Crisp => Some(0.55),
            Softness::Soft => Some(1.0),
            Softness::Softer => Some(1.5),
            Softness::Round => None,
        }
    }
}

/// The outline of a rectangle whose corners ease into its sides, passing where a circle of
/// `radius` would. Clockwise and convex; empty for a rectangle with no area.
pub fn squircle(rect: Rect, radius: f32) -> Vec<Pos2> {
    let half = rect.width().min(rect.height()) / 2.0;
    // A corner that eases in takes about 1.53 times the room of a circular one.
    let wanted = (radius * 1.5287).max(0.01);
    let extent = wanted.min(half);
    // With all its room the corner is a superellipse of power 3.3, which passes
    // where a circle of `radius` would. Squeezed for room, it moves toward a circle.
    let power = 2.0 + 1.3 * (extent / wanted);
    superellipse(rect, extent, power)
}

/// The shape of an app icon: one superellipse corner to corner.
pub fn icon_tile(rect: Rect) -> Vec<Pos2> {
    superellipse(rect, rect.width().min(rect.height()) / 2.0, 5.0)
}

/// `rect`'s outline at `radius`, as soft as `softness` says.
pub fn outline(rect: Rect, radius: f32, softness: Softness) -> Vec<Pos2> {
    match softness.scale() {
        Some(k) => squircle(rect, radius * k),
        None => superellipse(rect, corner_radius(rect, radius, softness), 2.0),
    }
}

/// The radius a rounded-rect shadow under `outline(rect, radius, softness)` should use.
pub fn corner_radius(rect: Rect, radius: f32, softness: Softness) -> f32 {
    let half = rect.width().min(rect.height()) / 2.0;
    // (A radius below nothing, or none at all, is a square corner.)
    let radius = if radius.is_nan() {
        0.0
    } else {
        radius.max(0.0)
    };
    match softness.scale() {
        Some(k) => (radius * k).min(half),
        None => half.min(28.0),
    }
}

fn superellipse(rect: Rect, extent: f32, power: f32) -> Vec<Pos2> {
    let has_area = |v: f32| v.is_finite() && v > 0.0;
    if !has_area(rect.width()) || !has_area(rect.height()) {
        return Vec::new();
    }
    const STEPS: usize = 18;
    let extent = extent.max(0.0);
    let e = 2.0 / power;
    let quarter: Vec<(f32, f32)> = (0..=STEPS)
        .map(|i| {
            let t = i as f32 / STEPS as f32 * std::f32::consts::FRAC_PI_2;
            // At a quarter turn the cosine comes out a hair below zero, and a power of that is not a number.
            (
                extent * t.cos().max(0.0).powf(e),
                extent * t.sin().max(0.0).powf(e),
            )
        })
        .collect();
    let (l, r, t, b) = (
        rect.left() + extent,
        rect.right() - extent,
        rect.top() + extent,
        rect.bottom() - extent,
    );
    let mut points = Vec::with_capacity(4 * (STEPS + 1));
    points.extend(quarter.iter().map(|&(x, y)| pos2(l - x, t - y))); // left side up to the top
    points.extend(quarter.iter().rev().map(|&(x, y)| pos2(r + x, t - y))); // top across to the right
    points.extend(quarter.iter().map(|&(x, y)| pos2(r + x, b + y))); // right side down
    points.extend(quarter.iter().rev().map(|&(x, y)| pos2(l - x, b + y))); // bottom back to the left
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::vec2;

    fn convex(points: &[Pos2]) -> bool {
        let n = points.len();
        (0..n).all(|i| {
            let (a, b, c) = (points[i], points[(i + 1) % n], points[(i + 2) % n]);
            (b - a).x * (c - b).y - (b - a).y * (c - b).x >= -1e-3
        })
    }
    #[test]
    fn a_radius_below_nothing_is_nothing() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 40.0));
        for softness in [Softness::Crisp, Softness::Soft, Softness::Softer] {
            assert_eq!(corner_radius(rect, -5.0, softness), 0.0);
            assert_eq!(corner_radius(rect, f32::NAN, softness), 0.0);
            assert_eq!(corner_radius(rect, f32::NEG_INFINITY, softness), 0.0);
        }
    }
    #[test]
    fn a_squircle_is_finite_convex_and_inside_its_rect() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(200.0, 60.0));
        for radius in [0.0, 4.0, 14.0, 30.0, 500.0] {
            let p = squircle(rect, radius);
            assert!(
                p.iter().all(|q| q.x.is_finite() && q.y.is_finite()),
                "radius {radius}"
            );
            assert!(
                p.iter().all(|q| rect.expand(0.01).contains(*q)),
                "radius {radius}"
            );
            assert!(convex(&p), "radius {radius}");
        }
    }
    #[test]
    fn a_squircle_is_the_same_on_both_sides() {
        let rect = Rect::from_center_size(pos2(0.0, 0.0), vec2(120.0, 80.0));
        let p = squircle(rect, 20.0);
        for q in &p {
            assert!(
                p.iter()
                    .any(|m| (m.x + q.x).abs() < 1e-3 && (m.y - q.y).abs() < 1e-3)
            );
        }
    }
    #[test]
    fn it_passes_where_a_circle_of_that_radius_would() {
        // On the corner's diagonal, within a third of a point.
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0));
        let r = 20.0_f32;
        let on_circle = r * (1.0 - std::f32::consts::FRAC_1_SQRT_2);
        let nearest = squircle(rect, r)
            .iter()
            .map(|q| (q.x - q.y).abs() + (q.x - on_circle).abs())
            .fold(f32::MAX, f32::min);
        assert!(nearest < 0.7, "{nearest}");
    }
    #[test]
    fn nothing_for_a_rect_with_no_area() {
        // Review Focus 1
        assert!(squircle(Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 40.0)), 10.0).is_empty());
        assert!(squircle(Rect::from_min_max(pos2(10.0, 10.0), pos2(0.0, 0.0)), 10.0).is_empty());
        assert!(squircle(Rect::NAN, 10.0).is_empty());
    }
    #[test]
    fn softness_scales_the_radius() {
        assert_eq!(Softness::default(), Softness::Soft);
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0));
        assert_eq!(outline(rect, 20.0, Softness::Soft), squircle(rect, 20.0));
        assert_eq!(
            outline(rect, 20.0, Softness::Crisp),
            squircle(rect, 20.0 * 0.55)
        );
        assert_eq!(corner_radius(rect, 20.0, Softness::Softer), 30.0);
        assert_eq!(corner_radius(rect, 20.0, Softness::Round), 28.0);
        let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(120.0, 40.0));
        assert_eq!(corner_radius(small, 20.0, Softness::Round), 20.0);
    }
}
