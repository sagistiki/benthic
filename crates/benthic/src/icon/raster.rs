//! An icon drawn once into a mask, with tiny-skia, as the approved sheets were drawn:
//! round ends and joins, solid fills, and true holes where a part cuts or clears.

use tiny_skia::{
    BlendMode, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform,
};

use super::geometry::{Kind, Part, solid_stroke};

/// A mask of an icon: alpha only, `side` × `side` pixels, its 24-unit box scaled to fit.
pub fn rasterise(parts: &[Part], solid: bool, side: u32) -> Vec<u8> {
    rasterise_widths(parts, &[], solid, side)
}

/// The same, each part's lines drawn `widths[i]` as wide (1 where not given); a part at
/// nothing is not drawn.
pub(crate) fn rasterise_widths(parts: &[Part], widths: &[f32], solid: bool, side: u32) -> Vec<u8> {
    let side = side.clamp(1, 1024);
    let Some(mut pixmap) = Pixmap::new(side, side) else {
        return vec![0; (side * side) as usize];
    };
    let k = side as f32 / 24.0;
    let transform =
        Transform::from_scale(k, k).post_translate(side as f32 / 2.0, side as f32 / 2.0);
    // (A fine line is never drawn thinner than 1.2 pixels: it would fade away.)
    let fine = 1.5_f32.max(1.2 / k);
    let heavy = solid_stroke(parts);
    // Only a plain `Kind::Fill` keeps sibling `Body` parts as outlines in solid mode;
    // `Kind::CutFill` belongs to a contained variant whose outer `Body` must fill solid.
    let keeps_outlines = parts.iter().any(|p| p.kind == Kind::Fill);
    let mut ink = Paint::default();
    ink.set_color_rgba8(255, 255, 255, 255);
    let hole = Paint {
        blend_mode: BlendMode::Clear,
        ..Paint::default()
    };
    for (i, part) in parts.iter().enumerate() {
        let scale = widths.get(i).copied().unwrap_or(1.0).clamp(0.0, 1.0);
        if scale <= 0.02 {
            continue;
        }
        let Some(path) = path_of(&part.points, part.closed) else {
            continue;
        };
        let stroke = |width: f32| Stroke {
            width: width * scale,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        let mut draw = |paint: &Paint, fill: bool, width: Option<f32>| {
            if fill {
                pixmap.fill_path(&path, paint, FillRule::Winding, transform, None);
            }
            if let Some(w) = width {
                pixmap.stroke_path(&path, paint, &stroke(w), transform, None);
            }
        };
        match (part.kind, solid) {
            // An icon whose meaning is its fill keeps its bodies as outlines when solid.
            (Kind::Body, true) if keeps_outlines => draw(&ink, false, Some(heavy)),
            (Kind::Cut, true) if keeps_outlines => draw(&ink, false, Some(heavy)),
            (Kind::CutBody, true) if keeps_outlines => draw(&hole, false, Some(heavy)),
            (Kind::Fill, false) => draw(&ink, true, Some(fine)),
            (Kind::Fill, true) => draw(&ink, true, Some(heavy)),
            (Kind::CutFill, false) => draw(&ink, true, Some(fine)),
            (Kind::CutFill, true) => draw(&hole, true, Some(1.0)),
            (Kind::Line, false)
            | (Kind::Body, false)
            | (Kind::Cut, false)
            | (Kind::CutBody, false) => draw(&ink, false, Some(fine)),
            (Kind::Line, true) => draw(&ink, false, Some(heavy)),
            (Kind::Body, true) => draw(&ink, true, Some(1.0)),
            (Kind::Cut, true) => draw(&hole, false, Some(1.7)),
            (Kind::Cover, false) => {
                draw(&hole, true, None);
                draw(&ink, false, Some(fine));
            }
            (Kind::Cover, true) => {
                draw(&ink, true, None);
                draw(&hole, false, Some(1.2));
            }
            (Kind::Dot, _) | (Kind::CutDot, false) => draw(&ink, true, None),
            (Kind::CutDot, true) => draw(&hole, true, None),
            (Kind::CutBody, true) => draw(&hole, true, Some(1.0)),
            (Kind::Gap, false) => draw(&hole, false, Some(4.2)),
            (Kind::Gap, true) => draw(&hole, false, Some(5.2)),
            (Kind::Clear, _) => draw(&hole, true, None),
        }
    }
    pixmap.data().chunks_exact(4).map(|px| px[3]).collect()
}

fn path_of(points: &[(f32, f32)], closed: bool) -> Option<tiny_skia::Path> {
    let (first, rest) = points.split_first()?;
    let mut builder = PathBuilder::new();
    builder.move_to(first.0, first.1);
    for p in rest {
        builder.line_to(p.0, p.1);
    }
    if closed {
        builder.close();
    }
    builder.finish()
}

#[cfg(test)]
mod fill_tests {
    use super::*;
    use crate::icon::geometry::{body, contained, slashed};

    fn square(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<(f32, f32)> {
        vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    }

    fn fill(points: Vec<(f32, f32)>) -> Part {
        Part {
            points,
            closed: true,
            kind: Kind::Fill,
        }
    }

    /// Two squares overlapping; `filled` decides which area is the fill.
    fn pair(filled: Vec<(f32, f32)>) -> Vec<Part> {
        vec![
            body(square(-8.0, -8.0, 3.0, 3.0)),
            body(square(-3.0, -3.0, 8.0, 8.0)),
            fill(filled),
        ]
    }

    fn alpha(mask: &[u8], side: u32, x: f32, y: f32) -> u8 {
        // (x, y) on the 24 grid.
        let k = side as f32 / 24.0;
        let (px, py) = (
            (x * k + side as f32 / 2.0) as u32,
            (y * k + side as f32 / 2.0) as u32,
        );
        mask[(py * side + px) as usize]
    }

    #[test]
    fn a_fill_is_filled_in_both_styles() {
        let parts = pair(square(-3.0, -3.0, 3.0, 3.0));
        for solid in [false, true] {
            let m = rasterise(&parts, solid, 96);
            assert!(
                alpha(&m, 96, 0.0, 0.0) > 240,
                "solid {solid}: the overlap is filled"
            );
        }
    }

    #[test]
    fn fills_keep_their_meaning_in_solid() {
        // The overlap filled against the first square filled: in solid (where bodies would be
        // filled whole and look alike) the area that tells them apart stays as drawn.
        let a = rasterise(&pair(square(-3.0, -3.0, 3.0, 3.0)), true, 96);
        let b = rasterise(&pair(square(-8.0, -8.0, 3.0, 3.0)), true, 96);
        assert!(
            alpha(&a, 96, -5.5, -5.5) < 64,
            "intersect: the first square is an outline"
        );
        assert!(alpha(&b, 96, -5.5, -5.5) > 240, "the first square filled");
        assert!(alpha(&a, 96, 0.0, 0.0) > 240 && alpha(&b, 96, 0.0, 0.0) > 240);
        assert!(
            alpha(&a, 96, 5.5, 5.5) < 64 && alpha(&b, 96, 5.5, 5.5) < 64,
            "the second an outline"
        );
    }

    #[test]
    fn fills_morph() {
        let a = pair(square(-3.0, -3.0, 3.0, 3.0));
        let b = vec![
            crate::icon::geometry::line(&[(-6.0, 0.0), (6.0, 0.0)]),
            crate::icon::geometry::line(&[(0.0, -6.0), (0.0, 6.0)]),
        ];
        for solid in [false, true] {
            let plain = crate::icon::Variant::Plain;
            let (a2, b2, plan) = crate::icon::morph::plan_for(
                ("fill-test", plain),
                ("plus-test", plain),
                a.clone(),
                b.clone(),
                solid,
            );
            for t in [0.0, 0.5, 1.0] {
                let (parts, widths) = crate::icon::morph::morph(&a2, &b2, &plan, t);
                let _ = rasterise_widths(&parts, &widths, solid, 24);
            }
        }
    }

    #[test]
    fn variants_of_a_fill() {
        let parts = pair(square(-3.0, -3.0, 3.0, 3.0));
        let off = slashed(parts.clone());
        assert!(
            off.iter().any(|p| p.kind == Kind::Gap),
            "the slash clears its path"
        );
        for square_box in [false, true] {
            let held = contained(parts.clone(), square_box);
            let filled: Vec<&Part> = held.iter().filter(|p| p.kind == Kind::CutFill).collect();
            assert_eq!(filled.len(), 1);
            assert!(
                filled[0].points.iter().all(|(x, y)| x.hypot(*y) < 10.5),
                "the fill stays inside the container"
            );
            // In solid mode, the outer container is filled, the CutFill is carved out,
            // and the inner bodies stay carved as outlines rather than hollowing the container.
            let m = rasterise(&held, true, 96);
            assert!(
                alpha(&m, 96, 0.0, -7.2) > 240,
                "square={square_box}: outer container must be filled solid"
            );
            assert!(
                alpha(&m, 96, 0.0, 0.0) < 20,
                "square={square_box}: CutFill must be cut out of the container"
            );
            assert!(
                alpha(&m, 96, -3.2, -3.2) > 200,
                "square={square_box}: non-fill body interior stays filled inside container"
            );
        }
    }
}
