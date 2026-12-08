//! Colour, paint and photo (world 6), drawn from its rows of `docs/icons/catalogue.md`.

use super::{all_turned, clear, dashed, head, icon, quad};
use crate::icon::Group::Paint;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, line, outline, placed, ring, rrect, soft, turned,
};
use crate::icon::{IconDef, Kind, Part};

fn open_arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Part {
    Part {
        points: arc(cx, cy, r, from, to),
        closed: false,
        kind: Kind::Line,
    }
}

/// A part filling a cut out of what is under it, in both styles.
fn hole(part: Part) -> Part {
    Part {
        kind: Kind::Clear,
        ..part
    }
}

/// The photo world's frame: a rounded square outline.
fn frame() -> Part {
    outline(rrect(-9.0, -9.0, 18.0, 18.0, 3.6))
}

/// A water drop, its point up (as `drop` is drawn), `k` its size.
fn drop_shape(cx: f32, cy: f32, k: f32) -> Vec<(f32, f32)> {
    let mut pts = vec![(cx, cy - 9.0 * k)];
    pts.extend(
        arc(cx, cy + 2.6 * k, 6.2 * k, -20.0, 200.0)
            .into_iter()
            .collect::<Vec<_>>(),
    );
    soft(&pts, 1.0 * k, true)
}

/// A wedge of a circle from `from` to `to` degrees.
fn wedge(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    let mut pts = vec![(cx, cy)];
    pts.extend(arc(cx, cy, r, from, to));
    soft(&pts, 1.2, true)
}

/// A half disc, the left (from 90° to 270°).
fn half_disc(cx: f32, cy: f32, r: f32) -> Vec<(f32, f32)> {
    let pts = arc(cx, cy, r, 90.0, 270.0);
    soft(&pts, 0.4, true)
}

/// An ellipse of `n` points.
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, n: usize) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// A four-pointed sparkle (as in `sparkles`), `r` from its middle to each point.
fn sparkle(cx: f32, cy: f32, r: f32) -> Part {
    let k = r * 0.28;
    fill(soft(
        &[
            (cx, cy - r),
            (cx + k, cy - k),
            (cx + r, cy),
            (cx + k, cy + k),
            (cx, cy + r),
            (cx - k, cy + k),
            (cx - r, cy),
            (cx - k, cy - k),
        ],
        r * 0.3,
        true,
    ))
}

/// Points on an ellipse from `from` to `to` degrees (y down).
fn ell_arc(cx: f32, cy: f32, rx: f32, ry: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    let n = ((to - from).abs() / 6.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / n as f32).to_radians();
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// The lasso: a wide loop left open at its lower left, a knot in the gap,
/// and the rope's end curling down from the knot.
fn lasso_loop() -> Vec<Part> {
    vec![
        Part {
            points: ell_arc(0.8, -2.6, 9.2, 6.6, 118.0, 515.0),
            closed: false,
            kind: Kind::Line,
        },
        outline(ring(-6.0, 3.4, 1.8)),
        quad((-6.0, 5.2), (-6.6, 8.8), (-3.4, 9.8), 0.0, 1.0),
    ]
}

/// The kit's `magnet`, poles up, as parts to scale and turn.
fn magnet_shape() -> Vec<Part> {
    vec![
        body(soft(
            &{
                let mut m = vec![(-7.6, -8.0), (-2.6, -8.0), (-2.6, 0.4)];
                m.extend(arc(0.0, 0.4, 2.6, 180.0, 0.0).into_iter().skip(1));
                m.extend([(2.6, -8.0), (7.6, -8.0), (7.6, 0.4)]);
                m.extend(arc(0.0, 0.4, 7.6, 0.0, 180.0).into_iter().skip(1));
                m
            },
            1.2,
            true,
        )),
        cut(line(&[(-7.6, -4.2), (-2.6, -4.2)])),
        cut(line(&[(2.6, -4.2), (7.6, -4.2)])),
    ]
}

/// `layers`'s flat diamond, `dy` down.
fn slab(dy: f32, k: f32) -> Vec<(f32, f32)> {
    soft(
        &[
            (0.0, -4.4 * k + dy),
            (8.8 * k, dy),
            (0.0, 4.4 * k + dy),
            (-8.8 * k, dy),
        ],
        1.6 * k,
        true,
    )
}

/// A stylus at 45°, its tip at the lower left.
fn stylus(k: f32, dx: f32, dy: f32) -> Vec<Part> {
    let parts = vec![
        body(soft(
            &[
                (-2.2, -9.0),
                (2.2, -9.0),
                (2.2, 3.6),
                (0.0, 8.4),
                (-2.2, 3.6),
            ],
            1.1,
            true,
        )),
        cut(line(&[(-2.2, 3.6), (2.2, 3.6)])),
    ];
    placed(all_turned(parts, 45.0), k, dx, dy)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- painting tools
        icon("brush", Paint, &["brush", "paintbrush", "paint"], {
            // Upright with its tip down, then turned so the tip is at the lower left.
            let parts = vec![
                body(rrect(-1.6, -10.4, 3.2, 8.4, 1.4)),
                body(rrect(-2.6, -2.0, 5.2, 3.2, 0.9)),
                fill(soft(
                    &[
                        (-2.6, 2.2),
                        (2.6, 2.2),
                        (2.2, 6.4),
                        (0.0, 10.4),
                        (-2.2, 6.4),
                    ],
                    1.0,
                    true,
                )),
            ];
            all_turned(parts, 45.0)
        }),
        icon("paint-bucket", Paint, &["bucket", "fill", "flood fill"], {
            let bucket = vec![
                body(soft(
                    &[(-5.4, -3.0), (5.4, -3.0), (4.4, 7.4), (-4.4, 7.4)],
                    1.4,
                    true,
                )),
                open_arc(0.0, -3.0, 3.8, 180.0, 360.0),
            ];
            let mut parts = placed(all_turned(bucket, -30.0), 1.0, -2.4, -0.8);
            parts.push(fill(soft(
                &[
                    (2.0, -6.2),
                    (5.6, -4.8),
                    (8.2, 1.0),
                    (8.4, 6.0),
                    (6.8, 7.0),
                    (5.6, 2.6),
                    (3.0, -2.6),
                ],
                1.4,
                true,
            )));
            parts
        }),
        icon(
            "airbrush",
            Paint,
            &["airbrush", "spray", "spray can"],
            vec![
                body(rrect(-7.6, -2.4, 8.0, 11.6, 2.4)),
                body(rrect(-5.4, -6.0, 3.6, 3.0, 0.9)),
                dot(3.0, -4.6, 1.0),
                dot(5.8, -7.2, 1.0),
                dot(6.2, -2.4, 1.0),
                dot(8.6, -4.8, 1.0),
            ],
        ),
        icon("smudge", Paint, &["smudge", "blend", "smear", "finger"], {
            let finger = vec![
                body(rrect(-2.2, -8.6, 4.4, 11.8, 2.2)),
                Part {
                    points: rrect(-1.2, -0.2, 2.4, 2.4, 1.0),
                    closed: true,
                    kind: Kind::CutBody,
                },
                cut(line(&[(-2.2, -4.4), (0.0, -4.4)])),
            ];
            let mut parts = placed(all_turned(finger, 40.0), 1.0, 1.8, -1.8);
            parts.push(Part {
                points: (0..=16)
                    .map(|i| {
                        let t = i as f32 / 16.0;
                        (
                            -9.0 + 9.0 * t,
                            8.4 - 1.2 * (2.0 * std::f32::consts::PI * t).sin(),
                        )
                    })
                    .collect(),
                closed: false,
                kind: Kind::Line,
            });
            parts
        }),
        icon("blur", Paint, &["blur", "gaussian", "soft", "defocus"], {
            let mut parts = vec![dot(0.0, 0.0, 2.2)];
            for i in 0..6 {
                let a = (i as f32 * 60.0).to_radians();
                parts.push(dot(5.0 * a.cos(), 5.0 * a.sin(), 1.2));
            }
            for i in 0..12 {
                let a = (15.0 + i as f32 * 30.0).to_radians();
                parts.push(dot(8.6 * a.cos(), 8.6 * a.sin(), 0.75));
            }
            parts
        }),
        icon(
            "sharpen",
            Paint,
            &["sharpen", "detail", "crisp"],
            vec![
                outline(soft(&[(0.0, -9.4), (6.4, 9.0), (-6.4, 9.0)], 1.3, true)),
                fill(soft(&[(0.0, -6.8), (5.2, 8.2), (0.0, 8.2)], 1.6, true)),
            ],
        ),
        icon("dodge", Paint, &["dodge", "lighten", "exposure brush"], {
            let mut parts = vec![
                outline(ring(2.6, -2.6, 3.6)),
                line(&[(-0.4, 0.4), (-8.4, 8.4)]),
            ];
            for i in 0..6 {
                let a = (i as f32 * 60.0 - 30.0).to_radians();
                parts.push(line(&[
                    (2.6 + 5.4 * a.cos(), -2.6 + 5.4 * a.sin()),
                    (2.6 + 6.8 * a.cos(), -2.6 + 6.8 * a.sin()),
                ]));
            }
            parts
        }),
        icon(
            "burn",
            Paint,
            &["burn", "darken"],
            vec![
                fill(ring(2.6, -2.6, 5.4)),
                line(&[(-1.4, 1.4), (-8.4, 8.4)]),
            ],
        ),
        icon("sponge", Paint, &["sponge", "saturate", "desaturate"], {
            let sponge = vec![
                body(rrect(-8.6, -5.6, 17.2, 11.2, 3.4)),
                Part {
                    points: ring(-4.4, -1.6, 1.2),
                    closed: true,
                    kind: Kind::CutBody,
                },
                Part {
                    points: ring(1.0, -2.6, 1.0),
                    closed: true,
                    kind: Kind::CutBody,
                },
                Part {
                    points: ring(4.6, 1.4, 1.2),
                    closed: true,
                    kind: Kind::CutBody,
                },
                Part {
                    points: ring(-1.2, 2.4, 1.0),
                    closed: true,
                    kind: Kind::CutBody,
                },
            ];
            all_turned(sponge, -18.0)
        }),
        icon(
            "clone-stamp",
            Paint,
            &["clone", "stamp", "copy pixels"],
            vec![
                body(ring(0.0, -6.0, 3.0)),
                body(rrect(-1.6, -3.4, 3.2, 4.8, 0.8)),
                body(rrect(-8.4, 1.4, 16.8, 4.4, 1.6)),
                line(&[(-8.4, 8.8), (8.4, 8.8)]),
            ],
        ),
        icon(
            "healing",
            Paint,
            &["heal", "spot remove", "retouch", "bandage"],
            {
                let band = vec![
                    body(rrect(-10.0, -3.6, 20.0, 7.2, 3.6)),
                    cut(line(&[(-3.2, -3.6), (-3.2, 3.6)])),
                    cut(line(&[(3.2, -3.6), (3.2, 3.6)])),
                    Part {
                        points: ring(-1.2, -1.2, 0.7),
                        closed: true,
                        kind: Kind::CutDot,
                    },
                    Part {
                        points: ring(1.2, -1.2, 0.7),
                        closed: true,
                        kind: Kind::CutDot,
                    },
                    Part {
                        points: ring(-1.2, 1.2, 0.7),
                        closed: true,
                        kind: Kind::CutDot,
                    },
                    Part {
                        points: ring(1.2, 1.2, 0.7),
                        closed: true,
                        kind: Kind::CutDot,
                    },
                ];
                all_turned(band, -45.0)
            },
        ),
        icon(
            "patch-tool",
            Paint,
            &["patch", "repair area", "content aware move"],
            {
                let blob = |dx: f32, dy: f32| -> Vec<(f32, f32)> {
                    soft(
                        &[
                            (-4.0, -3.0),
                            (2.6, -4.0),
                            (4.2, 1.4),
                            (0.4, 4.2),
                            (-4.2, 2.4),
                        ],
                        1.6,
                        true,
                    )
                    .into_iter()
                    .map(|(x, y)| (x + dx, y + dy))
                    .collect()
                };
                let mut parts = dashed(&blob(-4.6, 4.4), 8, 0.5);
                parts.push(body(blob(4.6, -4.4)));
                parts.push(line(&[(-1.0, 0.6), (0.8, -0.8)]));
                parts.push(head((1.6, -1.4), (0.78, -0.62), 1.5));
                parts
            },
        ),
        icon("red-eye", Paint, &["red eye", "pet eye", "eye fix"], {
            let almond = [
                (-9.4, 0.0),
                (-5.0, -4.6),
                (0.0, -6.0),
                (5.0, -4.6),
                (9.4, 0.0),
                (5.0, 4.6),
                (0.0, 6.0),
                (-5.0, 4.6),
            ];
            vec![
                outline(soft(&almond, 2.4, true)),
                outline(ring(0.0, 0.0, 2.6)),
                line(&[(0.0, -9.2), (0.0, -5.0)]),
                line(&[(0.0, 5.0), (0.0, 9.2)]),
                dot(0.0, 0.0, 0.9),
            ]
        }),
        // ---- gradients
        icon(
            "gradient-linear",
            Paint,
            &["gradient", "linear", "fade"],
            vec![
                frame(),
                fill(rrect(-6.0, -6.4, 2.0, 12.8, 0.8)),
                fill(rrect(-1.1, -6.4, 1.0, 12.8, 0.5)),
                line(&[(2.8, -6.4), (2.8, 6.4)]),
                line(&[(5.8, -5.0), (5.8, -3.6)]),
                line(&[(5.8, -0.7), (5.8, 0.7)]),
                line(&[(5.8, 3.6), (5.8, 5.0)]),
            ],
        ),
        icon(
            "gradient-radial",
            Paint,
            &["radial", "circular gradient"],
            {
                let mut parts = vec![
                    frame(),
                    fill(ring(0.0, 0.0, 2.2)),
                    outline(ring(0.0, 0.0, 4.6)),
                ];
                for i in 0..12 {
                    let a = (i as f32 * 30.0).to_radians();
                    parts.push(dot(6.8 * a.cos(), 6.8 * a.sin(), 0.7));
                }
                parts
            },
        ),
        icon(
            "gradient-angular",
            Paint,
            &["angular", "conic", "sweep", "angle"],
            vec![
                frame(),
                outline(ring(0.0, 0.0, 6.4)),
                fill(wedge(0.0, 0.0, 6.4, 270.0, 360.0)),
                fill(wedge(0.0, 0.0, 6.4, 8.0, 40.0)),
                line(&[
                    (0.0, 0.0),
                    (
                        6.4 * 70f32.to_radians().cos(),
                        6.4 * 70f32.to_radians().sin(),
                    ),
                ]),
            ],
        ),
        icon(
            "gradient-diamond",
            Paint,
            &["diamond", "gradient"],
            vec![
                frame(),
                outline(soft(
                    &[(0.0, -6.8), (6.8, 0.0), (0.0, 6.8), (-6.8, 0.0)],
                    1.2,
                    true,
                )),
                fill(soft(
                    &[(0.0, -3.0), (3.0, 0.0), (0.0, 3.0), (-3.0, 0.0)],
                    0.6,
                    true,
                )),
            ],
        ),
        icon(
            "gradient-reflected",
            Paint,
            &["reflected gradient", "mirror gradient"],
            vec![
                frame(),
                fill(rrect(-1.0, -6.4, 2.0, 12.8, 0.8)),
                line(&[(-4.2, -6.4), (-4.2, 6.4)]),
                line(&[(4.2, -6.4), (4.2, 6.4)]),
                line(&[(-6.6, -5.0), (-6.6, -3.6)]),
                line(&[(-6.6, -0.7), (-6.6, 0.7)]),
                line(&[(-6.6, 3.6), (-6.6, 5.0)]),
                line(&[(6.6, -5.0), (6.6, -3.6)]),
                line(&[(6.6, -0.7), (6.6, 0.7)]),
                line(&[(6.6, 3.6), (6.6, 5.0)]),
            ],
        ),
        // ---- colour
        icon(
            "fill-stroke",
            Paint,
            &["fill", "stroke", "swatch", "colour"],
            vec![
                fill(rrect(-9.2, -9.2, 11.4, 11.4, 2.6)),
                clear(rrect(-3.4, -3.4, 13.0, 13.0, 3.0)),
                fill(rrect(-2.6, -2.6, 11.6, 11.6, 2.6)),
                clear(rrect(0.6, 0.6, 5.2, 5.2, 1.0)),
            ],
        ),
        icon(
            "swatches",
            Paint,
            &["swatches", "palette", "colour book"],
            {
                // A fan deck: three chips pinned at the lower left, fanned to the right, each with
                // its colour at the far end; the upright one in front.
                let pivot = (-5.6, 6.8);
                let chip = |deg: f32| -> Vec<Part> {
                    let place = |p: Part| {
                        let t = turned(p, deg);
                        Part {
                            points: t
                                .points
                                .iter()
                                .map(|(x, y)| (x + pivot.0, y + pivot.1))
                                .collect(),
                            ..t
                        }
                    };
                    let card = rrect(-2.6, -15.0, 5.2, 16.4, 2.0);
                    vec![
                        place(hole(Part {
                            points: card.clone(),
                            closed: true,
                            kind: Kind::Line,
                        })),
                        place(Part {
                            points: card,
                            closed: true,
                            kind: Kind::Line,
                        }),
                        place(fill(rrect(-2.6, -15.0, 5.2, 4.2, 2.0))),
                    ]
                };
                let mut parts = chip(70.0);
                parts.extend(chip(35.0));
                parts.extend(chip(0.0));
                parts.push(dot(pivot.0, pivot.1, 1.1));
                parts
            },
        ),
        icon("palette", Paint, &["palette", "paint", "artist"], {
            let mut pts = arc(0.0, 0.0, 9.0, 0.0, 300.0);
            pts.push((4.2, -2.4));
            pts.push((7.2, 2.4));
            vec![
                body(soft(&pts, 1.8, true)),
                Part {
                    points: ring(2.6, 4.6, 1.8),
                    closed: true,
                    kind: Kind::CutBody,
                },
                Part {
                    points: ring(-4.6, -3.4, 1.5),
                    closed: true,
                    kind: Kind::CutDot,
                },
                Part {
                    points: ring(-0.6, -5.8, 1.5),
                    closed: true,
                    kind: Kind::CutDot,
                },
                Part {
                    points: ring(-5.4, 1.8, 1.5),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ]
        }),
        icon(
            "blend-mode",
            Paint,
            &["blend mode", "multiply", "screen", "overlay"],
            {
                // The overlap of the two circles: a lens, its tips rounded.
                let lens: Vec<(f32, f32)> = (0..32)
                    .map(|i| {
                        let a = i as f32 / 32.0 * std::f32::consts::TAU;
                        (2.3 * a.cos(), 4.4 * a.sin())
                    })
                    .collect();
                vec![
                    outline(ring(-3.2, 0.0, 5.6)),
                    outline(ring(3.2, 0.0, 5.6)),
                    fill(lens),
                ]
            },
        ),
        icon("opacity", Paint, &["opacity", "transparency", "alpha"], {
            let mut parts = vec![frame()];
            for r in 0..3 {
                for c in 0..3 {
                    if (r + c) % 2 == 0 {
                        let (x, y) = (-6.6 + c as f32 * 4.8, -6.6 + r as f32 * 4.8);
                        parts.push(fill(rrect(x, y, 3.6, 3.6, 0.6)));
                    }
                }
            }
            parts
        }),
        icon("pattern", Paint, &["pattern", "hatch", "texture fill"], {
            let mut parts = vec![frame()];
            for c in [-6.0_f32, -2.0, 2.0, 6.0] {
                // y = -x + c, cut to the box ±6.6.
                let (x0, x1) = ((-6.6_f32).max(c - 6.6), 6.6_f32.min(c + 6.6));
                parts.push(line(&[(x0, -x0 + c), (x1, -x1 + c)]));
            }
            parts
        }),
        // ---- adjustments
        icon(
            "contrast",
            Paint,
            &["contrast", "adjustment", "tone"],
            vec![outline(ring(0.0, 0.0, 8.6)), fill(half_disc(0.0, 0.0, 8.6))],
        ),
        icon(
            "exposure",
            Paint,
            &["exposure", "ev", "stops"],
            vec![
                fill(soft(&[(9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)], 3.6, true)),
                frame(),
                line(&[(-6.4, -3.4), (-1.6, -3.4)]),
                line(&[(-4.0, -5.8), (-4.0, -1.0)]),
                hole(rrect(1.4, 3.6, 5.2, 1.6, 0.8).pipe_part()),
            ],
        ),
        icon(
            "levels",
            Paint,
            &["levels", "input", "black point"],
            vec![
                fill(soft(
                    &[
                        (-9.0, 3.4),
                        (-6.0, -2.0),
                        (-3.6, 0.4),
                        (0.0, -7.0),
                        (3.0, -1.6),
                        (5.6, -4.0),
                        (9.0, 3.4),
                    ],
                    1.0,
                    true,
                )),
                fill(soft(&[(-8.0, 6.0), (-6.4, 9.0), (-9.6, 9.0)], 0.5, true)),
                fill(soft(&[(0.0, 6.0), (1.6, 9.0), (-1.6, 9.0)], 0.5, true)),
                fill(soft(&[(8.0, 6.0), (9.6, 9.0), (6.4, 9.0)], 0.5, true)),
            ],
        ),
        icon("curves", Paint, &["curves", "tone curve", "rgb curve"], {
            let mut parts = vec![frame()];
            parts.extend([
                line(&[(0.0, -6.6), (0.0, -5.2)]),
                line(&[(0.0, 5.2), (0.0, 6.6)]),
                line(&[(-6.6, 0.0), (-5.2, 0.0)]),
                line(&[(5.2, 0.0), (6.6, 0.0)]),
            ]);
            parts.push(quad((-6.6, 6.6), (-1.6, 6.0), (0.0, 0.0), 0.0, 1.0));
            parts.push(quad((0.0, 0.0), (1.6, -6.0), (6.6, -6.6), 0.0, 1.0));
            parts
        }),
        icon(
            "histogram",
            Paint,
            &["histogram", "distribution", "tones"],
            vec![
                fill(soft(
                    &[
                        (-9.0, 7.0),
                        (-5.6, -3.6),
                        (-2.6, 2.0),
                        (1.6, -7.6),
                        (5.6, 1.4),
                        (9.0, 7.0),
                    ],
                    1.4,
                    true,
                )),
                line(&[(-9.4, 8.6), (9.4, 8.6)]),
            ],
        ),
        icon(
            "saturation",
            Paint,
            &["saturation", "vibrance", "colour intensity"],
            {
                let drop = drop_shape(0.0, 0.4, 1.0);
                // The drop's left half, inside its outline.
                let left = [
                    (0.0, -7.4),
                    (-3.4, -2.6),
                    (-5.0, 1.8),
                    (-4.4, 5.6),
                    (-2.2, 7.6),
                    (0.0, 8.0),
                ];
                vec![outline(drop), fill(soft(&left, 1.2, true))]
            },
        ),
        icon(
            "vignette",
            Paint,
            &["vignette", "edges", "darken corners"],
            {
                let ellipse: Vec<(f32, f32)> = (0..48)
                    .map(|i| {
                        let a = i as f32 / 48.0 * std::f32::consts::TAU;
                        (6.6 * a.cos(), 5.4 * a.sin())
                    })
                    .collect();
                vec![
                    fill(rrect(-9.0, -9.0, 18.0, 18.0, 3.6)),
                    clear(ellipse.clone()),
                    outline(ellipse),
                ]
            },
        ),
        icon(
            "grain",
            Paint,
            &["grain", "film", "noise", "texture"],
            vec![
                frame(),
                dot(-5.0, -5.2, 1.1),
                dot(-0.6, -4.0, 0.8),
                dot(4.6, -5.6, 1.0),
                dot(-3.4, 0.4, 0.8),
                dot(2.0, 0.8, 1.2),
                dot(5.6, 3.0, 0.8),
                dot(-5.2, 5.0, 1.0),
                dot(0.8, 5.6, 0.9),
            ],
        ),
        icon(
            "denoise",
            Paint,
            &["denoise", "noise reduction", "clean"],
            vec![
                frame(),
                line(&[(0.0, -9.0), (0.0, 9.0)]),
                dot(-5.4, -5.0, 1.0),
                dot(-2.6, -2.0, 0.8),
                dot(-5.6, 1.4, 0.8),
                dot(-3.0, 5.0, 1.0),
                dot(-6.0, 6.0, 0.7),
            ],
        ),
        icon(
            "compare",
            Paint,
            &["before after", "compare", "split"],
            vec![
                frame(),
                line(&[(0.0, -9.0), (0.0, 9.0)]),
                clear(ring(0.0, 0.0, 3.4)),
                outline(ring(0.0, 0.0, 2.8)),
                head((-4.6, 0.0), (-1.0, 0.0), 1.3),
                head((4.6, 0.0), (1.0, 0.0), 1.3),
            ],
        ),
        icon(
            "straighten",
            Paint,
            &["straighten", "level", "angle", "horizon"],
            {
                // A picture whose horizon is tilted, the level it is turned to dashed.
                vec![
                    frame(),
                    line(&[(-6.4, 3.4), (6.4, -3.4)]),
                    line(&[(-6.4, 0.0), (-4.2, 0.0)]),
                    line(&[(-1.1, 0.0), (1.1, 0.0)]),
                    line(&[(4.2, 0.0), (6.4, 0.0)]),
                ]
            },
        ),
        icon(
            "aspect-ratio",
            Paint,
            &["aspect ratio", "ratio", "proportions"],
            vec![
                outline(rrect(-9.4, -6.6, 18.8, 13.2, 2.4)),
                bend(&[(-6.4, -0.6), (-6.4, -3.6), (-3.4, -3.6)], 1.0),
                bend(&[(6.4, 0.6), (6.4, 3.6), (3.4, 3.6)], 1.0),
            ],
        ),
        icon("panorama", Paint, &["panorama", "wide", "stitch"], {
            let top: Vec<(f32, f32)> = (0..=12)
                .map(|i| {
                    let t = i as f32 / 12.0;
                    (
                        -9.4 + 18.8 * t,
                        -6.4 + 2.2 * (std::f32::consts::PI * t).sin(),
                    )
                })
                .collect();
            let mut pts = top.clone();
            pts.extend(top.iter().rev().map(|(x, y)| (*x, -*y)));
            vec![
                outline(soft(&pts, 1.6, true)),
                bend(
                    &[
                        (-6.4, 3.0),
                        (-2.6, -0.6),
                        (0.4, 1.8),
                        (3.0, -0.4),
                        (6.4, 3.0),
                    ],
                    0.8,
                ),
            ]
        }),
        icon(
            "aperture",
            Paint,
            &["aperture", "iris", "lens", "f-stop", "bokeh"],
            {
                let mut parts = vec![outline(ring(0.0, 0.0, 9.0))];
                let hex: Vec<(f32, f32)> = (0..6)
                    .map(|i| {
                        let a = (i as f32 * 60.0 - 90.0).to_radians();
                        (3.4 * a.cos(), 3.4 * a.sin())
                    })
                    .collect();
                for (i, &(x, y)) in hex.iter().enumerate() {
                    let a = (i as f32 * 60.0 - 90.0 + 70.0).to_radians();
                    parts.push(line(&[(x, y), (8.6 * a.cos(), 8.6 * a.sin())]));
                }
                parts
            },
        ),
        // ---- selection
        icon("lasso", Paint, &["lasso", "freehand select"], lasso_loop()),
        icon(
            "lasso-polygon",
            Paint,
            &["polygonal lasso", "straight select"],
            {
                let pts = [
                    (-8.0, -1.6),
                    (-3.6, -8.4),
                    (6.4, -6.6),
                    (8.4, 2.6),
                    (-1.6, 7.6),
                ];
                let mut parts = vec![outline(soft(&pts, 0.8, true))];
                parts.extend(pts.iter().map(|&(x, y)| dot(x, y, 1.3)));
                parts
            },
        ),
        icon("lasso-magnetic", Paint, &["magnetic lasso", "edge snap"], {
            // A smaller loop at the upper right, a magnet at the lower left with its poles turned to it.
            let mut parts = vec![outline(ellipse(3.0, -3.8, 7.0, 4.8, 48))];
            parts.extend(placed(all_turned(magnet_shape(), 45.0), 0.5, -5.0, 5.0));
            parts
        }),
        icon("marquee", Paint, &["marquee", "rectangle select"], {
            dashed(&rrect(-9.0, -7.0, 18.0, 14.0, 2.0), 10, 0.5)
        }),
        icon(
            "marquee-ellipse",
            Paint,
            &["ellipse select", "round selection"],
            dashed(&ellipse(0.0, 0.0, 9.0, 6.6, 48), 10, 0.5),
        ),
        icon(
            "quick-select",
            Paint,
            &["quick select", "brush select", "paint selection"],
            {
                // A brush whose tip sits in a dashed ring, the ring open where the brush crosses it.
                let brush = vec![
                    body(rrect(-1.6, -10.4, 3.2, 8.4, 1.4)),
                    body(rrect(-2.6, -2.0, 5.2, 3.2, 0.9)),
                    fill(soft(
                        &[
                            (-2.6, 2.2),
                            (2.6, 2.2),
                            (2.2, 6.4),
                            (0.0, 10.4),
                            (-2.2, 6.4),
                        ],
                        1.0,
                        true,
                    )),
                ];
                let mut parts = dashed(&arc(-3.6, 3.6, 5.4, -10.0, 280.0), 7, 0.5);
                parts.extend(placed(all_turned(brush, 45.0), 0.7, 1.55, -1.55));
                parts
            },
        ),
        icon(
            "select-subject",
            Paint,
            &["select subject", "object select", "ai select"],
            {
                let corner = |x: f32, y: f32, sx: f32, sy: f32| {
                    bend(&[(x, y + 3.0 * sy), (x, y), (x + 3.0 * sx, y)], 1.0)
                };
                vec![
                    corner(-9.0, -9.0, 1.0, 1.0),
                    corner(-9.0, 9.0, 1.0, -1.0),
                    corner(9.0, 9.0, -1.0, -1.0),
                    outline(ring(0.0, -2.2, 2.8)),
                    Part {
                        points: arc(0.0, 7.8, 5.4, 200.0, 340.0),
                        closed: false,
                        kind: Kind::Line,
                    },
                    sparkle(7.0, -7.0, 2.8),
                ]
            },
        ),
        icon(
            "refine-edge",
            Paint,
            &["refine edge", "select and mask", "smooth edge", "edge"],
            {
                // Jagged pixel steps on the left half of a circle, a smooth edge on the right.
                let mut pts = vec![
                    (0.0, 8.4),
                    (-5.0, 8.4),
                    (-5.0, 5.0),
                    (-8.4, 5.0),
                    (-8.4, -5.0),
                    (-5.0, -5.0),
                    (-5.0, -8.4),
                    (0.0, -8.4),
                ];
                pts.extend(arc(0.0, 0.0, 8.4, -90.0, 90.0).into_iter().skip(1));
                pts.pop();
                vec![outline(soft(&pts, 0.6, true))]
            },
        ),
        icon(
            "liquify",
            Paint,
            &["liquify", "push", "forward warp", "distort"],
            {
                // Forward warp: a brush ring pushes three lines to the right where it passes.
                let push = |y: f32, k: f32| k * (-(y / 3.6) * (y / 3.6)).exp();
                let n = 24;
                let ys: Vec<f32> = (0..=n).map(|i| -8.8 + 17.6 * i as f32 / n as f32).collect();
                let mut parts = vec![
                    outline(ring(-5.6, 0.0, 2.8)),
                    head((-0.6, 0.0), (1.0, 0.0), 1.3),
                ];
                for (x0, k) in [(1.6, 3.6), (5.2, 2.6), (8.6, 1.4)] {
                    parts.push(Part {
                        points: ys.iter().map(|&y| (x0 + push(y, k) - k, y)).collect(),
                        closed: false,
                        kind: Kind::Line,
                    });
                }
                parts
            },
        ),
        icon(
            "symmetry",
            Paint,
            &["symmetry", "mirror paint", "mirror x"],
            {
                // An ink blot: one shape painted, the same shape mirrored across a dashed axis.
                let half = [
                    (-1.8, -7.2),
                    (-6.2, -8.8),
                    (-9.0, -4.4),
                    (-6.0, -0.6),
                    (-8.8, 4.6),
                    (-5.2, 8.6),
                    (-1.8, 4.4),
                ];
                let other: Vec<(f32, f32)> = half.iter().rev().map(|&(x, y)| (-x, y)).collect();
                vec![
                    line(&[(0.0, -9.0), (0.0, -7.0)]),
                    line(&[(0.0, -4.2), (0.0, -2.2)]),
                    line(&[(0.0, 0.6), (0.0, 2.6)]),
                    line(&[(0.0, 5.4), (0.0, 7.4)]),
                    body(soft(&half, 1.8, true)),
                    body(soft(&other, 1.8, true)),
                ]
            },
        ),
        icon(
            "generative-fill",
            Paint,
            &["generative fill", "ai fill", "remove", "content aware"],
            {
                let mut parts = dashed(&rrect(-9.0, -7.4, 18.0, 14.8, 2.4), 10, 0.5);
                parts.push(sparkle(0.0, 0.0, 4.6));
                parts
            },
        ),
        // ---- masks
        icon(
            "layer-mask",
            Paint,
            &["layer mask", "mask", "hide"],
            vec![
                fill(rrect(-9.0, -9.0, 18.0, 18.0, 3.6)),
                clear(ring(0.0, 0.0, 4.4)),
            ],
        ),
        icon(
            "mask-linear",
            Paint,
            &["linear mask", "graduated filter"],
            all_turned(
                vec![
                    line(&[(-8.6, -5.4), (8.6, -5.4)]),
                    line(&[(-8.6, 0.0), (-2.8, 0.0)]),
                    line(&[(2.8, 0.0), (8.6, 0.0)]),
                    line(&[(-8.6, 5.4), (8.6, 5.4)]),
                    outline(ring(0.0, 0.0, 1.9)),
                ],
                -25.0,
            ),
        ),
        icon("mask-radial", Paint, &["radial mask", "radial filter"], {
            // A tilted ellipse with its four handles and the pin in its middle.
            let mut parts = vec![outline(ellipse(0.0, 0.0, 8.4, 5.8, 48))];
            for (x, y) in [(8.4, 0.0), (-8.4, 0.0), (0.0, 5.8), (0.0, -5.8)] {
                parts.push(clear(ring(x, y, 2.0)));
                parts.push(dot(x, y, 1.3));
            }
            parts.push(outline(ring(0.0, 0.0, 1.8)));
            all_turned(parts, -35.0)
        }),
        // ---- layers and brushes
        icon(
            "layer-add",
            Paint,
            &["new layer", "add layer"],
            vec![
                body(slab(-2.2, 0.9)),
                bend(&[(-7.9, 1.8), (0.0, 5.8), (7.9, 1.8)], 1.4),
                line(&[(4.6, -8.0), (9.4, -8.0)]),
                line(&[(7.0, -10.4), (7.0, -5.6)]),
            ],
        ),
        icon(
            "layer-merge",
            Paint,
            &["merge", "combine layers", "flatten"],
            vec![
                // Two layers above, one below, a chevron between.
                outline(slab(-6.8, 0.62)),
                bend(&[(-5.5, -4.4), (0.0, -1.6), (5.5, -4.4)], 1.0),
                head((0.0, 1.8), (0.0, 1.0), 1.4),
                body(slab(6.6, 0.62)),
            ],
        ),
        icon(
            "brush-size",
            Paint,
            &["brush size", "diameter", "tip"],
            vec![
                fill(ring(-8.4, 0.0, 1.0)),
                fill(ring(-2.8, 0.0, 2.0)),
                fill(ring(5.2, 0.0, 3.4)),
            ],
        ),
        icon(
            "brush-hardness",
            Paint,
            &["hardness", "soft edge", "feather"],
            {
                let mut parts = vec![fill(ring(-4.8, 0.0, 3.8)), fill(ring(4.8, 0.0, 2.0))];
                for i in 0..14 {
                    let a = (i as f32 * 360.0 / 14.0).to_radians();
                    parts.push(dot(4.8 + 3.7 * a.cos(), 3.7 * a.sin(), 0.42));
                }
                parts
            },
        ),
        icon("pen-pressure", Paint, &["pressure", "tablet", "stylus"], {
            // The stylus presses down at the lower left; two arcs spread from its tip.
            let mut parts = stylus(0.9, 1.95, -1.95);
            parts.push(Part {
                points: arc(-3.4, 3.4, 2.8, 100.0, 170.0),
                closed: false,
                kind: Kind::Line,
            });
            parts.push(Part {
                points: arc(-3.4, 3.4, 5.4, 95.0, 175.0),
                closed: false,
                kind: Kind::Line,
            });
            parts
        }),
        // ---- colour and looks
        icon(
            "white-balance",
            Paint,
            &["white balance", "wb", "temperature", "tint"],
            vec![
                outline(rrect(-9.0, -7.0, 18.0, 14.0, 2.8)),
                bend(
                    &[
                        (-6.4, -3.2),
                        (-5.2, 3.2),
                        (-3.6, -1.0),
                        (-2.0, 3.2),
                        (-0.8, -3.2),
                    ],
                    1.0,
                ),
                line(&[(2.0, -3.2), (2.0, 3.2)]),
                bend(
                    &[
                        (2.0, -3.2),
                        (4.6, -3.2),
                        (5.6, -2.2),
                        (5.6, -1.0),
                        (4.6, 0.0),
                        (2.0, 0.0),
                    ],
                    0.8,
                ),
                bend(
                    &[
                        (2.0, 0.0),
                        (5.0, 0.0),
                        (6.2, 1.0),
                        (6.2, 2.2),
                        (5.0, 3.2),
                        (2.0, 3.2),
                    ],
                    0.8,
                ),
            ],
        ),
        icon(
            "colour-grade",
            Paint,
            &[
                "colour grading",
                "wheels",
                "split toning",
                "lift gamma gain",
            ],
            vec![
                // Shadows, midtones and highlights: three wheels, each pushed a different way.
                outline(ring(0.0, -4.8, 3.8)),
                outline(ring(-5.0, 4.4, 3.8)),
                outline(ring(5.0, 4.4, 3.8)),
                dot(1.2, -5.8, 1.0),
                dot(-6.2, 5.2, 1.0),
                dot(5.6, 3.0, 1.0),
            ],
        ),
        icon(
            "invert",
            Paint,
            &["invert", "negative", "reverse colours"],
            vec![
                outline(ring(0.0, 0.0, 8.6)),
                fill(soft(&arc(0.0, 0.0, 8.6, 90.0, 270.0), 0.4, true)),
                clear(ring(-4.0, 0.0, 2.0)),
                outline(ring(-4.0, 0.0, 1.4)),
                dot(4.0, 0.0, 2.0),
            ],
        ),
        icon(
            "preset",
            Paint,
            &["preset", "look", "filter", "style"],
            vec![
                // A picture with a bookmark ribbon: a saved look.
                outline(rrect(-9.0, -7.4, 18.0, 14.8, 2.6)),
                bend(
                    &[
                        (-6.4, 4.2),
                        (-2.4, -0.4),
                        (0.4, 2.4),
                        (2.4, 0.6),
                        (6.4, 4.2),
                    ],
                    0.6,
                ),
                clear(soft(
                    &[
                        (1.8, -8.6),
                        (8.6, -8.6),
                        (8.6, -0.6),
                        (5.2, -2.8),
                        (1.8, -0.6),
                    ],
                    0.8,
                    true,
                )),
                fill(soft(
                    &[
                        (3.0, -7.8),
                        (7.4, -7.8),
                        (7.4, -1.8),
                        (5.2, -3.4),
                        (3.0, -1.8),
                    ],
                    0.6,
                    true,
                )),
            ],
        ),
        icon(
            "lut",
            Paint,
            &["lut", "look up table", "cube", "look"],
            vec![
                outline(soft(
                    &[
                        (-8.6, -4.0),
                        (-4.0, -8.6),
                        (8.6, -8.6),
                        (8.6, 4.0),
                        (4.0, 8.6),
                        (-8.6, 8.6),
                    ],
                    1.4,
                    true,
                )),
                line(&[(-8.6, -4.0), (4.0, -4.0), (8.6, -8.6)]),
                line(&[(4.0, -4.0), (4.0, 8.6)]),
                line(&[(-2.3, -4.0), (-2.3, 8.6)]),
                line(&[(-8.6, 2.3), (4.0, 2.3)]),
                fill(rrect(-8.6, -4.0, 6.3, 6.3, 0.8)),
            ],
        ),
        icon(
            "clipping",
            Paint,
            &["clipping", "clipped highlights", "blown out", "crushed"],
            vec![
                frame(),
                fill(soft(&[(-6.6, -6.6), (-1.8, -6.6), (-6.6, -1.8)], 0.6, true)),
                fill(soft(&[(6.6, -6.6), (6.6, -1.8), (1.8, -6.6)], 0.6, true)),
            ],
        ),
        icon(
            "smart-object",
            Paint,
            &["smart object", "linked", "embedded", "non destructive"],
            vec![
                // A layer's picture, and the page badge of an embedded file at its corner.
                outline(rrect(-9.0, -9.0, 15.0, 15.0, 3.0)),
                dot(-1.6, -4.6, 1.3),
                bend(&[(-6.2, 2.2), (-3.4, -1.4), (-1.0, 1.0)], 0.5),
                clear(rrect(0.6, 0.6, 9.2, 9.6, 1.4)),
                outline(soft(
                    &[(1.6, 1.6), (6.0, 1.6), (9.0, 4.6), (9.0, 9.4), (1.6, 9.4)],
                    0.9,
                    true,
                )),
                bend(&[(6.0, 1.6), (6.0, 4.6), (9.0, 4.6)], 0.6),
            ],
        ),
    ]
}

/// A closed shape of points, as a part (for `hole`).
trait PipePart {
    fn pipe_part(self) -> Part;
}
impl PipePart for Vec<(f32, f32)> {
    fn pipe_part(self) -> Part {
        Part {
            points: self,
            closed: true,
            kind: Kind::Fill,
        }
    }
}
