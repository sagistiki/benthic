//! Data and charts (world 12), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Charts stand on the same L-shaped axis; table edits are a strip of three cells with
//! a small mark beside it, like the kit's `table`.

use super::text::glyph;
use super::{arrow_head, arrow_to, clear, dotted, icon, quad};
use crate::icon::Group::Data;
use crate::icon::geometry::{arc, bend, body, cut, dot, fill, line, outline, ring, rrect, soft};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

fn axis() -> Part {
    bend(&[(-8.6, -8.6), (-8.6, 8.6), (8.6, 8.6)], 1.4)
}

/// A strip of three cells, across (`row`) or down.
fn cells(x: f32, y: f32, row: bool) -> Vec<Part> {
    let (w, h) = if row { (17.2, 5.6) } else { (5.6, 17.2) };
    let mut parts = vec![outline(rrect(x, y, w, h, 1.6))];
    for i in 1..3 {
        if row {
            let cx = x + w * i as f32 / 3.0;
            parts.push(line(&[(cx, y), (cx, y + h)]));
        } else {
            let cy = y + h * i as f32 / 3.0;
            parts.push(line(&[(x, cy), (x + w, cy)]));
        }
    }
    parts
}

fn plus(cx: f32, cy: f32) -> Vec<Part> {
    vec![
        line(&[(cx - 2.2, cy), (cx + 2.2, cy)]),
        line(&[(cx, cy - 2.2), (cx, cy + 2.2)]),
    ]
}

fn cross(cx: f32, cy: f32) -> Vec<Part> {
    vec![
        line(&[(cx - 1.8, cy - 1.8), (cx + 1.8, cy + 1.8)]),
        line(&[(cx - 1.8, cy + 1.8), (cx + 1.8, cy - 1.8)]),
    ]
}

/// A ring piece between two angles, for a donut chart.
fn sector(r0: f32, r1: f32, from: f32, to: f32) -> Vec<Pt> {
    let mut pts = arc(0.0, 0.0, r1, from, to);
    pts.extend(arc(0.0, 0.0, r0, to, from));
    soft(&pts, 0.5, true)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- charts
        icon("chart-line", Data, &["line chart", "series"], {
            let pts = [(-5.6, 4.4), (-1.6, -1.6), (2.4, 1.6), (7.4, -6.0)];
            let mut parts = vec![axis(), of_kind(pts.to_vec(), false, Kind::Line)];
            for &(x, y) in &pts[1..3] {
                parts.push(clear(ring(x, y, 2.2)));
                parts.push(dot(x, y, 1.5));
            }
            parts
        }),
        icon("chart-area", Data, &["area chart", "filled"], {
            let mut pts: Vec<Pt> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    let x = -6.0 + 13.6 * t;
                    (x, -0.6 - 3.6 * (t * std::f32::consts::PI * 1.4).sin())
                })
                .collect();
            pts.push((7.6, 6.4));
            pts.push((-6.0, 6.4));
            vec![axis(), fill(soft(&pts, 0.8, true))]
        }),
        icon(
            "chart-bar-h",
            Data,
            &["bar chart", "horizontal", "ranking"],
            vec![
                line(&[(-8.6, -9.0), (-8.6, 9.0)]),
                body(rrect(-6.0, -7.4, 12.6, 3.8, 1.4)),
                body(rrect(-6.0, -1.9, 7.8, 3.8, 1.4)),
                body(rrect(-6.0, 3.6, 15.0, 3.8, 1.4)),
            ],
        ),
        icon(
            "chart-stacked",
            Data,
            &["stacked", "column", "composition"],
            vec![
                body(rrect(-8.6, -2.6, 4.6, 11.2, 1.4)),
                cut(line(&[(-8.6, 3.0), (-4.0, 3.0)])),
                body(rrect(-2.3, -8.6, 4.6, 17.2, 1.4)),
                cut(line(&[(-2.3, -0.4), (2.3, -0.4)])),
                body(rrect(4.0, -5.0, 4.6, 13.6, 1.4)),
                cut(line(&[(4.0, 2.4), (8.6, 2.4)])),
            ],
        ),
        icon(
            "chart-scatter",
            Data,
            &["scatter", "xy", "correlation"],
            vec![
                axis(),
                dot(-4.4, 3.6, 1.5),
                dot(-1.6, -0.4, 1.5),
                dot(1.6, 2.4, 1.5),
                dot(3.4, -4.4, 1.5),
                dot(6.6, -1.6, 1.5),
            ],
        ),
        icon(
            "chart-donut",
            Data,
            &["donut", "ring", "share"],
            vec![
                body(sector(4.4, 8.6, -86.0, 50.0)),
                body(sector(4.4, 8.6, 58.0, 170.0)),
                body(sector(4.4, 8.6, 178.0, 266.0)),
            ],
        ),
        icon(
            "chart-candlestick",
            Data,
            &["candlestick", "ohlc", "stock"],
            vec![
                line(&[(-6.0, -6.4), (-6.0, 7.6)]),
                body(rrect(-8.0, -3.0, 4.0, 7.0, 1.0)),
                line(&[(0.0, -9.0), (0.0, 3.6)]),
                body(rrect(-2.0, -6.4, 4.0, 7.0, 1.0)),
                line(&[(6.0, -4.4), (6.0, 8.6)]),
                body(rrect(4.0, -1.4, 4.0, 7.6, 1.0)),
            ],
        ),
        icon(
            "chart-waterfall",
            Data,
            &["waterfall", "bridge", "running total"],
            vec![
                body(rrect(-9.0, 1.4, 3.8, 7.2, 1.2)),
                body(rrect(-4.4, -3.4, 3.8, 5.6, 1.2)),
                body(rrect(0.2, -8.6, 3.8, 6.0, 1.2)),
                body(rrect(4.8, -8.6, 3.8, 11.0, 1.2)),
            ],
        ),
        icon("chart-radar", Data, &["radar", "spider", "polar"], {
            let web = |r: &[f32]| -> Vec<Pt> {
                (0..5)
                    .map(|i| {
                        let (s, c) = (i as f32 * 72.0 - 90.0).to_radians().sin_cos();
                        (r[i] * c, 0.6 + r[i] * s)
                    })
                    .collect()
            };
            vec![
                outline(soft(&web(&[8.8; 5]), 1.0, true)),
                fill(soft(&web(&[6.4, 3.2, 5.4, 2.6, 4.4]), 0.8, true)),
            ]
        }),
        icon(
            "chart-funnel",
            Data,
            &["funnel", "conversion", "stages"],
            vec![
                body(rrect(-9.0, -8.2, 18.0, 4.4, 1.6)),
                body(rrect(-6.0, -2.2, 12.0, 4.4, 1.6)),
                body(rrect(-3.0, 3.8, 6.0, 4.4, 1.6)),
            ],
        ),
        icon(
            "chart-combo",
            Data,
            &["combo", "combination", "dual axis"],
            {
                let mut parts = vec![
                    body(rrect(-8.6, 0.6, 4.4, 8.0, 1.4)),
                    body(rrect(-2.2, -2.6, 4.4, 11.2, 1.4)),
                    body(rrect(4.2, -0.4, 4.4, 9.0, 1.4)),
                ];
                parts.extend(dotted(
                    &[(-8.6, -3.4), (0.0, -6.8), (8.6, -4.6)],
                    6,
                    0.8,
                    false,
                ));
                parts
            },
        ),
        icon("chart-heatmap", Data, &["heatmap", "matrix", "density"], {
            let mut parts = Vec::new();
            let shade = [[2, 1, 0], [1, 2, 1], [0, 1, 2]];
            for (j, y) in [-8.6, -2.4, 3.8].into_iter().enumerate() {
                for (i, x) in [-8.6, -2.4, 3.8].into_iter().enumerate() {
                    let r = rrect(x, y, 4.8, 4.8, 1.2);
                    match shade[j][i] {
                        2 => parts.push(fill(r)),
                        1 => {
                            parts.push(outline(r));
                            parts.push(line(&[(x + 1.0, y + 3.8), (x + 3.8, y + 1.0)]));
                        }
                        _ => parts.push(outline(r)),
                    }
                }
            }
            parts
        }),
        icon(
            "chart-treemap",
            Data,
            &["treemap", "hierarchy", "share"],
            vec![
                body(rrect(-9.0, -8.0, 18.0, 16.0, 2.4)),
                cut(line(&[(-0.6, -8.0), (-0.6, 8.0)])),
                cut(line(&[(-0.6, -1.0), (9.0, -1.0)])),
                cut(line(&[(4.6, -1.0), (4.6, 8.0)])),
                cut(line(&[(4.6, 3.6), (9.0, 3.6)])),
            ],
        ),
        icon("gauge", Data, &["gauge", "kpi", "meter", "dial"], {
            let mut parts = vec![of_kind(arc(0.0, 3.4, 8.6, 180.0, 360.0), false, Kind::Line)];
            for deg in [210.0_f32, 240.0, 270.0, 300.0, 330.0] {
                let (s, c) = deg.to_radians().sin_cos();
                parts.push(line(&[(5.6 * c, 3.4 + 5.6 * s), (6.8 * c, 3.4 + 6.8 * s)]));
            }
            parts.push(line(&[(0.0, 3.4), (3.6, -1.4)]));
            parts.push(dot(0.0, 3.4, 2.0));
            parts
        }),
        icon(
            "trend-down",
            Data,
            &["trend down", "decrease", "loss"],
            vec![
                bend(&[(-8.6, -5.6), (-2.8, 0.4), (1.0, -3.2), (8.2, 5.2)], 1.0),
                bend(&[(3.6, 5.6), (8.6, 5.6), (8.6, 0.6)], 1.2),
            ],
        ),
        // ---- table edits
        icon(
            "row-insert-above",
            Data,
            &["insert row", "add row above"],
            {
                let mut parts = cells(-8.6, 1.4, true);
                parts.extend(plus(0.0, -5.0));
                parts
            },
        ),
        icon(
            "row-insert-below",
            Data,
            &["insert row", "add row below"],
            {
                let mut parts = cells(-8.6, -7.0, true);
                parts.extend(plus(0.0, 5.0));
                parts
            },
        ),
        icon(
            "column-insert-left",
            Data,
            &["insert column", "add column left"],
            {
                let mut parts = cells(1.4, -8.6, false);
                parts.extend(plus(-5.0, 0.0));
                parts
            },
        ),
        icon(
            "column-insert-right",
            Data,
            &["insert column", "add column right"],
            {
                let mut parts = cells(-7.0, -8.6, false);
                parts.extend(plus(5.0, 0.0));
                parts
            },
        ),
        icon("row-delete", Data, &["delete row", "remove row"], {
            let mut parts = vec![outline(rrect(-9.0, -2.8, 12.6, 5.6, 1.6))];
            parts.push(line(&[(-4.8, -2.8), (-4.8, 2.8)]));
            parts.push(line(&[(-0.6, -2.8), (-0.6, 2.8)]));
            parts.extend(cross(7.0, 0.0));
            parts
        }),
        icon(
            "column-delete",
            Data,
            &["delete column", "remove column"],
            {
                let mut parts = vec![outline(rrect(-2.8, -9.0, 5.6, 12.6, 1.6))];
                parts.push(line(&[(-2.8, -4.8), (2.8, -4.8)]));
                parts.push(line(&[(-2.8, -0.6), (2.8, -0.6)]));
                parts.extend(cross(0.0, 7.0));
                parts
            },
        ),
        icon("merge-cells", Data, &["merge cells", "combine"], {
            let mut parts = vec![outline(rrect(-9.0, -6.0, 18.0, 12.0, 2.0))];
            parts.extend(super::dashed(&[(0.0, -6.0), (0.0, 6.0)], 3, 0.5));
            parts.extend(arrow_to((-7.0, 0.0), (-2.2, 0.0), 2.2));
            parts.extend(arrow_to((7.0, 0.0), (2.2, 0.0), 2.2));
            parts
        }),
        icon("split-cells", Data, &["unmerge", "split"], {
            let mut parts = vec![
                outline(rrect(-9.0, -6.0, 18.0, 12.0, 2.0)),
                line(&[(0.0, -6.0), (0.0, 6.0)]),
            ];
            parts.extend(arrow_to((-2.2, 0.0), (-7.0, 0.0), 2.2));
            parts.extend(arrow_to((2.2, 0.0), (7.0, 0.0), 2.2));
            parts
        }),
        icon(
            "freeze-panes",
            Data,
            &["freeze", "pin rows", "lock header"],
            vec![
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 2.4)),
                fill(rrect(-9.0, -5.0, 18.0, 2.0, 0.6)),
                fill(rrect(-5.0, -9.0, 2.0, 18.0, 0.6)),
                line(&[(-3.0, 3.0), (9.0, 3.0)]),
                line(&[(3.0, -3.0), (3.0, 9.0)]),
            ],
        ),
        icon(
            "pivot-table",
            Data,
            &["pivot", "summarize", "cross-tab"],
            vec![
                outline(rrect(-9.0, -9.0, 18.0, 18.0, 2.4)),
                line(&[(-9.0, -4.0), (9.0, -4.0)]),
                line(&[(-4.0, -9.0), (-4.0, 9.0)]),
                quad((5.6, -1.2), (5.6, 5.6), (0.0, 5.6), 0.0, 1.0),
                arrow_head((-0.6, 5.6), (-1.0, 0.0), 2.0),
            ],
        ),
        // ---- number formats
        icon(
            "sigma",
            Data,
            &["sum", "total", "autosum", "aggregate"],
            vec![bend(
                &[
                    (7.0, -7.6),
                    (-6.4, -7.6),
                    (1.4, 0.0),
                    (-6.4, 7.6),
                    (7.0, 7.6),
                ],
                0.9,
            )],
        ),
        icon(
            "percent",
            Data,
            &["percent", "ratio"],
            vec![
                outline(ring(-4.6, -4.6, 2.6)),
                outline(ring(4.6, 4.6, 2.6)),
                line(&[(6.6, -6.6), (-6.6, 6.6)]),
            ],
        ),
        icon("decimal-increase", Data, &["decimals", "precision"], {
            let mut parts = vec![
                dot(-7.6, 2.0, 1.3),
                outline(super::super::geometry::soft(
                    &ell(-3.0, -1.4, 2.2, 3.6),
                    0.6,
                    true,
                )),
                outline(super::super::geometry::soft(
                    &ell(3.6, -1.4, 2.2, 3.6),
                    0.6,
                    true,
                )),
            ];
            parts.extend(arrow_to((-4.0, 7.0), (7.0, 7.0), 2.0));
            parts
        }),
        icon("decimal-decrease", Data, &["decimals", "round"], {
            let mut parts = vec![
                dot(-5.0, 2.0, 1.3),
                outline(super::super::geometry::soft(
                    &ell(0.6, -1.4, 2.2, 3.6),
                    0.6,
                    true,
                )),
            ];
            parts.extend(arrow_to((5.0, 7.0), (-6.0, 7.0), 2.0));
            parts
        }),
        icon("sort-az", Data, &["sort ascending", "alphabetical"], {
            let mut parts = glyph('A', -8.6, -9.0, 6.4, 7.4);
            parts.extend(glyph('Z', -8.4, 1.6, 6.0, 7.4));
            parts.extend(arrow_to((5.0, -8.4), (5.0, 8.6), 2.6));
            parts
        }),
        icon("sort-za", Data, &["sort descending", "reverse"], {
            let mut parts = glyph('Z', -8.4, -9.0, 6.0, 7.4);
            parts.extend(glyph('A', -8.6, 1.6, 6.4, 7.4));
            parts.extend(arrow_to((5.0, -8.4), (5.0, 8.6), 2.6));
            parts
        }),
        icon(
            "conditional-format",
            Data,
            &["conditional format", "data bars", "rules"],
            {
                let mut parts = Vec::new();
                for (y, w) in [(-8.4, 12.4), (-2.2, 6.0), (4.0, 15.0)] {
                    parts.push(outline(rrect(-9.0, y, 18.0, 4.4, 1.4)));
                    parts.push(fill(rrect(-9.0, y, w, 4.4, 1.4)));
                }
                parts
            },
        ),
    ]
}

fn ell(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Pt> {
    (0..40)
        .map(|i| {
            let t = i as f32 / 40.0 * std::f32::consts::TAU;
            (cx + rx * t.cos(), cy + ry * t.sin())
        })
        .collect()
}
