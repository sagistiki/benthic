//! Helpers shared by the tests.

use egui::Pos2;
use egui::epaint::{ClippedShape, Shape};

/// Every point a shape is drawn at that is NaN, described. (`visual_bounding_rect`
/// cannot see a NaN point, since `f32::min` and `max` skip NaN.)
pub fn bad_points(shapes: &[ClippedShape]) -> Vec<String> {
    let mut bad = Vec::new();
    for clipped in shapes {
        walk(&clipped.shape, &mut bad);
    }
    bad
}

fn walk(shape: &Shape, bad: &mut Vec<String>) {
    let mut check = |p: Pos2, what: &str| {
        if p.x.is_nan() || p.y.is_nan() {
            bad.push(format!("{what} at {p:?}"));
        }
    };
    match shape {
        Shape::Noop => {}
        Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, bad)),
        Shape::Circle(c) => check(c.center, "circle"),
        Shape::Ellipse(e) => check(e.center, "ellipse"),
        Shape::LineSegment { points, .. } => points.iter().for_each(|p| check(*p, "segment")),
        Shape::Path(path) => path.points.iter().for_each(|p| check(*p, "path")),
        Shape::Rect(r) => {
            check(r.rect.min, "rect");
            check(r.rect.max, "rect");
        }
        Shape::Text(t) => check(t.pos, "text"),
        Shape::Mesh(m) => m.vertices.iter().for_each(|v| check(v.pos, "mesh")),
        Shape::QuadraticBezier(b) => b.points.iter().for_each(|p| check(*p, "bezier")),
        Shape::CubicBezier(b) => b.points.iter().for_each(|p| check(*p, "bezier")),
        Shape::Clear(r) => {
            check(r.min, "clear");
            check(r.max, "clear");
        }
        Shape::Band(b) => b.points.iter().for_each(|p| {
            check(Pos2::new(p.x, p.y.min), "band");
            check(Pos2::new(p.x, p.y.max), "band");
        }),
        Shape::Callback(c) => {
            check(c.rect.min, "callback");
            check(c.rect.max, "callback");
        }
    }
}
