//! Stage and lighting (world 22), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Fixtures are drawn side-on like the kit's `spotlight`; attributes (gobo, prism,
//! frost, framing) as the shape of the light they make.

use super::text::glyph;
use super::{all_turned, clear, dashed, dotted, icon, quad};
use crate::icon::Group::Stage;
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

fn ell(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Pt> {
    (0..48)
        .map(|i| {
            let t = i as f32 / 48.0 * std::f32::consts::TAU;
            (cx + rx * t.cos(), cy + ry * t.sin())
        })
        .collect()
}

/// The piece of a circle of radius `r` cut off by a chord `d` from its centre, facing `deg`.
fn segment(r: f32, d: f32, deg: f32) -> Vec<Pt> {
    let half = (d / r).acos().to_degrees();
    arc(0.0, 0.0, r, deg - half, deg + half)
}

/// A cloud puff of round bumps.
fn puff(cx: f32, cy: f32, k: f32) -> Vec<Pt> {
    let mut pts = arc(cx - 2.6 * k, cy + 0.8 * k, 2.4 * k, 90.0, 230.0);
    pts.extend(arc(cx, cy - 1.0 * k, 3.0 * k, 190.0, 340.0));
    pts.extend(arc(cx + 2.8 * k, cy + 0.8 * k, 2.4 * k, 300.0, 450.0));
    soft(&pts, 0.6, true)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- fixtures
        icon(
            "par",
            Stage,
            &["par", "par can", "can light", "fixture"],
            vec![
                bend(&[(-4.6, -3.6), (-4.6, -7.4), (0.6, -7.4), (0.6, -3.6)], 1.4),
                body(rrect(-9.0, -3.6, 12.6, 9.6, 2.2)),
                body(ell(4.6, 1.2, 2.6, 6.2)),
            ],
        ),
        icon("wash", Stage, &["wash", "led wash", "flood", "fixture"], {
            let mut parts = vec![body(ring(0.0, 0.0, 8.6))];
            parts.push(of_kind(ring(0.0, 0.0, 1.6), true, Kind::CutDot));
            for i in 0..6 {
                let (s, c) = (i as f32 * 60.0).to_radians().sin_cos();
                parts.push(of_kind(ring(4.6 * c, 4.6 * s, 1.6), true, Kind::CutDot));
            }
            parts
        }),
        icon(
            "beam",
            Stage,
            &["beam", "beam light", "sharpy", "feature"],
            vec![
                outline(ring(-6.0, 6.0, 2.8)),
                line(&[(-4.6, 3.0), (6.4, -8.0)]),
                line(&[(-3.0, 4.6), (8.0, -6.4)]),
            ],
        ),
        icon(
            "profile",
            Stage,
            &["profile", "ellipsoidal", "leko", "source four", "ers"],
            vec![
                line(&[(-5.0, -3.4), (-5.0, -7.0)]),
                line(&[(-1.6, -3.4), (-1.6, -7.0)]),
                body(rrect(-9.4, -3.4, 11.6, 7.4, 2.2)),
                body(rrect(2.8, -2.2, 6.6, 5.0, 1.4)),
                line(&[(-3.4, 4.0), (-3.4, 8.0)]),
                line(&[(-6.4, 8.0), (-0.4, 8.0)]),
            ],
        ),
        icon(
            "led-bar",
            Stage,
            &["led bar", "batten", "strip", "pixel bar"],
            {
                let mut parts = vec![
                    body(rrect(-9.4, -3.2, 18.8, 5.6, 1.6)),
                    line(&[(-6.0, 2.4), (-6.0, 6.0)]),
                    line(&[(6.0, 2.4), (6.0, 6.0)]),
                    line(&[(-8.0, 6.0), (-4.0, 6.0)]),
                    line(&[(4.0, 6.0), (8.0, 6.0)]),
                ];
                for i in 0..5 {
                    let x = -7.2 + 3.6 * i as f32;
                    parts.push(of_kind(
                        rrect(x - 1.1, -1.5, 2.2, 2.2, 0.6),
                        true,
                        Kind::CutDot,
                    ));
                }
                parts
            },
        ),
        icon(
            "blinder",
            Stage,
            &["blinder", "audience blinder", "molefay", "4-lite"],
            {
                let mut parts = vec![body(rrect(-8.8, -8.8, 17.6, 17.6, 2.8))];
                for (x, y) in [(-4.0, -4.0), (4.0, -4.0), (-4.0, 4.0), (4.0, 4.0)] {
                    parts.push(of_kind(ring(x, y, 2.6), true, Kind::CutBody));
                }
                parts
            },
        ),
        icon(
            "follow-spot",
            Stage,
            &["follow spot", "followspot", "operator", "super trouper"],
            {
                let tube = vec![
                    body(rrect(-6.4, -2.4, 13.6, 4.8, 1.8)),
                    line(&[(-6.4, 0.0), (-9.0, 0.0)]),
                ];
                let mut parts: Vec<Part> = all_turned(tube, -24.0)
                    .into_iter()
                    .map(|p| Part {
                        points: p.points.iter().map(|&(x, y)| (x + 0.6, y - 4.6)).collect(),
                        ..p
                    })
                    .collect();
                parts.extend([
                    line(&[(0.4, -2.4), (0.4, 5.4)]),
                    line(&[(0.4, 5.4), (-5.0, 9.0)]),
                    line(&[(0.4, 5.4), (5.8, 9.0)]),
                    line(&[(0.4, 5.4), (0.4, 9.0)]),
                ]);
                parts
            },
        ),
        icon(
            "pixel-tube",
            Stage,
            &["pixel tube", "led tube", "titan tube", "astera"],
            all_turned(
                vec![
                    outline(rrect(-11.0, -2.0, 22.0, 4.0, 2.0)),
                    fill(rrect(-5.6, -2.0, 5.2, 4.0, 0.6)),
                    fill(rrect(5.0, -2.0, 6.0, 4.0, 2.0)),
                ],
                -45.0,
            ),
        ),
        // ---- attributes
        icon(
            "pan-tilt",
            Stage,
            &["pan", "tilt", "position", "focus"],
            vec![
                // The X/Y position pad of a lighting desk: a square field, crosshair lines through
                // the beam's position dot.
                outline(rrect(-8.6, -8.6, 17.2, 17.2, 2.6)),
                line(&[(2.6, -8.6), (2.6, -4.6)]),
                line(&[(2.6, 0.2), (2.6, 8.6)]),
                line(&[(-8.6, -2.2), (-2.2, -2.2)]),
                line(&[(7.4, -2.2), (8.6, -2.2)]),
                outline(ring(2.6, -2.2, 2.4)),
            ],
        ),
        icon(
            "gobo",
            Stage,
            &["gobo", "pattern", "breakup", "gobo wheel"],
            vec![
                fill(ring(0.0, 0.0, 8.4)),
                clear(rrect(-3.8, -3.8, 3.0, 3.0, 0.6)),
                clear(rrect(0.8, -3.8, 3.0, 3.0, 0.6)),
                clear(rrect(-3.8, 0.8, 3.0, 3.0, 0.6)),
                clear(rrect(0.8, 0.8, 3.0, 3.0, 0.6)),
            ],
        ),
        icon(
            "prism",
            Stage,
            &["prism", "facets", "beam split"],
            vec![
                outline(soft(&[(-1.4, -7.0), (4.6, 5.6), (-7.4, 5.6)], 1.2, true)),
                line(&[(-9.6, 1.6), (-4.6, 0.6)]),
                line(&[(2.4, 0.0), (9.4, -4.4)]),
                line(&[(2.6, 1.0), (9.6, 1.0)]),
                line(&[(2.4, 2.0), (9.4, 6.4)]),
            ],
        ),
        icon(
            "frost",
            Stage,
            &["frost", "diffusion", "soften", "wash out"],
            {
                let mut parts = vec![body(ell(0.0, -7.0, 3.6, 1.8))];
                parts.extend(dotted(&[(-3.0, -4.6), (-8.6, 8.4)], 5, 0.75, false));
                parts.extend(dotted(&[(3.0, -4.6), (8.6, 8.4)], 5, 0.75, false));
                parts.extend(dotted(&[(-5.4, 8.4), (5.4, 8.4)], 4, 0.75, false));
                parts
            },
        ),
        icon(
            "framing",
            Stage,
            &["shutters", "blades", "framing", "shapers"],
            {
                let top = segment(8.4, 4.0, 270.0);
                let low = segment(8.4, 4.6, 135.0);
                let mut parts = vec![outline(ring(0.0, 0.0, 8.4))];
                parts.push(fill(soft(&top, 0.5, true)));
                parts.push(fill(soft(&low, 0.5, true)));
                parts
            },
        ),
        // ---- effects
        icon(
            "fog-machine",
            Stage,
            &["fog machine", "smoke", "fogger", "low fog"],
            vec![
                body(rrect(-9.2, 0.6, 11.4, 7.6, 2.0)),
                body(rrect(2.0, 2.8, 2.6, 3.2, 0.8)),
                outline(puff(4.8, -3.4, 0.85)),
            ],
        ),
        icon("co2-jet", Stage, &["co2", "cryo", "jet", "blast"], {
            // A jet on its base, its gas rising in wavy rows that widen as they climb.
            let row = |y: f32, half: f32| -> Part {
                of_kind(
                    (0..=16)
                        .map(|i| {
                            let t = i as f32 / 16.0;
                            (
                                -half + 2.0 * half * t,
                                y + 0.8 * (t * std::f32::consts::TAU * (half / 2.6)).sin(),
                            )
                        })
                        .collect(),
                    false,
                    Kind::Line,
                )
            };
            vec![
                body(rrect(-4.4, 6.2, 8.8, 2.8, 1.0)),
                body(rrect(-1.3, 3.0, 2.6, 3.2, 0.8)),
                row(-0.6, 2.6),
                row(-4.4, 5.2),
                row(-8.2, 7.8),
            ]
        }),
        icon(
            "confetti-cannon",
            Stage,
            &["confetti", "streamer", "cannon", "sfx"],
            {
                let mut parts = vec![
                    body(rrect(-2.2, 0.6, 4.4, 5.6, 1.0)),
                    body(rrect(-4.6, 6.2, 9.2, 2.8, 0.9)),
                ];
                for (x, y, deg) in [
                    (-6.4, -3.4, 20.0_f32),
                    (-2.8, -7.6, -15.0),
                    (2.6, -6.0, 30.0),
                    (6.4, -2.6, -20.0),
                ] {
                    let sq: Vec<Pt> = rrect(-1.0, -1.0, 2.0, 2.0, 0.4)
                        .into_iter()
                        .map(|(px, py)| {
                            let (s, c) = deg.to_radians().sin_cos();
                            (x + px * c - py * s, y + px * s + py * c)
                        })
                        .collect();
                    parts.push(fill(sq));
                }
                parts.push(line(&[(-8.4, -7.6), (-6.8, -9.0)]));
                parts.push(line(&[(0.4, -3.2), (0.4, -1.6)]));
                parts.push(line(&[(7.0, -8.6), (8.6, -7.4)]));
                parts
            },
        ),
        icon(
            "pyro",
            Stage,
            &["pyro", "sparkular", "cold spark", "gerb", "fountain"],
            {
                let mut parts = vec![body(rrect(-2.8, 5.0, 5.6, 4.0, 1.2))];
                for side in [-1.0_f32, 0.0, 1.0] {
                    let pts: Vec<Pt> = (0..5)
                        .map(|i| {
                            let t = (i + 1) as f32 / 5.0;
                            let x = side * 7.4 * t;
                            let y = 3.0 - 11.0 * t + (if side == 0.0 { 0.0 } else { 9.0 * t * t });
                            (x, y)
                        })
                        .collect();
                    for (x, y) in pts {
                        parts.push(dot(x, y.max(-9.0), 0.85));
                    }
                }
                parts
            },
        ),
        // ---- patching and playback
        icon(
            "dmx-universe",
            Stage,
            &["dmx", "universe", "art-net", "sacn", "output"],
            {
                let mut parts = vec![body(rrect(-9.6, -5.0, 19.2, 10.0, 2.6))];
                for (ch, x) in [('D', -7.2), ('M', -2.0), ('X', 3.2)] {
                    parts.extend(glyph(ch, x, -2.4, 4.0, 4.8).into_iter().map(cut));
                }
                parts
            },
        ),
        icon(
            "patch",
            Stage,
            &["patch", "patching", "fixture schedule", "assign"],
            {
                let mut parts = Vec::new();
                for y in [-5.0, 5.0] {
                    for x in [-6.4, 0.0, 6.4] {
                        parts.push(outline(ring(x, y, 1.9)));
                    }
                }
                parts.push(quad((-6.4, -3.1), (-2.4, 4.6), (4.5, 5.0), 0.0, 1.0));
                parts
            },
        ),
        icon(
            "address",
            Stage,
            &["address", "dmx address", "dip switch", "start channel"],
            {
                let mut parts = vec![body(rrect(-9.6, -5.8, 19.2, 11.6, 2.4))];
                for (i, up) in [true, false, true, true, false].into_iter().enumerate() {
                    let x = -6.4 + 3.2 * i as f32;
                    parts.push(of_kind(
                        rrect(x - 1.0, -3.4, 2.0, 6.8, 0.8),
                        true,
                        Kind::Cut,
                    ));
                    let y = if up { -3.4 } else { 0.8 };
                    parts.push(of_kind(
                        rrect(x - 1.0, y, 2.0, 2.6, 0.6),
                        true,
                        Kind::CutDot,
                    ));
                }
                parts
            },
        ),
        icon(
            "cue",
            Stage,
            &["cue", "q", "record cue", "look"],
            vec![
                outline(ring(-0.8, -0.8, 7.2)),
                line(&[(2.6, 2.6), (8.6, 8.6)]),
            ],
        ),
        icon(
            "cue-list",
            Stage,
            &["cue list", "cue stack", "sequence", "chaser"],
            vec![
                outline(ring(-5.4, -5.6, 3.2)),
                line(&[(-3.8, -4.0), (-1.6, -1.8)]),
                line(&[(0.4, -5.6), (8.6, -5.6)]),
                line(&[(-3.0, 1.4), (8.6, 1.4)]),
                line(&[(-0.6, 6.8), (8.6, 6.8)]),
            ],
        ),
        icon(
            "go",
            Stage,
            &["go", "fire", "next cue", "advance"],
            vec![
                of_kind(arc(-4.6, 0.0, 4.4, 325.0, 35.0), false, Kind::Line),
                bend(&[(-1.0, 2.5), (-1.0, 0.4), (-3.4, 0.4)], 0.6),
                outline(ring(4.8, 0.0, 4.4)),
            ],
        ),
        icon(
            "fader-bank",
            Stage,
            &["faders", "executors", "playbacks", "fader page"],
            {
                let mut parts = Vec::new();
                for (x, cap) in [(-6.6, -2.0), (-2.2, -5.4), (2.2, 0.4), (6.6, -4.0)] {
                    parts.push(line(&[(x, -8.6), (x, 3.6)]));
                    parts.push(clear(rrect(x - 2.2, cap - 1.9, 4.4, 3.8, 1.0)));
                    parts.push(fill(rrect(x - 1.5, cap - 1.2, 3.0, 2.4, 0.8)));
                    parts.push(outline(ring(x, 7.4, 1.4)));
                }
                parts
            },
        ),
        icon(
            "fx-engine",
            Stage,
            &["effects", "phaser", "shapes", "efx", "chase"],
            {
                let f = |x: f32| -5.0 * (x * std::f32::consts::PI / 9.0).sin();
                let mut parts = vec![of_kind(
                    (0..=36)
                        .map(|i| {
                            let x = -9.0 + 0.5 * i as f32;
                            (x, f(x))
                        })
                        .collect(),
                    false,
                    Kind::Line,
                )];
                for x in [-6.75, -2.25, 2.25, 6.75] {
                    parts.push(clear(ring(x, f(x), 2.4)));
                    parts.push(dot(x, f(x), 1.7));
                }
                parts
            },
        ),
        icon(
            "fixture-group",
            Stage,
            &["fixture group", "group pool", "selection"],
            {
                let mut parts = dashed(&rrect(-9.0, -6.6, 18.0, 13.2, 2.6), 12, 0.5);
                for x in [-4.6, 0.0, 4.6] {
                    parts.push(outline(ring(x, -1.6, 1.8)));
                    parts.push(line(&[(x, 1.4), (x, 3.6)]));
                }
                parts
            },
        ),
        icon(
            "pixel-map",
            Stage,
            &["pixel map", "matrix", "rgb matrix", "bitmap"],
            {
                let mut parts = Vec::new();
                let at = [-6.3, -2.1, 2.1, 6.3];
                for (j, &y) in at.iter().enumerate() {
                    for (i, &x) in at.iter().enumerate() {
                        let on = i as i32 - j as i32 == 0 || i as i32 - j as i32 == 1;
                        parts.push(dot(x, y, if on { 1.7 } else { 0.75 }));
                    }
                }
                parts
            },
        ),
    ]
}
