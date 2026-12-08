//! Video and motion editing (world 7), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Clips are rounded blocks like the kit's `timeline`; film frames are blocks with a
//! strip edge cut down each side; keyframes are the kit's `keyframe` diamond.

use super::{all_turned, arrow_to, clear, dashed, dotted, double_arrow, icon, quad};
use crate::icon::Group::Video;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, line, outline, placed, ring, rrect, soft,
};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

/// A clip block.
fn clip(x: f32, y: f32, w: f32, h: f32) -> Part {
    body(rrect(x, y, w, h, (h / 2.8).min(1.7)))
}

/// A film frame: a block with a strip edge cut down each side.
fn frame(x: f32, y: f32, w: f32, h: f32) -> Vec<Part> {
    let e = (w * 0.2).min(2.2);
    vec![
        body(rrect(x, y, w, h, 2.0)),
        cut(line(&[(x + e, y), (x + e, y + h)])),
        cut(line(&[(x + w - e, y), (x + w - e, y + h)])),
    ]
}

/// A chevron with arms `size` back and to each side.
fn chevron(tip: Pt, dir: Pt, size: f32) -> Part {
    let (bx, by) = (-dir.0 * size, -dir.1 * size);
    let (px, py) = (-dir.1 * size, dir.0 * size);
    bend(
        &[
            (tip.0 + bx + px, tip.1 + by + py),
            tip,
            (tip.0 + bx - px, tip.1 + by - py),
        ],
        1.0,
    )
}

/// The kit's `keyframe` diamond, centred at `cx`, `cy` with half-width `r`.
fn diamond(cx: f32, cy: f32, r: f32) -> Part {
    body(soft(
        &[(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)],
        r * 0.24,
        true,
    ))
}

/// A wavy line, as audio inside a block.
fn wave_line(x0: f32, x1: f32, y: f32, amp: f32) -> Vec<Pt> {
    (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            (
                x0 + (x1 - x0) * t,
                y + amp * (t * std::f32::consts::TAU * 2.0).sin(),
            )
        })
        .collect()
}

/// A curve from bottom left to top right through `f`, with a dot at each end.
fn easing(f: impl Fn(f32) -> f32) -> Vec<Part> {
    let pts: Vec<Pt> = (0..=30)
        .map(|i| {
            let t = i as f32 / 30.0;
            (-6.8 + 13.6 * t, 6.8 - 13.6 * f(t))
        })
        .collect();
    vec![
        of_kind(pts, false, Kind::Line),
        dot(-6.8, 6.8, 1.9),
        dot(6.8, -6.8, 1.9),
    ]
}

/// A head-and-shoulders outline.
fn person(cx: f32, top: f32, k: f32) -> Vec<Part> {
    vec![
        outline(ring(cx, top + 3.4 * k, 3.4 * k)),
        of_kind(
            arc(cx, top + 16.2 * k, 7.6 * k, 200.0, 340.0),
            false,
            Kind::Line,
        ),
    ]
}

/// A small spiral, for the pick whip.
fn spiral(cx: f32, cy: f32, r: f32) -> Vec<Pt> {
    (0..=40)
        .map(|i| {
            let t = i as f32 / 40.0;
            let a = (t * 540.0).to_radians();
            let rr = r * (0.2 + 0.8 * t);
            (cx + rr * a.cos(), cy + rr * a.sin())
        })
        .collect()
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- edit tools
        icon("razor", Video, &["blade", "cut", "split", "add edit"], {
            // A razor blade at an angle: its long slot, notches at both ends, the cut edge below.
            let blade = vec![
                body(rrect(-9.0, -4.6, 18.0, 9.2, 2.0)),
                of_kind(rrect(-4.8, -1.1, 9.6, 2.2, 1.1), true, Kind::CutBody),
                of_kind(ring(-9.0, 0.0, 1.6), true, Kind::Clear),
                of_kind(ring(9.0, 0.0, 1.6), true, Kind::Clear),
            ];
            all_turned(blade, -35.0)
        }),
        icon("ripple-edit", Video, &["ripple", "trim", "shift"], {
            let mut parts = vec![
                bend(&[(-9.2, -6.6), (-7.4, -6.6), (-7.4, 2.6), (-9.2, 2.6)], 0.8),
                clip(-4.8, -6.6, 5.4, 9.2),
                clip(3.2, -6.6, 5.8, 9.2),
            ];
            parts.extend(arrow_to((-4.8, 7.0), (8.6, 7.0), 2.6));
            parts
        }),
        icon("roll-edit", Video, &["roll", "edit point"], {
            let mut parts = vec![
                clip(-9.2, -6.6, 6.4, 9.2),
                clip(2.8, -6.6, 6.4, 9.2),
                line(&[(0.0, -8.6), (0.0, 4.4)]),
            ];
            parts.extend(double_arrow((-5.6, 7.2), (5.6, 7.2), 2.6));
            parts
        }),
        icon("slip", Video, &["slip", "source offset"], {
            let mut parts = dashed(&rrect(-9.0, -4.8, 18.0, 9.6, 1.8), 12, 0.5);
            parts.push(clip(-4.4, -3.2, 8.8, 6.4));
            parts.extend(
                double_arrow((-2.6, 0.0), (2.6, 0.0), 1.6)
                    .into_iter()
                    .map(cut),
            );
            parts
        }),
        icon("slide", Video, &["slide", "move clip"], {
            let mut parts = vec![
                clip(-9.0, 0.6, 4.8, 6.4),
                clip(-3.0, 0.6, 6.0, 6.4),
                clip(4.2, 0.6, 4.8, 6.4),
            ];
            parts.extend(double_arrow((-4.6, -5.0), (4.6, -5.0), 2.6));
            parts
        }),
        icon(
            "rate-stretch",
            Video,
            &["stretch", "retime", "fit to fill"],
            {
                let mut parts = vec![clip(-4.0, -3.4, 8.0, 6.8)];
                parts.extend(arrow_to((-5.4, 0.0), (-9.0, 0.0), 2.4));
                parts.extend(arrow_to((5.4, 0.0), (9.0, 0.0), 2.4));
                parts
            },
        ),
        icon("trim-start", Video, &["trim", "head", "in edge"], {
            let mut parts = vec![bend(
                &[(-3.4, -7.6), (-6.8, -7.6), (-6.8, 7.6), (-3.4, 7.6)],
                1.2,
            )];
            parts.extend(arrow_to((-3.0, 0.0), (7.0, 0.0), 3.2));
            parts
        }),
        icon("trim-end", Video, &["trim", "tail", "out edge"], {
            let mut parts = vec![bend(
                &[(3.4, -7.6), (6.8, -7.6), (6.8, 7.6), (3.4, 7.6)],
                1.2,
            )];
            parts.extend(arrow_to((3.0, 0.0), (-7.0, 0.0), 3.2));
            parts
        }),
        icon(
            "mark-in",
            Video,
            &["in point", "mark", "i"],
            vec![
                line(&[(-4.4, -8.4), (-4.4, 8.6)]),
                body(soft(&[(-4.4, -8.4), (5.4, -4.8), (-4.4, -1.2)], 1.2, true)),
            ],
        ),
        icon(
            "mark-out",
            Video,
            &["out point", "mark", "o"],
            vec![
                line(&[(4.4, -8.4), (4.4, 8.6)]),
                body(soft(&[(4.4, -8.4), (-5.4, -4.8), (4.4, -1.2)], 1.2, true)),
            ],
        ),
        icon(
            "timeline-marker",
            Video,
            &["marker", "locator", "cue", "note"],
            vec![body(soft(
                &[
                    (-6.4, -8.0),
                    (6.4, -8.0),
                    (6.4, 2.4),
                    (0.0, 8.6),
                    (-6.4, 2.4),
                ],
                2.0,
                true,
            ))],
        ),
        icon(
            "playhead",
            Video,
            &["playhead", "current time", "cti"],
            vec![
                body(soft(
                    &[
                        (-4.8, -9.0),
                        (4.8, -9.0),
                        (4.8, -4.6),
                        (0.0, -0.4),
                        (-4.8, -4.6),
                    ],
                    1.4,
                    true,
                )),
                line(&[(0.0, -0.6), (0.0, 9.0)]),
            ],
        ),
        icon("edit-insert", Video, &["insert", "splice in"], {
            // The new clip (filled) dropped into the row, the clip after it pushed right.
            let mut parts = vec![
                outline(rrect(-9.0, 1.6, 5.2, 6.4, 1.7)),
                fill(rrect(-2.6, 1.6, 5.2, 6.4, 1.7)),
                outline(rrect(4.4, 1.6, 4.6, 6.4, 1.7)),
                chevron((0.0, -3.0), (0.0, 1.0), 2.6),
            ];
            parts.extend(arrow_to((4.2, -3.6), (8.8, -3.6), 2.0));
            parts
        }),
        icon(
            "edit-overwrite",
            Video,
            &["overwrite", "replace"],
            vec![
                // The new clip (filled) laid over the join of two clips, covering part of each.
                outline(rrect(-9.0, 1.6, 9.0, 6.4, 1.7)),
                outline(rrect(0.0, 1.6, 9.0, 6.4, 1.7)),
                clear(rrect(-4.8, 0.2, 9.6, 9.2, 2.4)),
                fill(rrect(-3.4, 1.6, 6.8, 6.4, 1.7)),
                chevron((0.0, -3.0), (0.0, 1.0), 2.6),
            ],
        ),
        icon("ripple-delete", Video, &["close gap", "delete gap"], {
            let mut parts = vec![clip(-9.0, -1.4, 5.0, 6.8), clip(4.0, -1.4, 5.0, 6.8)];
            parts.extend(dashed(&rrect(-2.6, -1.4, 5.2, 6.8, 1.6), 6, 0.5));
            parts.extend(arrow_to((-8.6, -6.4), (-2.4, -6.4), 2.4));
            parts.extend(arrow_to((8.6, -6.4), (2.4, -6.4), 2.4));
            parts
        }),
        // ---- media
        icon("film", Video, &["film", "clip", "footage", "movie"], {
            let mut parts = vec![
                body(rrect(-6.8, -9.0, 13.6, 18.0, 2.2)),
                cut(line(&[(-3.0, -9.0), (-3.0, 9.0)])),
                cut(line(&[(3.0, -9.0), (3.0, 9.0)])),
            ];
            for y in [-6.0, -2.0, 2.0, 6.0] {
                for x in [-4.9, 4.9] {
                    parts.push(of_kind(
                        rrect(x - 0.8, y - 0.8, 1.6, 1.6, 0.5),
                        true,
                        Kind::CutDot,
                    ));
                }
            }
            parts
        }),
        icon(
            "clapperboard",
            Video,
            &["slate", "clapper", "scene", "take"],
            {
                let (sn, cs) = (-10.0_f32).to_radians().sin_cos();
                let top: Vec<Pt> = rrect(0.0, -4.4, 16.4, 4.0, 1.2)
                    .into_iter()
                    .map(|(x, y)| (x * cs - y * sn - 8.6, x * sn + y * cs - 1.6))
                    .collect();
                let stripe = |u: f32| -> Vec<Pt> {
                    [(u, -4.4), (u - 2.4, 0.0)]
                        .into_iter()
                        .map(|(x, y)| (x * cs - y * sn - 8.6, x * sn + y * cs - 1.6))
                        .collect()
                };
                vec![
                    body(rrect(-8.6, -1.2, 17.2, 9.8, 2.2)),
                    body(top),
                    cut(line(&stripe(6.4))),
                    cut(line(&stripe(11.4))),
                    cut(line(&stripe(16.0))),
                ]
            },
        ),
        icon(
            "clip-compound",
            Video,
            &["compound", "nest", "precompose"],
            vec![
                body(rrect(-9.0, -6.6, 18.0, 13.2, 2.4)),
                of_kind(rrect(-6.0, -3.6, 9.0, 3.0, 1.0), true, Kind::CutBody),
                of_kind(rrect(-3.0, 0.8, 9.0, 3.0, 1.0), true, Kind::CutBody),
            ],
        ),
        icon(
            "clips-linked",
            Video,
            &["link", "linked selection", "a/v"],
            vec![
                clip(-3.6, -8.4, 12.6, 6.6),
                clip(-3.6, 1.8, 12.6, 6.6),
                of_kind(wave_line(-1.4, 6.8, 5.1, 1.0), false, Kind::Cut),
                outline(rrect(-9.2, -5.4, 3.6, 6.6, 1.8)),
                outline(rrect(-9.2, -1.2, 3.6, 6.6, 1.8)),
            ],
        ),
        icon(
            "multicam",
            Video,
            &["multicam", "angle", "cameras"],
            vec![
                body(rrect(-9.0, -7.6, 8.2, 6.8, 1.8)),
                of_kind(
                    soft(&[(-6.2, -6.0), (-2.8, -4.2), (-6.2, -2.4)], 0.6, true),
                    true,
                    Kind::CutBody,
                ),
                body(rrect(0.8, -7.6, 8.2, 6.8, 1.8)),
                body(rrect(-9.0, 0.8, 8.2, 6.8, 1.8)),
                body(rrect(0.8, 0.8, 8.2, 6.8, 1.8)),
            ],
        ),
        icon("proxy", Video, &["proxy", "optimized media", "low res"], {
            let mut parts = vec![
                body(rrect(-9.0, -7.4, 18.0, 14.8, 2.6)),
                of_kind(rrect(1.4, 0.4, 5.4, 4.2, 1.0), true, Kind::CutBody),
            ];
            parts.extend(
                arrow_to((-5.4, -3.6), (-0.4, 1.0), 2.0)
                    .into_iter()
                    .map(cut),
            );
            parts
        }),
        icon(
            "track-video",
            Video,
            &["video track", "v1", "lane"],
            vec![
                body(rrect(-9.4, -4.6, 18.8, 9.2, 2.2)),
                cut(line(&[(-4.7, -4.6), (-4.7, 4.6)])),
                cut(line(&[(0.0, -4.6), (0.0, 4.6)])),
                cut(line(&[(4.7, -4.6), (4.7, 4.6)])),
            ],
        ),
        icon("freeze-frame", Video, &["freeze", "hold frame", "still"], {
            let mut parts = frame(-9.0, -7.4, 18.0, 14.8);
            parts.push(of_kind(
                rrect(-3.8, -3.6, 2.2, 7.2, 0.9),
                true,
                Kind::CutBody,
            ));
            parts.push(of_kind(
                rrect(1.6, -3.6, 2.2, 7.2, 0.9),
                true,
                Kind::CutBody,
            ));
            parts
        }),
        icon(
            "frame-prev",
            Video,
            &["step back", "previous frame", "jog"],
            {
                let mut parts = frame(-0.8, -6.4, 9.8, 12.8);
                parts.push(chevron((-8.6, 0.0), (-1.0, 0.0), 4.4));
                parts
            },
        ),
        icon(
            "frame-next",
            Video,
            &["step forward", "next frame", "jog"],
            {
                let mut parts = frame(-9.0, -6.4, 9.8, 12.8);
                parts.push(chevron((8.6, 0.0), (1.0, 0.0), 4.4));
                parts
            },
        ),
        // ---- transitions and speed
        icon(
            "transition",
            Video,
            &["transition", "wipe", "effect"],
            vec![
                // Two clips meeting, a bow tie over the join.
                clip(-9.0, 1.4, 8.6, 6.2),
                clip(0.4, 1.4, 8.6, 6.2),
                fill(soft(&[(-5.2, -8.8), (-0.6, -5.6), (-5.2, -2.4)], 0.8, true)),
                fill(soft(&[(5.2, -8.8), (0.6, -5.6), (5.2, -2.4)], 0.8, true)),
            ],
        ),
        icon(
            "dissolve",
            Video,
            &["cross dissolve", "fade", "mix"],
            {
                let fade = |sign: f32| {
                    cut(of_kind(
                        (0..=20)
                            .map(|i| {
                                let t = i as f32 / 20.0;
                                (-6.8 + 13.6 * t, sign * 4.0 * (std::f32::consts::PI * t).cos())
                            })
                            .collect(),
                        false,
                        Kind::Line,
                    ))
                };
                vec![
                    body(rrect(-9.2, -6.6, 18.4, 13.2, 2.6)),
                    fade(-1.0),
                    fade(1.0),
                ]
            },
        ),
        icon(
            "retime",
            Video,
            &["speed", "duration", "retime"],
            vec![
                body(ring(-1.8, -1.8, 7.0)),
                cut(bend(&[(-1.8, -5.6), (-1.8, -1.8), (0.8, -0.2)], 0.6)),
                clear(rrect(1.6, 2.4, 8.4, 7.2, 2.0)),
                chevron((5.6, 6.0), (1.0, 0.0), 2.6),
                chevron((9.0, 6.0), (1.0, 0.0), 2.6),
            ],
        ),
        icon(
            "speed-ramp",
            Video,
            &["ramp", "time remap", "slow motion"],
            vec![
                body(rrect(-9.0, -6.4, 18.0, 12.8, 2.4)),
                cut(bend(
                    &[(-6.4, 3.0), (-1.8, 3.0), (1.8, -3.0), (6.4, -3.0)],
                    1.6,
                )),
            ],
        ),
        // ---- easing
        icon(
            "ease-linear",
            Video,
            &["linear", "interpolation"],
            easing(|t| t),
        ),
        icon(
            "ease-in",
            Video,
            &["ease in", "slow start"],
            easing(|t| t * t * t),
        ),
        icon(
            "ease-out",
            Video,
            &["ease out", "slow end"],
            easing(|t| 1.0 - (1.0 - t).powi(3)),
        ),
        icon(
            "ease-in-out",
            Video,
            &["ease in out", "smooth", "easy ease"],
            easing(|t| t * t * (3.0 - 2.0 * t)),
        ),
        icon(
            "ease-hold",
            Video,
            &["hold", "step", "constant"],
            vec![
                bend(&[(-6.8, 6.8), (0.0, 6.8), (0.0, -6.8), (6.8, -6.8)], 1.2),
                dot(-6.8, 6.8, 1.9),
                dot(6.8, -6.8, 1.9),
            ],
        ),
        icon(
            "graph-editor",
            Video,
            &["graph editor", "curves", "value graph"],
            vec![
                bend(&[(-8.6, -8.6), (-8.6, 8.6), (8.6, 8.6)], 1.4),
                quad((-6.0, 5.6), (0.4, -11.6), (7.0, 5.6), 0.0, 1.0),
                line(&[(-3.4, -3.0), (4.2, -3.0)]),
                dot(-3.6, -3.0, 1.3),
                dot(4.4, -3.0, 1.3),
            ],
        ),
        // ---- keyframes and motion
        icon(
            "keyframe-prev",
            Video,
            &["previous keyframe"],
            vec![
                chevron((-8.6, 0.0), (-1.0, 0.0), 4.4),
                diamond(3.2, 0.0, 5.8),
            ],
        ),
        icon(
            "keyframe-next",
            Video,
            &["next keyframe"],
            vec![
                diamond(-3.2, 0.0, 5.8),
                chevron((8.6, 0.0), (1.0, 0.0), 4.4),
            ],
        ),
        icon(
            "motion-path",
            Video,
            &["path", "animation path", "trajectory"],
            {
                let path: Vec<Pt> = (0..=24)
                    .map(|i| {
                        let t = i as f32 / 24.0;
                        let u = 1.0 - t;
                        let (a, b, c, d) = ((-5.4, 5.4), (4.0, 6.0), (-4.0, -6.0), (5.4, -5.4));
                        (
                            u * u * u * a.0
                                + 3.0 * u * u * t * b.0
                                + 3.0 * u * t * t * c.0
                                + t * t * t * d.0,
                            u * u * u * a.1
                                + 3.0 * u * u * t * b.1
                                + 3.0 * u * t * t * c.1
                                + t * t * t * d.1,
                        )
                    })
                    .collect();
                let mut parts = dotted(&path[3..22], 6, 0.75, false);
                parts.push(outline(ring(-6.6, 6.6, 2.2)));
                parts.push(outline(rrect(4.4, -8.8, 4.4, 4.4, 1.0)));
                parts
            },
        ),
        icon("onion-skin", Video, &["onion skin", "ghost frames"], {
            let mut parts = dashed(&ring(-4.0, 0.0, 5.0), 8, 0.5);
            parts.extend(dashed(&ring(0.0, 0.0, 5.0), 8, 0.5));
            parts.push(clear(ring(4.0, 0.0, 5.6)));
            parts.push(outline(ring(4.0, 0.0, 5.0)));
            parts
        }),
        icon(
            "anchor-point",
            Video,
            &["anchor point", "pivot", "origin"],
            vec![
                outline(ring(0.0, 0.0, 4.6)),
                line(&[(-9.0, 0.0), (-2.0, 0.0)]),
                line(&[(2.0, 0.0), (9.0, 0.0)]),
                line(&[(0.0, -9.0), (0.0, -2.0)]),
                line(&[(0.0, 2.0), (0.0, 9.0)]),
            ],
        ),
        icon("tracker", Video, &["track", "tracking", "follow"], {
            let (cx, cy, h) = (3.0, -3.0, 5.2);
            let mut parts = Vec::new();
            for (sx, sy) in [(1.0_f32, 1.0_f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                parts.push(bend(
                    &[
                        (cx + h * sx, cy + 2.2 * sy),
                        (cx + h * sx, cy + h * sy),
                        (cx + 2.2 * sx, cy + h * sy),
                    ],
                    1.0,
                ));
            }
            parts.push(dot(cx, cy, 1.5));
            parts.extend(dotted(&[(-3.4, 3.4), (-8.6, 8.6)], 3, 0.75, false));
            parts
        }),
        icon("stabilize", Video, &["stabilize", "steady", "shake"], {
            let wob = |x: f32| -> Vec<Pt> {
                (0..=16)
                    .map(|i| {
                        let t = i as f32 / 16.0;
                        (
                            x + 0.9 * (t * std::f32::consts::TAU * 2.0).sin(),
                            -6.0 + 12.0 * t,
                        )
                    })
                    .collect()
            };
            vec![
                of_kind(wob(-8.4), false, Kind::Line),
                of_kind(wob(-5.4), false, Kind::Line),
                body(rrect(-2.4, -7.0, 11.4, 14.0, 2.4)),
                cut(line(&[(0.6, 0.0), (6.0, 0.0)])),
            ]
        }),
        icon(
            "motion-blur",
            Video,
            &["motion blur", "speed lines"],
            vec![
                body(ring(3.6, 0.0, 5.2)),
                line(&[(-9.0, -3.6), (-3.4, -3.6)]),
                line(&[(-9.4, 0.0), (-3.0, 0.0)]),
                line(&[(-9.0, 3.6), (-3.4, 3.6)]),
            ],
        ),
        // ---- keying, scopes, viewers
        icon(
            "chroma-key",
            Video,
            &["chroma key", "green screen", "keyer"],
            {
                let mut parts = vec![outline(rrect(-9.0, -8.0, 18.0, 16.0, 2.4))];
                for (x, y) in [(3.0, -5.4), (5.4, -3.0)] {
                    parts.push(fill(rrect(x, y, 2.4, 2.4, 0.4)));
                }
                parts.push(clear(ring(-1.6, -0.6, 4.6)));
                parts.push(body(ring(-1.6, -0.6, 3.2)));
                parts.push(clear(rrect(-9.6, 3.4, 16.0, 5.6, 2.6)));
                parts.push(body(soft(
                    &[
                        (-8.2, 8.6),
                        (-7.4, 5.0),
                        (-3.8, 3.4),
                        (0.6, 3.4),
                        (4.2, 5.0),
                        (5.0, 8.6),
                    ],
                    1.6,
                    true,
                )));
                parts
            },
        ),
        icon(
            "scopes",
            Video,
            &["scopes", "waveform monitor", "levels"],
            {
                let noisy: Vec<Pt> = [0.0, 1.4, -1.0, 2.0, -0.6, 0.8, -1.8, 1.2, -0.4, 1.6, -1.2]
                    .iter()
                    .enumerate()
                    .map(|(i, &v)| (-6.0 + 1.2 * i as f32, v * 0.8))
                    .collect();
                vec![
                    body(rrect(-9.0, -7.4, 18.0, 14.8, 2.4)),
                    cut(bend(&noisy, 0.55)),
                    cut(line(&[(-6.0, -4.2), (6.0, -4.2)])),
                    cut(line(&[(-6.0, 4.2), (6.0, 4.2)])),
                ]
            },
        ),
        icon(
            "safe-area",
            Video,
            &["safe margins", "title safe", "overlay"],
            {
                let mut parts = vec![body(rrect(-9.0, -7.4, 18.0, 14.8, 2.6))];
                parts.extend(
                    dashed(&rrect(-5.6, -4.2, 11.2, 8.4, 1.4), 10, 0.5)
                        .into_iter()
                        .map(cut),
                );
                parts.push(cut(line(&[(-1.4, 0.0), (1.4, 0.0)])));
                parts.push(cut(line(&[(0.0, -1.4), (0.0, 1.4)])));
                parts
            },
        ),
        icon(
            "reframe",
            Video,
            &["reframe", "aspect", "vertical video"],
            vec![
                outline(rrect(-9.0, -6.4, 18.0, 12.8, 2.4)),
                outline(rrect(-2.8, -6.4, 5.6, 12.8, 1.6)),
                dot(0.0, 0.0, 1.3),
                chevron((-7.0, 0.0), (-1.0, 0.0), 2.0),
                chevron((7.0, 0.0), (1.0, 0.0), 2.0),
            ],
        ),
        icon(
            "render",
            Video,
            &["render", "deliver", "encode"],
            vec![
                // A film frame playing out, and the render's progress bar along its foot.
                outline(rrect(-9.0, -7.4, 18.0, 14.8, 2.6)),
                line(&[(-6.6, -7.4), (-6.6, 7.4)]),
                line(&[(6.6, -7.4), (6.6, 7.4)]),
                outline(soft(&[(-1.8, -4.6), (2.8, -2.0), (-1.8, 0.6)], 0.8, true)),
                fill(rrect(-4.2, 3.0, 5.4, 2.0, 1.0)),
                line(&[(1.6, 4.0), (4.0, 4.0)]),
            ],
        ),
        icon(
            "render-queue",
            Video,
            &["queue", "jobs", "batch"],
            vec![
                body(soft(&[(-8.6, -8.6), (-3.8, -6.0), (-8.6, -3.4)], 0.9, true)),
                line(&[(-0.6, -6.0), (8.6, -6.0)]),
                line(&[(-8.6, 0.6), (8.6, 0.6)]),
                line(&[(-8.6, 6.6), (8.6, 6.6)]),
            ],
        ),
        icon("transcript", Video, &["transcript", "speech to text"], {
            let mut parts = vec![body(rrect(-7.4, -8.8, 14.8, 17.6, 2.4))];
            for (x, h) in [(-4.0, 1.0), (-2.0, 2.4), (0.0, 1.4), (2.0, 2.8), (4.0, 1.2)] {
                parts.push(cut(line(&[(x, -4.6 - h), (x, -4.6 + h)])));
            }
            parts.push(cut(line(&[(-4.0, 1.6), (4.0, 1.6)])));
            parts.push(cut(line(&[(-4.0, 5.0), (1.6, 5.0)])));
            parts
        }),
        icon(
            "title",
            Video,
            &["title", "text", "graphics"],
            vec![
                body(rrect(-9.0, -7.4, 18.0, 14.8, 2.6)),
                cut(line(&[(-4.4, -3.6), (4.4, -3.6)])),
                cut(line(&[(0.0, -3.6), (0.0, 4.4)])),
            ],
        ),
        icon(
            "fx",
            Video,
            &["fx", "effects", "filter"],
            vec![
                quad((2.0, -7.6), (-1.8, -9.6), (-2.4, -2.6), 0.0, 1.0),
                line(&[(-2.4, -2.6), (-3.8, 8.2)]),
                line(&[(-5.8, -1.6), (0.6, -1.6)]),
                line(&[(2.0, -1.4), (7.4, 8.0)]),
                line(&[(8.6, -1.4), (0.8, 8.0)]),
            ],
        ),
        icon(
            "null-object",
            Video,
            &["null", "empty", "controller"],
            vec![
                outline(rrect(-6.4, -6.4, 15.0, 15.0, 1.8)),
                clear(rrect(-9.4, -9.4, 6.0, 6.0, 1.6)),
                outline(rrect(-8.6, -8.6, 4.4, 4.4, 1.0)),
            ],
        ),
        icon(
            "pick-whip",
            Video,
            &["parent", "pick whip", "link layer"],
            vec![
                of_kind(spiral(-5.4, 5.4, 3.4), false, Kind::Line),
                line(&[(-5.4, 5.4), (4.4, -4.4)]),
                outline(rrect(4.0, -8.8, 4.8, 4.8, 1.0)),
            ],
        ),
        icon(
            "roto-brush",
            Video,
            &["roto", "rotoscope", "magic mask", "isolate subject"],
            {
                let mut parts = person(-2.4, -8.0, 1.0);
                let brush = vec![
                    body(rrect(-1.2, -6.8, 2.4, 6.4, 1.0)),
                    body(soft(
                        &[
                            (-2.0, -0.2),
                            (2.0, -0.2),
                            (1.4, 3.2),
                            (0.0, 5.4),
                            (-1.4, 3.2),
                        ],
                        0.8,
                        true,
                    )),
                ];
                parts.push(clear(ring(5.2, 4.6, 5.0)));
                parts.extend(placed(all_turned(brush, 45.0), 1.0, 5.2, 4.2));
                parts
            },
        ),
        icon(
            "timecode",
            Video,
            &["timecode", "tc", "smpte", "time"],
            vec![
                body(rrect(-9.6, -5.6, 19.2, 11.2, 2.8)),
                of_kind(rrect(-6.6, -2.8, 4.0, 5.6, 1.4), true, Kind::Cut),
                of_kind(ring(0.0, -1.6, 0.9), true, Kind::CutDot),
                of_kind(ring(0.0, 1.6, 0.9), true, Kind::CutDot),
                of_kind(rrect(2.6, -2.8, 4.0, 5.6, 1.4), true, Kind::Cut),
            ],
        ),
        icon("lift", Video, &["lift", "remove leave gap"], {
            let mut parts = vec![
                clip(-9.0, 2.6, 5.2, 5.6),
                clip(3.8, 2.6, 5.2, 5.6),
                clip(-2.6, -8.4, 5.2, 5.6),
            ];
            parts.extend(dashed(&rrect(-2.6, 2.6, 5.2, 5.6, 1.6), 6, 0.5));
            parts
        }),
        icon(
            "match-frame",
            Video,
            &["match frame", "reveal source", "find source"],
            {
                // Two frames holding the same picture.
                let mut parts = vec![clip(-9.4, -6.6, 7.8, 13.2), clip(1.6, -6.6, 7.8, 13.2)];
                for x in [-5.5, 5.5] {
                    parts.push(of_kind(
                        soft(
                            &[(x - 1.6, -2.6), (x + 2.2, 0.0), (x - 1.6, 2.6)],
                            0.7,
                            true,
                        ),
                        true,
                        Kind::CutBody,
                    ));
                }
                parts
            },
        ),
        icon(
            "lower-third",
            Video,
            &["lower third", "name title", "caption bar"],
            vec![
                body(rrect(-9.4, -7.0, 18.8, 14.0, 2.4)),
                of_kind(rrect(-6.6, 0.4, 8.6, 2.8, 1.0), true, Kind::CutBody),
                cut(line(&[(-6.6, 4.8), (-1.6, 4.8)])),
            ],
        ),
        icon(
            "edit-j-cut",
            Video,
            &["j cut", "split edit", "audio leads"],
            vec![
                clip(-2.6, -7.6, 11.6, 6.4),
                clip(-9.0, 1.2, 18.0, 6.4),
                of_kind(wave_line(-6.6, 6.6, 4.4, 1.0), false, Kind::Cut),
            ],
        ),
        icon(
            "edit-l-cut",
            Video,
            &["l cut", "split edit", "audio trails"],
            vec![
                clip(-9.0, -7.6, 11.6, 6.4),
                clip(-9.0, 1.2, 18.0, 6.4),
                of_kind(wave_line(-6.6, 6.6, 4.4, 1.0), false, Kind::Cut),
            ],
        ),
        icon("edit-replace", Video, &["replace", "swap clip"], {
            // The row with its middle clip filled, and the kit's `swap` arrows above it.
            let mut parts = vec![
                outline(rrect(-9.0, 2.0, 5.2, 6.0, 1.7)),
                fill(rrect(-2.6, 2.0, 5.2, 6.0, 1.7)),
                outline(rrect(3.8, 2.0, 5.2, 6.0, 1.7)),
            ];
            parts.extend(arrow_to((-5.4, -7.6), (5.6, -7.6), 2.4));
            parts.extend(arrow_to((5.4, -2.8), (-5.6, -2.8), 2.4));
            parts
        }),
        icon(
            "edit-append",
            Video,
            &["append", "add to end"],
            vec![
                outline(rrect(-9.0, -3.0, 5.4, 6.0, 1.7)),
                outline(rrect(-2.6, -3.0, 5.4, 6.0, 1.7)),
                body(rrect(3.6, -4.6, 5.6, 9.2, 1.8)),
                cut(chevron((5.0, 0.0), (-1.0, 0.0), 2.0)),
            ],
        ),
        icon(
            "edit-place-top",
            Video,
            &["place on top", "connect", "overlay edit"],
            {
                let mut parts = vec![clip(-9.0, 2.8, 18.0, 5.6), clip(-1.6, -5.4, 10.6, 5.6)];
                parts.extend(arrow_to((-6.0, -8.6), (-6.0, 0.6), 2.4));
                parts
            },
        ),
        icon(
            "track-select",
            Video,
            &["track select", "select forward"],
            vec![
                outline(soft(&[(-8.6, -5.6), (-2.0, 0.0), (-8.6, 5.6)], 1.0, true)),
                fill(soft(&[(0.4, -5.6), (7.4, 0.0), (0.4, 5.6)], 1.0, true)),
                line(&[(-9.0, 8.4), (9.0, 8.4)]),
            ],
        ),
        icon(
            "marker-range",
            Video,
            &["duration marker", "range marker", "region"],
            vec![
                // The timeline marker, and a line running on to where its range ends.
                body(soft(
                    &[
                        (-8.6, -6.0),
                        (-3.0, -6.0),
                        (-3.0, 1.6),
                        (-5.8, 4.6),
                        (-8.6, 1.6),
                    ],
                    1.3,
                    true,
                )),
                line(&[(-1.2, -2.2), (8.6, -2.2)]),
                line(&[(8.6, -5.4), (8.6, 1.0)]),
            ],
        ),
        icon(
            "tracker-planar",
            Video,
            &["planar", "plane track", "surface track"],
            {
                let quad_pts = [(-3.4, -7.0), (7.8, -4.8), (5.4, 3.2), (-6.0, 1.2)];
                let mut parts = vec![outline(soft(&quad_pts, 0.8, true))];
                for (x, y) in quad_pts {
                    parts.push(dot(x, y, 1.4));
                }
                parts.extend(dotted(&[(-3.6, 4.6), (-8.4, 8.6)], 3, 0.75, false));
                parts
            },
        ),
    ]
}
