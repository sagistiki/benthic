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
