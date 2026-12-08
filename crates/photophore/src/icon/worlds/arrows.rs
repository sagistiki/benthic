//! Arrows and navigation (world 2), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Heads follow the kit's `arrow-right`: two arms at 45° to the shaft, as long back as
//! they are wide (5.6 for a single arrow), eased at the tip. Chevrons follow
//! `chevron-left`: 6.4 wide, 13 tall.

use crate::icon::Group::Arrows;
use crate::icon::geometry::{arc, bend, dot, fill, line, soft};
use crate::icon::{IconDef, Kind, Part};

use super::icon;

/// An arrowhead like `arrow-right`'s, its tip at `tip`, pointing along `dir`.
fn tip_head(tip: (f32, f32), dir: (f32, f32), size: f32) -> Part {
    let len = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
    let (dx, dy) = (dir.0 / len, dir.1 / len);
    let (px, py) = (-dy, dx);
    bend(
        &[
            (tip.0 - dx * size + px * size, tip.1 - dy * size + py * size),
            tip,
            (tip.0 - dx * size - px * size, tip.1 - dy * size - py * size),
        ],
        (1.5 * size / 5.6).max(1.0),
    )
}

/// A straight arrow from `from` to its tip at `to`.
fn arrow(from: (f32, f32), to: (f32, f32), size: f32) -> Vec<Part> {
    let dir = (to.0 - from.0, to.1 - from.1);
    let len = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
    let back = (to.0 - dir.0 / len * 0.4, to.1 - dir.1 / len * 0.4);
    vec![line(&[from, back]), tip_head(to, dir, size)]
}

/// A diagonal arrow with an open corner head, as `external` draws it. `sx`, `sy` give
/// the corner it points to.
fn diagonal(sx: f32, sy: f32) -> Vec<Part> {
    vec![
        line(&[(-7.0 * sx, -7.0 * sy), (6.6 * sx, 6.6 * sy)]),
        bend(
            &[
                (-1.6 * sx, 7.0 * sy),
                (7.0 * sx, 7.0 * sy),
                (7.0 * sx, -1.6 * sy),
            ],
            1.5,
        ),
    ]
}

/// A chevron like `chevron-left`'s, its tip at `tip`, pointing along an axis `dir`.
fn chevron(tip: (f32, f32), dir: (f32, f32)) -> Part {
    let (bx, by) = (-dir.0 * 6.4, -dir.1 * 6.4);
    let (px, py) = (-dir.1 * 6.5, dir.0 * 6.5);
    bend(
        &[
            (tip.0 + bx + px, tip.1 + by + py),
            tip,
            (tip.0 + bx - px, tip.1 + by - py),
        ],
        1.6,
    )
}

/// A smaller chevron for pairs.
fn small_chevron(tip: (f32, f32), dir: (f32, f32)) -> Part {
    let (bx, by) = (-dir.0 * 5.4, -dir.1 * 5.4);
    let (px, py) = (-dir.1 * 5.6, dir.0 * 5.6);
    bend(
        &[
            (tip.0 + bx + px, tip.1 + by + py),
            tip,
            (tip.0 + bx - px, tip.1 + by - py),
        ],
        1.4,
    )
}

/// A small solid triangle pointing along an axis `dir`.
fn caret(dir: (f32, f32)) -> Vec<Part> {
    let m = |(x, y): (f32, f32)| (x * dir.0 - y * dir.1, x * dir.1 + y * dir.0);
    vec![fill(soft(
        &[m((-2.8, -5.6)), m((4.4, 0.0)), m((-2.8, 5.6))],
        1.2,
        true,
    ))]
}

/// A line that runs along `path` and ends in a head pointing along `dir`.
fn turning(path: &[(f32, f32)], dir: (f32, f32)) -> Vec<Part> {
    let end = *path.last().unwrap();
    let mut shaft = path.to_vec();
    let last = shaft.len() - 1;
    shaft[last] = (end.0 - dir.0 * 0.4, end.1 - dir.1 * 0.4);
    vec![bend(&shaft, 4.0), tip_head(end, dir, 4.6)]
}

/// An open arc from `from` to `to` degrees (y down), as a line.
fn open_arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Part {
    Part {
        points: arc(cx, cy, r, from, to),
        closed: false,
        kind: Kind::Line,
    }
}

/// The point at `deg` on a circle, and the way along it as the angle grows.
fn on_circle(cx: f32, cy: f32, r: f32, deg: f32) -> ((f32, f32), (f32, f32)) {
    let t = deg.to_radians();
    ((cx + r * t.cos(), cy + r * t.sin()), (-t.sin(), t.cos()))
}

/// A square whose own outline turns: its top edge runs into a head pointing along the
/// turn, gaps on the top and left; `s` is 1 for clockwise, -1 for counter-clockwise.
fn rotate_90(s: f32) -> Vec<Part> {
    let mut parts = vec![
        bend(&[(-0.4, -6.6), (-7.6, -6.6), (-7.6, 0.4)], 2.6),
        tip_head((0.0, -6.6), (1.0, 0.0), 3.0),
        bend(
            &[
                (-7.6, 4.2),
                (-7.6, 8.6),
                (7.6, 8.6),
                (7.6, -6.6),
                (3.8, -6.6),
            ],
            2.6,
        ),
    ];
    if s < 0.0 {
        for part in &mut parts {
            for p in &mut part.points {
                p.0 = -p.0;
            }
        }
    }
    parts
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- straight arrows
        icon(
            "arrow-up-right",
            Arrows,
            &["diagonal", "northeast", "go to"],
            diagonal(1.0, -1.0),
        ),
        icon(
            "arrow-up-left",
            Arrows,
            &["diagonal", "northwest"],
            diagonal(-1.0, -1.0),
        ),
        icon(
            "arrow-down-right",
            Arrows,
            &["diagonal", "southeast"],
            diagonal(1.0, 1.0),
        ),
        icon(
            "arrow-down-left",
            Arrows,
            &["diagonal", "southwest"],
            diagonal(-1.0, 1.0),
        ),
        icon(
            "arrow-left-right",
            Arrows,
            &["width", "horizontal", "both ways"],
            vec![
                line(&[(-7.6, 0.0), (7.6, 0.0)]),
                tip_head((-8.0, 0.0), (-1.0, 0.0), 4.4),
                tip_head((8.0, 0.0), (1.0, 0.0), 4.4),
            ],
        ),
        icon(
            "arrow-up-down",
            Arrows,
            &["height", "vertical", "both ways"],
            vec![
                line(&[(0.0, -7.6), (0.0, 7.6)]),
                tip_head((0.0, -8.0), (0.0, -1.0), 4.4),
                tip_head((0.0, 8.0), (0.0, 1.0), 4.4),
            ],
        ),
        icon("arrow-up-to-line", Arrows, &["to top", "first", "top"], {
            let mut parts = vec![line(&[(-7.6, -8.4), (7.6, -8.4)])];
            parts.extend(arrow((0.0, 8.6), (0.0, -3.8), 5.0));
            parts
        }),
        icon(
            "arrow-down-to-line",
            Arrows,
            &["to bottom", "last", "end"],
            {
                let mut parts = vec![line(&[(-7.6, 8.4), (7.6, 8.4)])];
                parts.extend(arrow((0.0, -8.6), (0.0, 3.8), 5.0));
                parts
            },
        ),
        icon(
            "arrow-left-to-line",
            Arrows,
            &["to start", "home", "beginning"],
            {
                let mut parts = vec![line(&[(-8.4, -7.6), (-8.4, 7.6)])];
                parts.extend(arrow((8.6, 0.0), (-3.8, 0.0), 5.0));
                parts
            },
        ),
        icon("arrow-right-to-line", Arrows, &["tab key", "to end"], {
            let mut parts = vec![line(&[(8.4, -7.6), (8.4, 7.6)])];
            parts.extend(arrow((-8.6, 0.0), (3.8, 0.0), 5.0));
            parts
        }),
        // ---- chevrons
        icon(
            "chevrons-left",
            Arrows,
            &["double chevron", "first", "rewind"],
            vec![
                small_chevron((-6.3, 0.0), (-1.0, 0.0)),
                small_chevron((0.9, 0.0), (-1.0, 0.0)),
            ],
        ),
        icon(
            "chevrons-right",
            Arrows,
            &["overflow", "more tools", "double chevron"],
            vec![
                small_chevron((6.3, 0.0), (1.0, 0.0)),
                small_chevron((-0.9, 0.0), (1.0, 0.0)),
            ],
        ),
        icon(
            "chevrons-up",
            Arrows,
            &["double up", "raise"],
            vec![
                small_chevron((0.0, -6.3), (0.0, -1.0)),
                small_chevron((0.0, 0.9), (0.0, -1.0)),
            ],
        ),
        icon(
            "chevrons-down",
            Arrows,
            &["double down", "show more"],
            vec![
                small_chevron((0.0, 6.3), (0.0, 1.0)),
                small_chevron((0.0, -0.9), (0.0, 1.0)),
            ],
        ),
        icon(
            "chevrons-horizontal",
            Arrows,
            &["scrub", "stepper", "horizontal"],
            vec![
                small_chevron((-8.2, 0.0), (-1.0, 0.0)),
                small_chevron((8.2, 0.0), (1.0, 0.0)),
            ],
        ),
        icon(
            "chevrons-vertical-in",
            Arrows,
            &["collapse all", "fold", "inward"],
            vec![
                bend(&[(-4.6, -7.4), (0.0, -2.8), (4.6, -7.4)], 1.4),
                bend(&[(-4.6, 7.4), (0.0, 2.8), (4.6, 7.4)], 1.4),
            ],
        ),
        icon(
            "chevron-first",
            Arrows,
            &["first page", "start"],
            vec![
                line(&[(-4.9, -6.5), (-4.9, 6.5)]),
                chevron((-1.5, 0.0), (-1.0, 0.0)),
            ],
        ),
        icon(
            "chevron-last",
            Arrows,
            &["last page", "end"],
            vec![
                line(&[(4.9, -6.5), (4.9, 6.5)]),
                chevron((1.5, 0.0), (1.0, 0.0)),
            ],
        ),
        // ---- carets
        icon(
            "caret-right",
            Arrows,
            &["disclosure", "expand row", "triangle"],
            caret((1.0, 0.0)),
        ),
        icon(
            "caret-down",
            Arrows,
            &["disclosure open", "dropdown"],
            caret((0.0, 1.0)),
        ),
        icon(
            "caret-up",
            Arrows,
            &["sort indicator", "increase"],
            caret((0.0, -1.0)),
        ),
        icon(
            "caret-left",
            Arrows,
            &["disclosure rtl", "decrease"],
            caret((-1.0, 0.0)),
        ),
        // ---- turning arrows
        icon(
            "corner-down-left",
            Arrows,
            &["return", "enter", "newline"],
            turning(&[(7.6, -8.0), (7.6, 3.6), (-8.0, 3.6)], (-1.0, 0.0)),
        ),
        icon(
            "corner-down-right",
            Arrows,
            &["child", "nested", "sub-item"],
            turning(&[(-7.6, -8.0), (-7.6, 3.6), (8.0, 3.6)], (1.0, 0.0)),
        ),
        icon(
            "corner-left-up",
            Arrows,
            &["parent", "up a level", "enclosing"],
            turning(&[(8.0, 7.6), (-3.2, 7.6), (-3.2, -8.0)], (0.0, -1.0)),
        ),
        // ---- rotation
        icon(
            "rotate-cw",
            Arrows,
            &["rotate right", "90", "clockwise"],
            rotate_90(1.0),
        ),
        icon(
            "rotate-ccw",
            Arrows,
            &["rotate left", "90", "counter-clockwise"],
            rotate_90(-1.0),
        ),
        icon("rotate", Arrows, &["rotate tool", "angle", "spin"], {
            // The rotate cursor: a quarter arc round a pivot at the lower left, a head at each end.
            let (cx, cy, r) = (-6.0, 6.0, 12.0);
            let (a, wa) = on_circle(cx, cy, r, 265.0);
            let (b, wb) = on_circle(cx, cy, r, 365.0);
            vec![
                open_arc(cx, cy, r, 268.0, 362.0),
                tip_head(a, (-wa.0, -wa.1), 3.4),
                tip_head(b, wb, 3.4),
                dot(cx, cy, 1.8),
            ]
        }),
        // ---- fitting and resizing
        icon(
            "fit-width",
            Arrows,
            &["fit width", "stretch horizontal"],
            vec![
                line(&[(-8.6, -6.0), (-8.6, 6.0)]),
                line(&[(8.6, -6.0), (8.6, 6.0)]),
                line(&[(-5.0, 0.0), (5.0, 0.0)]),
                tip_head((-5.4, 0.0), (-1.0, 0.0), 3.6),
                tip_head((5.4, 0.0), (1.0, 0.0), 3.6),
            ],
        ),
        icon(
            "fit-height",
            Arrows,
            &["fit height", "stretch vertical"],
            vec![
                line(&[(-6.0, -8.6), (6.0, -8.6)]),
                line(&[(-6.0, 8.6), (6.0, 8.6)]),
                line(&[(0.0, -5.0), (0.0, 5.0)]),
                tip_head((0.0, -5.4), (0.0, -1.0), 3.6),
                tip_head((0.0, 5.4), (0.0, 1.0), 3.6),
            ],
        ),
        icon(
            "shrink",
            Arrows,
            &["minimize", "reduce", "inward"],
            vec![
                line(&[(8.6, -8.6), (2.0, -2.0)]),
                bend(&[(1.4, -7.0), (1.4, -1.4), (7.0, -1.4)], 1.4),
                line(&[(-8.6, 8.6), (-2.0, 2.0)]),
                bend(&[(-1.4, 7.0), (-1.4, 1.4), (-7.0, 1.4)], 1.4),
            ],
        ),
        // ---- branching
        icon(
            "arrows-merge",
            Arrows,
            &["merge", "join", "combine"],
            vec![
                bend(&[(-7.2, -8.6), (0.0, -1.4), (0.0, 7.6)], 2.6),
                bend(&[(7.2, -8.6), (0.0, -1.4), (0.0, 7.6)], 2.6),
                tip_head((0.0, 8.0), (0.0, 1.0), 4.4),
            ],
        ),
        icon(
            "arrows-split",
            Arrows,
            &["split", "fork", "divide"],
            vec![
                // One line up from the bottom, forking at 45° into two arrows.
                bend(&[(0.0, 8.6), (0.0, 0.0), (-7.2, -7.2)], 2.6),
                bend(&[(0.0, 8.6), (0.0, 0.0), (7.2, -7.2)], 2.6),
                tip_head((-7.6, -7.6), (-1.0, -1.0), 3.4),
                tip_head((7.6, -7.6), (1.0, -1.0), 3.4),
            ],
        ),
        icon(
            "undo-all",
            Arrows,
            &["reset", "revert", "restore defaults"],
            {
                // The kit's `undo`, its head stopped against a bar on the left: undo all the way back.
                let dx = 1.8;
                let mut path = vec![(-6.2, -3.0), (2.5 + dx, -3.0)];
                path.extend(arc(2.5 + dx, 2.5, 5.5, -90.0, 90.0).into_iter().skip(1));
                path.push((-1.5 + dx, 8.0));
                vec![
                    line(&[(-9.0, -8.0), (-9.0, 2.0)]),
                    bend(&[(-1.6, -7.6), (-6.2, -3.0), (-1.6, 1.6)], 1.4),
                    Part {
                        points: path,
                        closed: false,
                        kind: Kind::Line,
                    },
                ]
            },
        ),
    ]
}
