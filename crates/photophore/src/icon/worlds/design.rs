//! Design and vector (world 5), drawn from its rows of `docs/icons/catalogue.md`.

use super::icon;
use crate::icon::Group::Design;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, line, outline, placed, ring, rrect, soft, turned,
};
use crate::icon::{IconDef, Kind, Part};

/// A node of a path: a small filled square, as `bezier` draws it.
fn node(cx: f32, cy: f32) -> Part {
    Part {
        points: rrect(cx - 1.7, cy - 1.7, 3.4, 3.4, 0.9),
        closed: true,
        kind: Kind::Dot,
    }
}

/// A node not selected, or an open end: a small square outline.
fn hollow(cx: f32, cy: f32) -> Part {
    outline(rrect(cx - 1.6, cy - 1.6, 3.2, 3.2, 0.9))
}

/// An open path along a quadratic curve.
fn quad(a: (f32, f32), c: (f32, f32), b: (f32, f32), from: f32, to: f32) -> Part {
    let points = (0..=20)
        .map(|i| {
            let t = from + (to - from) * i as f32 / 20.0;
            let u = 1.0 - t;
            (
                u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
            )
        })
        .collect();
    Part {
        points,
        closed: false,
        kind: Kind::Line,
    }
}

/// An arrowhead whose tip is at `tip`, pointing along `dir` (a unit vector).
fn head(tip: (f32, f32), dir: (f32, f32), size: f32) -> Part {
    let (px, py) = (-dir.1, dir.0);
    bend(
        &[
            (
                tip.0 - dir.0 * size + px * size * 0.85,
                tip.1 - dir.1 * size + py * size * 0.85,
            ),
            tip,
            (
                tip.0 - dir.0 * size - px * size * 0.85,
                tip.1 - dir.1 * size - py * size * 0.85,
            ),
        ],
        0.9,
    )
}

/// The pen's nib, upright with its tip down, before it is turned: a nib with its slit and
/// breather hole, and the narrower band of the barrel above it.
fn nib() -> Vec<Part> {
    vec![
        body(soft(
            &[
                (0.0, 10.8),
                (-5.6, 1.0),
                (-5.6, -3.4),
                (5.6, -3.4),
                (5.6, 1.0),
            ],
            1.5,
            true,
        )),
        cut(line(&[(0.0, 9.8), (0.0, 3.2)])),
        Part {
            points: ring(0.0, 1.4, 1.5),
            closed: true,
            kind: Kind::CutBody,
        },
        body(rrect(-3.4, -10.0, 6.8, 3.8, 1.4)),
    ]
}

/// The nib turned so its tip points down to the left, as a pen tool does.
fn pen(k: f32, dx: f32, dy: f32) -> Vec<Part> {
    // (Its middle is a little below the centre: lifted to sit in the middle when turned.)
    let turned_nib: Vec<Part> = placed(nib(), 1.0, 0.0, -0.4)
        .into_iter()
        .map(|p| turned(p, 45.0))
        .collect();
    placed(turned_nib, k, dx, dy)
}

pub(crate) fn icons() -> Vec<IconDef> {
    // The path the join, break and simplify icons draw: a smile from upper left to upper right.
    let smile = ((-8.6, -3.6), (0.0, 10.2), (8.6, -3.6));
    vec![
        // ---- the pen group
        icon(
            "pen-tool",
            Design,
            &["pen", "nib", "vector", "path", "draw"],
            pen(1.0, 0.0, 0.0),
        ),
        icon(
            "pen-add",
            Design,
            &["add point", "anchor", "node", "plus"],
            {
                let mut parts = pen(0.72, -2.4, 2.4);
                parts.push(line(&[(4.4, -6.8), (9.2, -6.8)]));
                parts.push(line(&[(6.8, -9.2), (6.8, -4.4)]));
                parts
            },
        ),
        icon(
            "pen-remove",
            Design,
            &["delete point", "remove anchor", "node"],
            {
                let mut parts = pen(0.72, -2.4, 2.4);
                parts.push(line(&[(4.4, -6.8), (9.2, -6.8)]));
                parts
            },
        ),
        icon(
            "pen-curvature",
            Design,
            &["curvature", "smooth pen", "curve tool"],
            {
                let mut parts = pen(0.72, -2.4, 2.4);
                parts.push(Part {
                    points: arc(4.4, -2.8, 5.2, 235.0, 325.0),
                    closed: false,
                    kind: Kind::Line,
                });
                parts
            },
        ),
        // ---- nodes
        icon(
            "node-convert",
            Design,
            &["convert", "anchor", "corner to smooth"],
            vec![
                bend(&[(-8.4, 7.0), (0.0, -4.6), (8.4, 7.0)], 1.4),
                node(0.0, -4.6),
            ],
        ),
        icon(
            "node-corner",
            Design,
            &["sharp", "corner point", "cusp"],
            vec![
                bend(&[(-8.6, 5.4), (3.2, 5.4), (3.2, -8.6)], 0.6),
                node(3.2, 5.4),
            ],
        ),
        icon(
            "node-smooth",
            Design,
            &["smooth point", "tangent", "curve point"],
            vec![
                quad((-9.0, 1.2), (-3.0, 3.4), (0.0, 0.0), 0.0, 1.0),
                quad((0.0, 0.0), (3.0, -3.4), (9.0, -1.2), 0.0, 1.0),
                line(&[(-4.2, 4.7), (4.2, -4.7)]),
                dot(-4.2, 4.7, 1.25),
                dot(4.2, -4.7, 1.25),
                node(0.0, 0.0),
            ],
        ),
        icon(
            "node-mirror",
            Design,
            &["symmetric", "mirror handles", "equal"],
            vec![
                line(&[(-7.6, 0.0), (7.6, 0.0)]),
                dot(-7.9, 0.0, 1.4),
                dot(7.9, 0.0, 1.4),
                node(0.0, 0.0),
                // The handles' equal lengths, marked as geometry marks them.
                line(&[(-4.4, -2.4), (-4.4, 2.4)]),
                line(&[(4.4, -2.4), (4.4, 2.4)]),
            ],
        ),
        // ---- paths
        icon(
            "path-join",
            Design,
            &["join", "connect", "merge points"],
            vec![quad(smile.0, smile.1, smile.2, 0.0, 1.0), node(0.0, 3.3)],
        ),
        icon(
            "path-break",
            Design,
            &["break", "split", "cut path", "open"],
            vec![
                quad(smile.0, smile.1, smile.2, 0.0, 0.26),
                quad(smile.0, smile.1, smile.2, 0.74, 1.0),
                hollow(-4.3, 1.8),
                hollow(4.3, 1.8),
            ],
        ),
        icon(
            "path-close",
            Design,
            &["close path", "closed", "loop"],
            vec![
                // A path open on its right, its two ends nodes, and the dashed segment that
                // closes it.
                bend(&[(6.4, -7.0), (-7.6, -7.0), (-7.6, 7.0), (6.4, 7.0)], 3.4),
                node(7.0, -7.0),
                node(7.0, 7.0),
                line(&[(7.0, -2.6), (7.0, -1.2)]),
                line(&[(7.0, 1.2), (7.0, 2.6)]),
            ],
        ),
        icon(
            "path-reverse",
            Design,
            &["reverse", "direction", "flip path"],
            {
                // An S from lower left to upper right, an arrowhead at each end pointing out.
                let a = quad((-8.6, 4.6), (-3.0, -4.0), (0.0, 0.0), 0.0, 1.0);
                let b = quad((0.0, 0.0), (3.0, 4.0), (8.6, -4.6), 0.0, 1.0);
                let start_dir = {
                    let (dx, dy): (f32, f32) = (-8.6 - -3.0, 4.6 - -4.0);
                    let l: f32 = (dx * dx + dy * dy).sqrt();
                    (dx / l, dy / l)
                };
                let end_dir = {
                    let (dx, dy): (f32, f32) = (8.6 - 3.0, -4.6 - 4.0);
                    let l: f32 = (dx * dx + dy * dy).sqrt();
                    (dx / l, dy / l)
                };
                vec![
                    a,
                    b,
                    head((-8.6, 4.6), start_dir, 2.6),
                    head((8.6, -4.6), end_dir, 2.6),
                ]
            },
        ),
        icon(
            "path-simplify",
            Design,
            &["simplify", "smooth", "reduce nodes"],
            {
                let zig = [
                    (-8.4, -5.0),
                    (-5.2, -8.0),
                    (-1.8, -4.4),
                    (1.6, -8.0),
                    (5.0, -4.4),
                    (8.4, -6.6),
                ];
                let mut parts = vec![bend(&zig, 0.5)];
                parts.extend(zig.iter().map(|&(x, y)| dot(x, y, 1.0)));
                parts.push(quad((-8.0, 7.6), (0.0, 0.4), (8.0, 7.6), 0.0, 1.0));
                parts.push(node(-8.0, 7.6));
                parts.push(node(8.0, 7.6));
                parts
            },
        ),
        icon(
            "path-offset",
            Design,
            &["offset", "contour", "inset path", "outset"],
            vec![
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 4.6)),
                outline(rrect(-4.2, -4.2, 6.6, 6.6, 1.8)),
                line(&[(3.6, 3.6), (6.2, 6.2)]),
                head((6.4, 6.4), (0.7071, 0.7071), 2.2),
            ],
        ),
    ]
}
