//! Design and vector (world 5), drawn from its rows of `docs/icons/catalogue.md`.

use super::icon;
use crate::icon::Group::Design;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, line, outline, placed, ring, rrect, soft, turned,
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

/// A closed shape of the colour behind the icon (`Kind::Clear`): a hole in what is under it.
fn clear(points: Vec<(f32, f32)>) -> Part {
    Part {
        points,
        closed: true,
        kind: Kind::Clear,
    }
}

/// `n` points evenly along a closed path.
fn along(points: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    let m = points.len();
    let seg = |i: usize| {
        let (a, b) = (points[i], points[(i + 1) % m]);
        (b.0 - a.0).hypot(b.1 - a.1)
    };
    let total: f32 = (0..m).map(seg).sum();
    let mut out = Vec::new();
    let (mut i, mut walked) = (0, 0.0);
    for k in 0..n {
        let want = total * k as f32 / n as f32;
        while walked + seg(i) < want {
            walked += seg(i);
            i = (i + 1) % m;
        }
        let (a, b) = (points[i], points[(i + 1) % m]);
        let t = (want - walked) / seg(i).max(1e-6);
        out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
    }
    out
}

/// A closed path drawn as dashes: `n` dashes, each `share` of its stretch.
fn dashed(points: &[(f32, f32)], n: usize, share: f32) -> Vec<Part> {
    let marks = along(points, n * 8);
    (0..n)
        .map(|k| {
            let from = k * 8;
            let to = from + ((8.0 * share).round() as usize).max(1);
            line(&marks[from..=to.min(marks.len() - 1)])
        })
        .collect()
}

/// A path drawn as dots: ink dots (`hole` false) or holes in what is under them (`hole` true).
fn dotted(points: &[(f32, f32)], n: usize, r: f32, hole: bool) -> Vec<Part> {
    along(points, n)
        .into_iter()
        .map(|(x, y)| {
            if hole {
                clear(ring(x, y, r))
            } else {
                dot(x, y, r)
            }
        })
        .collect()
}

/// Two overlapping squares, the first top-left and the second bottom-right; the corners all
/// eased as the family's squares are.
const SQ: f32 = 11.6;
const A0: f32 = -8.6;
const B0: f32 = -3.0;
fn square_a() -> Vec<(f32, f32)> {
    rrect(A0, A0, SQ, SQ, 2.2)
}
fn square_b() -> Vec<(f32, f32)> {
    rrect(B0, B0, SQ, SQ, 2.2)
}
/// The first square less the overlap: an L, its cut edges `g` back from the overlap.
fn l_of_a(g: f32) -> Vec<(f32, f32)> {
    let (e, o) = (A0 + SQ, B0 - g);
    soft(
        &[(A0, A0), (e, A0), (e, o), (o, o), (o, e), (A0, e)],
        1.6,
        true,
    )
}
/// The second square less the overlap.
fn l_of_b(g: f32) -> Vec<(f32, f32)> {
    let (f, e) = (B0 + SQ, A0 + SQ + g);
    soft(
        &[(f, f), (B0, f), (B0, e), (e, e), (e, B0), (f, B0)],
        1.6,
        true,
    )
}
/// The overlap, `g` in from its edges.
fn overlap(g: f32) -> Vec<(f32, f32)> {
    let side = A0 + SQ - B0 - 2.0 * g;
    rrect(B0 + g, B0 + g, side, side, 1.0)
}

/// A thick L-corner (a stroke's join), its outer corner as given.
fn join_l(outer: &[(f32, f32)]) -> Part {
    let mut pts = vec![(-3.6, 9.0), (-8.4, 9.0)];
    pts.extend_from_slice(outer);
    pts.extend([(9.0, -8.4), (9.0, -3.6), (-3.6, -3.6)]);
    fill(soft(&pts, 0.45, true))
}

/// `align-top`'s drawing (one of the 256): a line along the top, a tall and a short bar
/// hanging from it. The other sides turn it.
fn align_top() -> Vec<Part> {
    vec![
        line(&[(-8.6, -8.4), (8.6, -8.4)]),
        body(rrect(-6.2, -5.0, 4.6, 12.6, 1.8)),
        body(rrect(1.6, -5.0, 4.6, 7.4, 1.8)),
    ]
}

/// Centres aligned on a line across the middle: a long bar above a short one, the line
/// through both.
fn align_middle() -> Vec<Part> {
    vec![
        body(rrect(-6.3, -6.6, 12.6, 4.6, 1.8)),
        body(rrect(-3.7, 2.0, 7.4, 4.6, 1.8)),
        line(&[(0.0, -9.0), (0.0, 9.0)]),
    ]
}

fn all_turned(parts: Vec<Part>, deg: f32) -> Vec<Part> {
    parts.into_iter().map(|p| turned(p, deg)).collect()
}

/// A frame of auto layout: a rounded square outline.
fn layout_frame() -> Part {
    outline(rrect(-8.8, -8.8, 17.6, 17.6, 3.8))
}

/// A small diamond (a component's mark), `h` from its middle to each point.
fn diamond(cx: f32, cy: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    soft(
        &[(cx, cy - h), (cx + h, cy), (cx, cy + h), (cx - h, cy)],
        r,
        true,
    )
}

/// The kit's cursor (as `cursor` draws it), scaled by `k` and moved.
fn cursor_shape(k: f32, dx: f32, dy: f32) -> Vec<(f32, f32)> {
    soft(
        &[(-6.6, -8.4), (7.6, -2.6), (1.4, 0.2), (-1.2, 7.6)],
        1.6,
        true,
    )
    .into_iter()
    .map(|(x, y)| (x * k + dx, y * k + dy))
    .collect()
}

/// A wave from `x0` to `x1` at height `y`, `amp` high, as points.
fn wave(x0: f32, x1: f32, y: f32, amp: f32, n: usize) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            (
                x0 + (x1 - x0) * t,
                y - amp * (2.0 * std::f32::consts::PI * t).sin(),
            )
        })
        .collect()
}

/// Squares stacked from the back (top left) to the front (bottom right), each hiding what is
/// behind it; the one at `filled` is filled.
fn stack(corners: &[(f32, f32)], side: f32, filled: usize) -> Vec<Part> {
    let mut parts = Vec::new();
    for (i, &(x, y)) in corners.iter().enumerate() {
        let sq = rrect(x, y, side, side, 2.0);
        if i == filled {
            parts.push(fill(sq));
        } else {
            parts.push(clear(sq.clone()));
            parts.push(outline(sq));
        }
    }
    parts
}

/// Lines of a hatch at 45° (`y = x + c`), cut to the box from `lo` to `hi`.
fn hatch(lo: f32, hi: f32, step: f32) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut c = -(hi - lo) + step / 2.0;
    while c < hi - lo {
        // y = x + c within the box: x from max(lo, lo - c) to min(hi, hi - c).
        let x0 = lo.max(lo - c);
        let x1 = hi.min(hi - c);
        if x1 - x0 > 0.8 {
            parts.push(line(&[(x0, x0 + c), (x1, x1 + c)]));
        }
        c += step;
    }
    parts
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
        // ---- strokes
        icon(
            "stroke-outline",
            Design,
            &["outline stroke", "expand", "convert stroke"],
            {
                // A band along an arc, its two ends round; the path's nodes at the ends.
                let (cy, outer, inner) = (5.2, 9.6, 4.8);
                let mut pts = arc(0.0, cy, outer, 192.0, 348.0);
                pts.extend(arc(0.0, cy, inner, 348.0, 192.0));
                let end = |deg: f32| {
                    let a = deg.to_radians();
                    (7.2 * a.cos(), cy + 7.2 * a.sin())
                };
                let (l, r) = (end(192.0), end(348.0));
                vec![body(soft(&pts, 1.8, true)), node(l.0, l.1), node(r.0, r.1)]
            },
        ),
        icon(
            "stroke-weight",
            Design,
            &["stroke width", "thickness", "line weight"],
            vec![
                line(&[(-8.4, -6.8), (8.4, -6.8)]),
                fill(rrect(-8.4, -2.4, 16.8, 2.6, 1.3)),
                fill(rrect(-8.4, 3.8, 16.8, 4.6, 2.3)),
            ],
        ),
        icon(
            "stroke-taper",
            Design,
            &["width tool", "taper", "profile", "variable width"],
            {
                // A stroke along an S, thick in its middle.
                let centre = |t: f32| {
                    (
                        -9.0 + 18.0 * t,
                        -3.6 * (2.0 * std::f32::consts::PI * t).sin(),
                    )
                };
                let width = |t: f32| 0.9 + 3.0 * (std::f32::consts::PI * t).sin();
                let n = 24;
                let mut top = Vec::new();
                let mut bottom = Vec::new();
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let (x, y) = centre(t);
                    let (x2, y2) = centre((t + 0.01).min(1.0));
                    let (x1, y1) = centre((t - 0.01).max(0.0));
                    let (dx, dy) = (x2 - x1, y2 - y1);
                    let l = dx.hypot(dy).max(1e-6);
                    let (nx, ny) = (-dy / l, dx / l);
                    let w = width(t) / 2.0;
                    top.push((x + nx * w, y + ny * w));
                    bottom.push((x - nx * w, y - ny * w));
                }
                top.extend(bottom.into_iter().rev());
                vec![fill(soft(&top, 0.6, true))]
            },
        ),
        icon(
            "stroke-dashed",
            Design,
            &["dash", "dotted", "dashed line"],
            vec![
                line(&[(-8.4, -4.0), (-4.4, -4.0)]),
                line(&[(-2.0, -4.0), (2.0, -4.0)]),
                line(&[(4.4, -4.0), (8.4, -4.0)]),
                line(&[(-8.4, 4.0), (-7.0, 4.0)]),
                line(&[(-4.4, 4.0), (-3.0, 4.0)]),
                line(&[(-0.4, 4.0), (1.0, 4.0)]),
                line(&[(3.6, 4.0), (5.0, 4.0)]),
                line(&[(7.6, 4.0), (8.4, 4.0)]),
            ],
        ),
        icon(
            "stroke-inside",
            Design,
            &["inner stroke", "align inside"],
            {
                // The path a thin line, the stroke's band inside it.
                vec![
                    outline(rrect(-9.0, -9.0, 18.0, 18.0, 4.6)),
                    fill(rrect(-6.0, -6.0, 12.0, 12.0, 2.6)),
                    clear(rrect(-2.8, -2.8, 5.6, 5.6, 1.0)),
                ]
            },
        ),
        icon(
            "stroke-center",
            Design,
            &["centre stroke", "align center"],
            {
                // The band astride the path, the path dotted through its middle.
                let mut parts = vec![
                    fill(rrect(-8.8, -8.8, 17.6, 17.6, 4.4)),
                    clear(rrect(-4.4, -4.4, 8.8, 8.8, 1.8)),
                ];
                parts.extend(dotted(&rrect(-6.6, -6.6, 13.2, 13.2, 3.1), 16, 0.8, true));
                parts
            },
        ),
        icon(
            "stroke-outside",
            Design,
            &["outer stroke", "align outside"],
            {
                // The path a thin line, the stroke's band outside it.
                vec![
                    fill(rrect(-9.2, -9.2, 18.4, 18.4, 4.6)),
                    clear(rrect(-6.2, -6.2, 12.4, 12.4, 2.8)),
                    outline(rrect(-3.4, -3.4, 6.8, 6.8, 1.4)),
                ]
            },
        ),
        // ---- caps: a thick bar and the path's end, a thin guide
        icon(
            "cap-butt",
            Design,
            &["butt cap", "flat end", "line cap"],
            vec![
                fill(rrect(-9.0, -3.0, 12.0, 6.0, 0.5)),
                line(&[(3.0, -8.0), (3.0, 8.0)]),
            ],
        ),
        icon(
            "cap-round",
            Design,
            &["round cap", "rounded end", "line cap"],
            vec![
                fill({
                    let mut pts = vec![(-9.0, 3.0), (-9.0, -3.0)];
                    pts.extend(arc(3.0, 0.0, 3.0, 270.0, 450.0));
                    soft(&pts, 0.5, true)
                }),
                line(&[(3.0, -8.0), (3.0, 8.0)]),
            ],
        ),
        icon(
            "cap-square",
            Design,
            &["square cap", "projecting cap", "line cap"],
            vec![
                fill(rrect(-9.0, -3.0, 15.0, 6.0, 0.5)),
                line(&[(3.0, -8.0), (3.0, 8.0)]),
            ],
        ),
        // ---- joins: a thick corner
        icon(
            "join-miter",
            Design,
            &["miter join", "sharp corner", "line join"],
            vec![join_l(&[(-8.4, -8.4)])],
        ),
        icon(
            "join-round",
            Design,
            &["round join", "rounded corner", "line join"],
            vec![join_l(&arc(-3.6, -3.6, 4.8, 180.0, 270.0))],
        ),
        icon(
            "join-bevel",
            Design,
            &["bevel join", "cut corner", "line join"],
            vec![join_l(&[(-8.4, -4.4), (-4.4, -8.4)])],
        ),
        // ---- booleans: two squares overlapping
        icon(
            "boolean-union",
            Design,
            &["union", "unite", "merge shapes", "add"],
            {
                let (e, f) = (A0 + SQ, B0 + SQ);
                vec![body(soft(
                    &[
                        (A0, A0),
                        (e, A0),
                        (e, B0),
                        (f, B0),
                        (f, f),
                        (B0, f),
                        (B0, e),
                        (A0, e),
                    ],
                    2.0,
                    true,
                ))]
            },
        ),
        icon(
            "boolean-subtract",
            Design,
            &["subtract", "minus front", "cut out"],
            {
                let mut parts = vec![fill(l_of_a(0.0))];
                parts.extend(dashed(&square_b(), 8, 0.5));
                parts
            },
        ),
        icon(
            "boolean-intersect",
            Design,
            &["intersect", "overlap", "common area"],
            vec![outline(square_a()), outline(square_b()), fill(overlap(0.0))],
        ),
        icon(
            "boolean-exclude",
            Design,
            &["exclude", "difference", "xor"],
            vec![fill(l_of_a(0.0)), fill(l_of_b(0.0))],
        ),
        icon(
            "boolean-divide",
            Design,
            &["divide", "split shapes", "pieces"],
            vec![
                outline(l_of_a(1.3)),
                outline(overlap(1.3)),
                outline(l_of_b(1.3)),
            ],
        ),
        icon(
            "flatten",
            Design,
            &["flatten", "merge paths", "combine"],
            vec![
                // Two layers above, pressed by an arrow into one flat bar.
                outline(rrect(-7.0, -9.0, 14.0, 4.4, 1.8)),
                outline(rrect(-7.0, -3.8, 14.0, 4.4, 1.8)),
                line(&[(0.0, 1.6), (0.0, 3.4)]),
                head((0.0, 4.0), (0.0, 1.0), 1.8),
                fill(rrect(-8.6, 6.0, 17.2, 3.0, 1.5)),
            ],
        ),
        // ---- align and distribute (objects), turned from align-top and distribute-h
        icon(
            "align-left",
            Design,
            &["align left", "objects", "left edges"],
            all_turned(align_top(), -90.0),
        ),
        icon(
            "align-right",
            Design,
            &["align right", "objects", "right edges"],
            all_turned(align_top(), 90.0),
        ),
        icon(
            "align-center-h",
            Design,
            &["align centre", "horizontal centers", "middle"],
            align_middle(),
        ),
        icon(
            "align-center-v",
            Design,
            &["align middle", "vertical centers"],
            all_turned(align_middle(), 90.0),
        ),
        icon(
            "distribute-v",
            Design,
            &["distribute", "vertical spacing", "space evenly"],
            all_turned(
                vec![
                    line(&[(-8.4, -8.0), (-8.4, 8.0)]),
                    line(&[(8.4, -8.0), (8.4, 8.0)]),
                    body(rrect(-2.7, -6.0, 5.4, 12.0, 2.0)),
                ],
                90.0,
            ),
        ),
        // ---- auto layout
        icon(
            "auto-layout-v",
            Design,
            &["auto layout", "vertical stack", "column"],
            vec![
                layout_frame(),
                body(rrect(-5.6, -5.8, 6.6, 2.6, 1.2)),
                body(rrect(-5.6, -1.3, 6.6, 2.6, 1.2)),
                body(rrect(-5.6, 3.2, 6.6, 2.6, 1.2)),
                line(&[(4.4, -5.0), (4.4, 3.0)]),
                head((4.4, 4.4), (0.0, 1.0), 1.8),
            ],
        ),
        icon(
            "auto-layout-h",
            Design,
            &["auto layout", "horizontal stack", "row"],
            vec![
                layout_frame(),
                body(rrect(-5.8, -5.6, 2.6, 6.6, 1.2)),
                body(rrect(-1.3, -5.6, 2.6, 6.6, 1.2)),
                body(rrect(3.2, -5.6, 2.6, 6.6, 1.2)),
                line(&[(-5.0, 4.4), (3.0, 4.4)]),
                head((4.4, 4.4), (1.0, 0.0), 1.8),
            ],
        ),
        icon(
            "auto-layout-wrap",
            Design,
            &["wrap", "flow", "auto layout wrap"],
            vec![
                layout_frame(),
                body(rrect(-6.0, -6.0, 3.8, 3.8, 1.1)),
                body(rrect(-0.8, -6.0, 3.8, 3.8, 1.1)),
                body(rrect(-6.0, 2.4, 3.8, 3.8, 1.1)),
                bend(
                    &[(4.6, -4.1), (5.8, -4.1), (5.8, 0.4), (0.6, 0.4), (0.6, 2.6)],
                    1.2,
                ),
                head((0.6, 3.8), (0.0, 1.0), 1.6),
            ],
        ),
        icon(
            "auto-layout-grid",
            Design,
            &["grid layout", "auto layout grid", "rows and columns"],
            vec![
                layout_frame(),
                body(rrect(-6.2, -6.2, 3.6, 3.6, 1.0)),
                body(rrect(-1.2, -6.2, 3.6, 3.6, 1.0)),
                body(rrect(-6.2, -1.2, 3.6, 3.6, 1.0)),
                body(rrect(-1.2, -1.2, 3.6, 3.6, 1.0)),
                line(&[(-5.6, 5.6), (1.4, 5.6)]),
                head((2.6, 5.6), (1.0, 0.0), 1.4),
                line(&[(5.6, -5.6), (5.6, 1.4)]),
                head((5.6, 2.6), (0.0, 1.0), 1.4),
            ],
        ),
        // ---- spacing and size
        icon(
            "gap",
            Design,
            &["gap", "spacing", "item spacing"],
            vec![
                body(rrect(-9.0, -8.2, 4.0, 16.4, 1.8)),
                body(rrect(5.0, -8.2, 4.0, 16.4, 1.8)),
                line(&[(-2.6, 0.0), (2.6, 0.0)]),
                head((-3.2, 0.0), (-1.0, 0.0), 1.6),
                head((3.2, 0.0), (1.0, 0.0), 1.6),
            ],
        ),
        icon("padding", Design, &["padding", "inset", "inner spacing"], {
            let mut parts = vec![outline(rrect(-9.0, -9.0, 18.0, 18.0, 3.8))];
            parts.extend(dashed(&rrect(-4.4, -4.4, 8.8, 8.8, 1.6), 8, 0.5));
            parts.extend([
                line(&[(0.0, -7.6), (0.0, -5.8)]),
                line(&[(0.0, 5.8), (0.0, 7.6)]),
                line(&[(-7.6, 0.0), (-5.8, 0.0)]),
                line(&[(5.8, 0.0), (7.6, 0.0)]),
            ]);
            parts
        }),
        icon(
            "size-hug",
            Design,
            &["hug contents", "fit content", "shrink"],
            vec![
                body(rrect(-2.6, -2.6, 5.2, 5.2, 1.4)),
                line(&[(-9.0, 0.0), (-5.6, 0.0)]),
                head((-4.8, 0.0), (1.0, 0.0), 1.7),
                line(&[(5.6, 0.0), (9.0, 0.0)]),
                head((4.8, 0.0), (-1.0, 0.0), 1.7),
            ],
        ),
        icon(
            "size-fill",
            Design,
            &["fill container", "stretch", "full width"],
            vec![
                line(&[(-9.0, -6.4), (-9.0, 6.4)]),
                line(&[(9.0, -6.4), (9.0, 6.4)]),
                outline(rrect(-6.6, -4.4, 13.2, 8.8, 2.0)),
                line(&[(-2.8, 0.0), (2.8, 0.0)]),
                head((-3.6, 0.0), (-1.0, 0.0), 1.5),
                head((3.6, 0.0), (1.0, 0.0), 1.5),
            ],
        ),
        icon(
            "size-fixed",
            Design,
            &["fixed size", "fixed width", "set size"],
            vec![
                outline(rrect(-5.4, -9.0, 10.8, 10.8, 2.4)),
                line(&[(-5.4, 6.4), (5.4, 6.4)]),
                line(&[(-5.4, 4.4), (-5.4, 8.4)]),
                line(&[(5.4, 4.4), (5.4, 8.4)]),
            ],
        ),
        // ---- frames and components
        icon(
            "frame",
            Design,
            &["frame", "artboard", "board"],
            vec![
                line(&[(-4.6, -9.0), (-4.6, 9.0)]),
                line(&[(4.6, -9.0), (4.6, 9.0)]),
                line(&[(-9.0, -4.6), (9.0, -4.6)]),
                line(&[(-9.0, 4.6), (9.0, 4.6)]),
            ],
        ),
        icon("slice", Design, &["slice", "export area", "knife"], {
            let mut parts = dashed(&rrect(-9.0, -1.8, 10.8, 10.8, 1.8), 8, 0.5);
            let knife = vec![
                body(soft(&[(-8.8, 1.2), (0.8, -2.0), (0.8, 1.4)], 1.2, true)),
                body(rrect(2.4, -1.8, 6.6, 3.6, 1.5)),
            ];
            parts.extend(placed(all_turned(knife, -42.0), 1.0, 1.6, -1.6));
            parts
        }),
        icon(
            "component",
            Design,
            &["component", "main component", "symbol"],
            vec![
                body(diamond(0.0, -5.4, 3.3, 0.8)),
                body(diamond(5.4, 0.0, 3.3, 0.8)),
                body(diamond(0.0, 5.4, 3.3, 0.8)),
                body(diamond(-5.4, 0.0, 3.3, 0.8)),
            ],
        ),
        icon(
            "instance",
            Design,
            &["instance", "copy of component"],
            vec![outline(diamond(0.0, 0.0, 8.6, 1.8))],
        ),
        icon("component-set", Design, &["variants", "component set"], {
            let mut parts = dashed(&rrect(-9.2, -9.2, 18.4, 18.4, 4.0), 10, 0.5);
            parts.push(body(diamond(0.0, 0.0, 5.0, 1.2)));
            parts
        }),
        icon("group", Design, &["group", "combine", "bundle"], {
            let mut parts = dashed(&rrect(-9.2, -9.2, 18.4, 18.4, 3.8), 10, 0.5);
            parts.push(body(ring(-2.4, -2.4, 3.0)));
            parts.push(body(rrect(0.2, 0.2, 5.2, 5.2, 1.3)));
            parts
        }),
        icon(
            "ungroup",
            Design,
            &["ungroup", "separate", "release"],
            vec![
                bend(&[(-9.0, -3.4), (-9.0, -9.0), (-3.4, -9.0)], 2.4),
                bend(&[(9.0, 3.4), (9.0, 9.0), (3.4, 9.0)], 2.4),
                body(ring(-4.4, -4.4, 2.8)),
                body(rrect(1.8, 1.8, 5.0, 5.0, 1.3)),
            ],
        ),
        // ---- masks, constraints, corners
        icon("mask", Design, &["mask", "clip", "clipping mask"], {
            // A square, a circle on its corner: the overlap filled, the rest of the circle dashed.
            let (c, r) = (2.6, 6.2);
            let mut quarter = vec![(c, c)];
            quarter.extend(arc(c, c, r, 180.0, 270.0));
            let mut parts = vec![
                outline(rrect(-8.6, -8.6, 11.2, 11.2, 2.2)),
                fill(soft(&quarter, 0.8, true)),
            ];
            let rest = arc(c, c, r, 270.0, 540.0);
            for k in 0..6 {
                let from = k * rest.len() / 6;
                let to = (from + rest.len() / 12).min(rest.len() - 1);
                parts.push(line(&rest[from..=to]));
            }
            parts
        }),
        icon(
            "constraints",
            Design,
            &["constraints", "pin", "responsive", "anchor"],
            vec![
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 3.6)),
                body(rrect(-2.8, -2.8, 5.6, 5.6, 1.2)),
                line(&[(0.0, -7.8), (0.0, -4.4)]),
                line(&[(0.0, 4.4), (0.0, 7.8)]),
                line(&[(-7.8, 0.0), (-4.4, 0.0)]),
                line(&[(4.4, 0.0), (7.8, 0.0)]),
            ],
        ),
        icon(
            "corner-radius",
            Design,
            &["radius", "round corners", "rounding"],
            vec![
                bend(&[(-8.0, 9.0), (-8.0, -8.0), (9.0, -8.0)], 8.0),
                line(&[(0.6, 0.6), (-4.6, -4.6)]),
                dot(0.6, 0.6, 1.3),
            ],
        ),
        icon(
            "corners-independent",
            Design,
            &["individual corners", "per-corner radius"],
            vec![
                Part {
                    points: arc(-4.6, -4.6, 4.4, 180.0, 270.0),
                    closed: false,
                    kind: Kind::Line,
                },
                Part {
                    points: arc(4.6, -4.6, 4.4, 270.0, 360.0),
                    closed: false,
                    kind: Kind::Line,
                },
                Part {
                    points: arc(4.6, 4.6, 4.4, 0.0, 90.0),
                    closed: false,
                    kind: Kind::Line,
                },
                Part {
                    points: arc(-4.6, 4.6, 4.4, 90.0, 180.0),
                    closed: false,
                    kind: Kind::Line,
                },
                dot(-4.6, -4.6, 1.1),
                dot(4.6, -4.6, 1.1),
                dot(4.6, 4.6, 1.1),
                dot(-4.6, 4.6, 1.1),
            ],
        ),
        // ---- shape tools
        icon(
            "shape-rectangle",
            Design,
            &["rectangle", "box", "shape"],
            vec![
                outline(rrect(-8.6, -6.0, 17.2, 12.0, 1.8)),
                node(-8.6, -6.0),
                node(8.6, 6.0),
            ],
        ),
        icon(
            "shape-ellipse",
            Design,
            &["ellipse", "oval", "circle tool"],
            {
                let pts: Vec<(f32, f32)> = (0..48)
                    .map(|i| {
                        let a = i as f32 / 48.0 * std::f32::consts::TAU;
                        (8.2 * a.cos(), 5.6 * a.sin())
                    })
                    .collect();
                vec![outline(pts), node(-8.4, -6.6), node(8.4, 6.6)]
            },
        ),
        icon(
            "shape-triangle",
            Design,
            &["triangle", "polygon"],
            vec![outline(soft(
                &[(0.0, -8.6), (9.2, 7.4), (-9.2, 7.4)],
                1.8,
                true,
            ))],
        ),
        icon("shape-polygon", Design, &["polygon", "hexagon", "sides"], {
            let pts: Vec<(f32, f32)> = (0..6)
                .map(|i| {
                    let a = (-90.0 + 60.0 * i as f32).to_radians();
                    (8.8 * a.cos(), 8.8 * a.sin())
                })
                .collect();
            vec![outline(soft(&pts, 1.6, true)), node(0.0, -8.6)]
        }),
        icon(
            "shape-star",
            Design,
            &["star tool", "star shape", "points"],
            {
                let pts: Vec<(f32, f32)> = (0..10)
                    .map(|i| {
                        let a = (-90.0 + 36.0 * i as f32).to_radians();
                        let r = if i % 2 == 0 { 9.4 } else { 4.2 };
                        (r * a.cos(), r * a.sin() + 0.6)
                    })
                    .collect();
                let inner = pts[1];
                vec![
                    outline(soft(&pts, 0.9, true)),
                    node(0.0, -8.6),
                    node(inner.0, inner.1),
                ]
            },
        ),
        icon(
            "shape-arrow",
            Design,
            &["arrow tool", "connector", "line arrow"],
            vec![
                line(&[(-7.6, 7.6), (3.6, -3.6)]),
                fill(soft(&[(8.8, -8.8), (6.6, 0.4), (-0.4, -6.6)], 1.0, true)),
                node(-7.6, 7.6),
            ],
        ),
        icon(
            "shape-line",
            Design,
            &["line", "segment", "straight line"],
            vec![
                line(&[(-6.6, 6.6), (6.6, -6.6)]),
                hollow(-7.6, 7.6),
                hollow(7.6, -7.6),
            ],
        ),
        icon(
            "shape-builder",
            Design,
            &["shape builder", "merge shapes", "combine"],
            vec![
                outline(ring(-3.4, -2.2, 5.4)),
                outline(ring(2.4, -2.2, 5.4)),
                line(&[(-2.4, -2.2), (1.4, -2.2)]),
                line(&[(-0.5, -4.1), (-0.5, -0.3)]),
                body(cursor_shape(0.52, 5.6, 5.4)),
            ],
        ),
        icon(
            "direct-select",
            Design,
            &["direct select", "node select", "white arrow"],
            vec![outline(cursor_shape(0.95, 0.6, 0.6)), node(-5.6, -7.4)],
        ),
        icon("hand", Design, &["hand", "pan", "grab", "scroll canvas"], {
            let pts = [
                (-3.8, 9.0),
                (-5.0, 6.0),
                (-6.6, 3.6),
                (-9.0, 0.2),
                (-8.6, -1.0),
                (-7.4, -0.8),
                (-5.6, 1.0),
                (-5.6, -6.8),
                (-4.5, -8.0),
                (-3.4, -6.8),
                (-3.4, -2.6),
                (-2.4, -2.6),
                (-2.4, -8.0),
                (-1.3, -9.2),
                (-0.2, -8.0),
                (-0.2, -2.6),
                (0.8, -2.6),
                (0.8, -7.2),
                (1.9, -8.4),
                (3.0, -7.2),
                (3.0, -2.6),
                (4.0, -2.6),
                (4.0, -5.0),
                (5.1, -6.2),
                (6.2, -5.0),
                (6.2, 3.0),
                (5.0, 6.4),
                (4.4, 9.0),
            ];
            vec![body(soft(&pts, 0.8, true))]
        }),
        // ---- transform
        icon(
            "skew",
            Design,
            &["skew", "shear", "slant"],
            vec![
                outline(soft(
                    &[(-4.6, -3.6), (9.0, -3.6), (4.6, 7.4), (-9.0, 7.4)],
                    1.6,
                    true,
                )),
                line(&[(-3.0, -8.2), (4.6, -8.2)]),
                head((6.0, -8.2), (1.0, 0.0), 1.7),
            ],
        ),
        icon(
            "perspective",
            Design,
            &["perspective", "distort", "trapezoid"],
            vec![
                outline(soft(
                    &[(-4.8, -6.6), (4.8, -6.6), (8.6, 6.6), (-8.6, 6.6)],
                    1.2,
                    true,
                )),
                node(-4.8, -6.6),
                node(4.8, -6.6),
                node(8.6, 6.6),
                node(-8.6, 6.6),
            ],
        ),
        icon("warp", Design, &["warp", "distort", "envelope", "mesh"], {
            let mut pts = wave(-8.6, 8.6, -6.4, 1.6, 20);
            pts.extend(wave(8.6, -8.6, 6.4, -1.6, 20));
            vec![
                outline(soft(&pts, 1.2, true)),
                Part {
                    points: wave(-8.6, 8.6, 0.0, 1.6, 20),
                    closed: false,
                    kind: Kind::Line,
                },
            ]
        }),
        icon(
            "reference-point",
            Design,
            &["origin", "anchor", "transform origin"],
            {
                let mut parts = Vec::new();
                for y in [-6.6, 0.0, 6.6] {
                    for x in [-6.6, 0.0, 6.6] {
                        if x == 0.0 && y == 0.0 {
                            parts.push(dot(0.0, 0.0, 2.3));
                        } else {
                            parts.push(dot(x, y, 1.2));
                        }
                    }
                }
                parts
            },
        ),
        // ---- guides and grids
        icon(
            "guides",
            Design,
            &["guides", "guidelines", "ruler guides"],
            {
                let mut parts = vec![
                    outline(soft(
                        &[
                            (-9.0, -9.0),
                            (9.0, -9.0),
                            (9.0, -5.6),
                            (-5.6, -5.6),
                            (-5.6, 9.0),
                            (-9.0, 9.0),
                        ],
                        1.2,
                        true,
                    )),
                    line(&[(-1.6, -9.0), (-1.6, -7.6)]),
                    line(&[(2.6, -9.0), (2.6, -7.6)]),
                    line(&[(-9.0, -1.6), (-7.6, -1.6)]),
                    line(&[(-9.0, 2.6), (-7.6, 2.6)]),
                ];
                for y in [-3.6, 0.4, 4.4] {
                    parts.push(line(&[(4.6, y), (4.6, y + 2.0)]));
                }
                for x in [-3.6, 0.4, 4.4] {
                    parts.push(line(&[(x, 4.6), (x + 2.0, 4.6)]));
                }
                parts.push(line(&[(4.6, 8.0), (4.6, 9.0)]));
                parts.push(line(&[(8.0, 4.6), (9.0, 4.6)]));
                parts
            },
        ),
        icon(
            "pixel-grid",
            Design,
            &["pixel grid", "pixel preview", "snap pixel"],
            vec![
                fill(rrect(-9.0, -9.0, 6.0, 6.0, 1.6)),
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 2.4)),
                line(&[(-3.0, -9.0), (-3.0, 9.0)]),
                line(&[(3.0, -9.0), (3.0, 9.0)]),
                line(&[(-9.0, -3.0), (9.0, -3.0)]),
                line(&[(-9.0, 3.0), (9.0, 3.0)]),
            ],
        ),
        icon(
            "column-grid",
            Design,
            &["layout grid", "columns", "gutters"],
            vec![
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 3.4)),
                fill(rrect(-6.0, -6.0, 2.0, 12.0, 0.9)),
                fill(rrect(-1.0, -6.0, 2.0, 12.0, 0.9)),
                fill(rrect(4.0, -6.0, 2.0, 12.0, 0.9)),
            ],
        ),
        icon(
            "row-grid",
            Design,
            &["layout grid", "rows", "baseline grid"],
            vec![
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 3.4)),
                fill(rrect(-6.0, -6.0, 12.0, 2.0, 0.9)),
                fill(rrect(-6.0, -1.0, 12.0, 2.0, 0.9)),
                fill(rrect(-6.0, 4.0, 12.0, 2.0, 0.9)),
            ],
        ),
        icon(
            "dimension",
            Design,
            &["measure", "distance", "dimension", "spacing"],
            vec![
                line(&[(-9.0, -4.4), (-9.0, 4.4)]),
                line(&[(9.0, -4.4), (9.0, 4.4)]),
                line(&[(-6.0, 0.0), (6.0, 0.0)]),
                head((-6.8, 0.0), (-1.0, 0.0), 1.8),
                head((6.8, 0.0), (1.0, 0.0), 1.8),
            ],
        ),
        icon(
            "angle",
            Design,
            &["rotation", "angle", "degrees"],
            vec![
                line(&[(-8.4, 6.4), (9.0, 6.4)]),
                line(&[(-8.4, 6.4), (4.6, -6.6)]),
                Part {
                    points: arc(-8.4, 6.4, 8.4, 315.0, 360.0),
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon(
            "crosshair",
            Design,
            &["crosshair", "precise", "aim", "centre"],
            vec![
                outline(ring(0.0, 0.0, 6.4)),
                line(&[(0.0, -9.2), (0.0, -4.0)]),
                line(&[(0.0, 4.0), (0.0, 9.2)]),
                line(&[(-9.2, 0.0), (-4.0, 0.0)]),
                line(&[(4.0, 0.0), (9.2, 0.0)]),
                dot(0.0, 0.0, 1.2),
            ],
        ),
        // ---- arrange: squares from back (top left) to front (bottom right)
        icon(
            "arrange-front",
            Design,
            &["bring to front", "arrange", "order", "top"],
            stack(&[(-9.0, -9.0), (-5.0, -5.0), (-1.0, -1.0)], 10.0, 2),
        ),
        icon(
            "arrange-forward",
            Design,
            &["bring forward", "raise", "order"],
            {
                let mut parts = stack(&[(-9.0, -5.6), (-4.0, -0.6)], 9.6, 1);
                parts.push(line(&[(6.8, -2.0), (6.8, -7.4)]));
                parts.push(head((6.8, -8.6), (0.0, -1.0), 1.7));
                parts
            },
        ),
        icon(
            "arrange-backward",
            Design,
            &["send backward", "lower", "order"],
            {
                let mut parts = stack(&[(-9.0, -5.6), (-4.0, -0.6)], 9.6, 0);
                parts.push(line(&[(6.8, -8.6), (6.8, -3.2)]));
                parts.push(head((6.8, -2.0), (0.0, 1.0), 1.7));
                parts
            },
        ),
        icon(
            "arrange-back",
            Design,
            &["send to back", "bottom", "order"],
            stack(&[(-9.0, -9.0), (-5.0, -5.0), (-1.0, -1.0)], 10.0, 0),
        ),
        // ---- effects
        icon(
            "shadow-drop",
            Design,
            &["drop shadow", "shadow", "effect", "elevation"],
            vec![
                fill(rrect(-5.0, -5.0, 14.0, 14.0, 3.0)),
                clear(rrect(-9.0, -9.0, 14.0, 14.0, 3.0)),
                outline(rrect(-9.0, -9.0, 14.0, 14.0, 3.0)),
            ],
        ),
        icon(
            "shadow-inner",
            Design,
            &["inner shadow", "inset shadow", "effect"],
            vec![
                fill(rrect(-9.0, -9.0, 18.0, 18.0, 3.6)),
                clear(rrect(-4.4, -4.4, 14.4, 14.4, 3.6)),
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 3.6)),
            ],
        ),
        icon(
            "blur-background",
            Design,
            &["background blur", "frosted", "glass", "backdrop"],
            {
                // A circle behind a pane of glass: what the pane covers is blurred to dots.
                let (cx, cy, r) = (-3.2, 0.0, 6.0);
                let (px, py, pw, ph) = (-0.4, -8.8, 9.6, 17.6);
                let inside = |x: f32, y: f32| {
                    x > px + 0.9 && y > py + 0.9 && x < px + pw - 0.9 && y < py + ph - 0.9
                };
                let mut parts = vec![outline(ring(cx, cy, r))];
                parts.push(clear(rrect(px, py, pw, ph, 2.6)));
                parts.push(outline(rrect(px, py, pw, ph, 2.6)));
                for i in 0..24 {
                    let a = (i as f32 / 24.0) * std::f32::consts::TAU;
                    let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
                    if inside(x, y) {
                        parts.push(dot(x, y, 0.8));
                    }
                }
                parts
            },
        ),
        // ---- prototyping
        icon(
            "prototype",
            Design,
            &[
                "prototype",
                "connection",
                "noodle",
                "link frames",
                "interaction",
            ],
            {
                let end = 332.0_f32.to_radians();
                let tip = (5.6 * end.cos(), -1.6 + 5.6 * end.sin());
                vec![
                    outline(rrect(-9.2, 1.2, 7.0, 7.6, 1.8)),
                    outline(rrect(2.2, 1.2, 7.0, 7.6, 1.8)),
                    Part {
                        points: arc(0.0, -1.6, 5.6, 208.0, 332.0),
                        closed: false,
                        kind: Kind::Line,
                    },
                    head(tip, (-end.sin(), end.cos()), 1.8),
                ]
            },
        ),
        icon(
            "flow-start",
            Design,
            &["flow", "starting point", "start", "entry"],
            vec![
                outline(ring(-5.0, 0.0, 4.2)),
                fill(soft(&[(-6.4, -2.2), (-6.4, 2.2), (-3.0, 0.0)], 0.6, true)),
                line(&[(-0.8, 0.0), (2.6, 0.0)]),
                outline(rrect(2.8, -4.0, 6.4, 8.0, 1.8)),
            ],
        ),
        icon(
            "smart-animate",
            Design,
            &["smart animate", "magic move", "morph", "tween"],
            {
                let mut parts = dashed(&rrect(-9.0, 2.4, 6.6, 6.6, 1.6), 6, 0.5);
                parts.push(body(rrect(0.6, -9.0, 8.4, 8.4, 2.0)));
                parts.push(quad((-5.6, 0.8), (-5.2, -4.6), (-1.6, -4.8), 0.0, 1.0));
                parts.push(head((-0.8, -4.8), (1.0, 0.0), 1.6));
                parts
            },
        ),
        icon(
            "overlay-open",
            Design,
            &["overlay", "modal", "popup", "open overlay"],
            {
                let mut parts = hatch(-7.4, 7.4, 2.8);
                parts.push(outline(rrect(-9.0, -9.0, 18.0, 18.0, 3.6)));
                parts.push(clear(rrect(-5.2, -4.2, 10.4, 8.4, 2.0)));
                parts.push(outline(rrect(-4.4, -3.4, 8.8, 6.8, 1.6)));
                parts
            },
        ),
        icon(
            "scroll-overflow",
            Design,
            &["scroll", "overflow", "scrolling content"],
            vec![
                // A frame with its scrollbar, the content carrying on below it in dashes.
                outline(rrect(-7.0, -9.0, 14.0, 12.4, 2.2)),
                fill(rrect(2.8, -6.6, 2.0, 4.4, 1.0)),
                line(&[(-4.2, -5.6), (0.2, -5.6)]),
                line(&[(-4.2, -2.2), (0.2, -2.2)]),
                line(&[(-7.0, 5.4), (-7.0, 6.6)]),
                line(&[(7.0, 5.4), (7.0, 6.6)]),
                line(&[(-7.0, 8.4), (-5.8, 9.0)]),
                line(&[(7.0, 8.4), (5.8, 9.0)]),
                line(&[(-3.0, 9.0), (-1.0, 9.0)]),
                line(&[(1.0, 9.0), (3.0, 9.0)]),
            ],
        ),
        // ---- tokens and styles
        icon(
            "token",
            Design,
            &["variable", "token", "design token", "bind"],
            vec![
                bend(
                    &[
                        (-3.8, -8.6),
                        (-5.8, -8.6),
                        (-5.8, -2.0),
                        (-7.8, 0.0),
                        (-5.8, 2.0),
                        (-5.8, 8.6),
                        (-3.8, 8.6),
                    ],
                    1.6,
                ),
                bend(
                    &[
                        (3.8, -8.6),
                        (5.8, -8.6),
                        (5.8, -2.0),
                        (7.8, 0.0),
                        (5.8, 2.0),
                        (5.8, 8.6),
                        (3.8, 8.6),
                    ],
                    1.6,
                ),
                fill(ring(0.0, 0.0, 2.3)),
            ],
        ),
        icon(
            "style",
            Design,
            &["style", "shared style", "text style", "colour style"],
            vec![
                fill(ring(-4.6, -4.6, 3.3)),
                outline(ring(4.6, -4.6, 3.3)),
                outline(ring(-4.6, 4.6, 3.3)),
                outline(ring(4.6, 4.6, 3.3)),
            ],
        ),
        // ---- instances
        icon(
            "instance-detach",
            Design,
            &["detach", "unlink", "break instance"],
            vec![
                outline(soft(&[(-1.4, -8.0), (-1.4, 8.0), (-9.4, 0.0)], 1.4, true)),
                outline(soft(&[(1.4, -8.0), (9.4, 0.0), (1.4, 8.0)], 1.4, true)),
            ],
        ),
        icon(
            "instance-swap",
            Design,
            &["swap", "replace component", "instance swap"],
            {
                let r = 8.0;
                let tip = |deg: f32| {
                    let a = deg.to_radians();
                    ((r * a.cos(), r * a.sin()), (-a.sin(), a.cos()))
                };
                let (t1, d1) = tip(318.0);
                let (t2, d2) = tip(138.0);
                vec![
                    outline(diamond(0.0, 0.0, 4.4, 1.0)),
                    Part {
                        points: arc(0.0, 0.0, r, 222.0, 318.0),
                        closed: false,
                        kind: Kind::Line,
                    },
                    head(t1, d1, 1.7),
                    Part {
                        points: arc(0.0, 0.0, r, 42.0, 138.0),
                        closed: false,
                        kind: Kind::Line,
                    },
                    head(t2, d2, 1.7),
                ]
            },
        ),
        // ---- layout extras
        icon(
            "absolute-position",
            Design,
            &["absolute", "ignore layout", "float", "position"],
            vec![
                outline(rrect(-9.0, -6.0, 15.0, 15.0, 3.0)),
                body(rrect(-6.4, -2.2, 6.0, 2.6, 1.2)),
                body(rrect(-6.4, 2.8, 6.0, 2.6, 1.2)),
                clear(rrect(1.6, -9.8, 8.2, 8.2, 2.2)),
                fill(rrect(2.4, -9.0, 6.6, 6.6, 1.6)),
            ],
        ),
        icon(
            "tidy-up",
            Design,
            &["tidy up", "arrange grid", "clean up spacing"],
            {
                let tilted: Vec<(f32, f32)> = rrect(-2.4, -2.4, 4.8, 4.8, 1.2)
                    .into_iter()
                    .map(|(x, y)| {
                        let (sn, cs) = 20.0_f32.to_radians().sin_cos();
                        (x * cs - y * sn + 6.4, x * sn + y * cs - 6.0)
                    })
                    .collect();
                vec![
                    body(rrect(-8.4, -8.4, 4.8, 4.8, 1.2)),
                    body(rrect(-8.4, 1.6, 4.8, 4.8, 1.2)),
                    body(rrect(1.6, 1.6, 4.8, 4.8, 1.2)),
                    body(tilted),
                    line(&[(2.6, -6.0), (-1.0, -6.0)]),
                    head((-2.0, -6.0), (-1.0, 0.0), 1.5),
                ]
            },
        ),
        icon(
            "isolate",
            Design,
            &["isolate", "isolation mode", "focus", "local view"],
            {
                let mut parts = dashed(&ring(0.0, 0.0, 5.8), 8, 0.5);
                parts.extend([
                    fill(rrect(-2.0, -2.0, 4.0, 4.0, 1.0)),
                    outline(ring(-7.8, -7.8, 1.4)),
                    outline(rrect(6.2, -9.2, 2.8, 2.8, 0.8)),
                    outline(soft(&[(7.6, 6.0), (9.2, 9.0), (6.0, 9.0)], 0.6, true)),
                ]);
                parts
            },
        ),
        icon("section", Design, &["section", "area", "group frames"], {
            let mut parts = dashed(&rrect(-9.0, -5.4, 18.0, 14.4, 3.0), 10, 0.5);
            parts.push(line(&[(-9.0, -8.6), (-3.6, -8.6)]));
            parts.push(outline(rrect(-4.0, -1.8, 8.0, 7.0, 1.6)));
            parts
        }),
        icon(
            "select-same",
            Design,
            &["select same", "select matching", "similar"],
            {
                let brackets = |cx: f32, cy: f32| -> Vec<Part> {
                    let h = 4.0;
                    let l = 1.6;
                    vec![
                        bend(
                            &[(cx - h, cy - h + l), (cx - h, cy - h), (cx - h + l, cy - h)],
                            0.5,
                        ),
                        bend(
                            &[(cx + h - l, cy - h), (cx + h, cy - h), (cx + h, cy - h + l)],
                            0.5,
                        ),
                        bend(
                            &[(cx + h, cy + h - l), (cx + h, cy + h), (cx + h - l, cy + h)],
                            0.5,
                        ),
                        bend(
                            &[(cx - h + l, cy + h), (cx - h, cy + h), (cx - h, cy + h - l)],
                            0.5,
                        ),
                    ]
                };
                let mut parts = vec![
                    outline(ring(-4.8, -4.8, 2.2)),
                    outline(ring(4.8, 4.8, 2.2)),
                    outline(rrect(2.6, -7.0, 4.4, 4.4, 1.0)),
                ];
                parts.extend(brackets(-4.8, -4.8));
                parts.extend(brackets(4.8, 4.8));
                parts
            },
        ),
        icon(
            "blend-steps",
            Design,
            &["blend", "steps", "interpolate shapes"],
            vec![
                fill(ring(-7.0, 7.0, 2.2)),
                outline(rrect(-4.0, 0.8, 3.2, 3.2, 1.3)),
                outline(rrect(0.8, -4.0, 3.2, 3.2, 0.8)),
                fill(rrect(5.0, -9.2, 4.4, 4.4, 0.6)),
            ],
        ),
        icon(
            "rasterize",
            Design,
            &["rasterize", "flatten to pixels", "bitmap"],
            vec![
                quad((-8.0, -3.6), (0.0, -11.6), (8.0, -3.6), 0.0, 1.0),
                node(-8.0, -3.6),
                node(8.0, -3.6),
                line(&[(0.0, -2.6), (0.0, 0.4)]),
                head((0.0, 1.4), (0.0, 1.0), 1.5),
                bend(
                    &[
                        (-8.4, 8.8),
                        (-8.4, 6.6),
                        (-5.0, 6.6),
                        (-5.0, 4.4),
                        (5.0, 4.4),
                        (5.0, 6.6),
                        (8.4, 6.6),
                        (8.4, 8.8),
                    ],
                    0.4,
                ),
            ],
        ),
        icon(
            "image-trace",
            Design,
            &["trace", "vectorize", "auto trace"],
            vec![
                outline(rrect(-9.2, -8.2, 18.4, 16.4, 2.8)),
                dot(4.4, -3.6, 1.7),
                quad((-6.4, 4.6), (-1.2, -9.0), (4.0, 4.6), 0.0, 1.0),
                node(-6.4, 4.6),
                node(4.0, 4.6),
            ],
        ),
    ]
}
