//! AI and generation (world 21), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! The mark of generation is the kit's `sparkles` star (`spark`); images are a rounded
//! frame with a mountain line, as in `image`.

use super::text::glyph;
use super::{all_turned, arrow_head, arrow_to, clear, dashed, icon, quad, spark};
use crate::icon::Group::Ai;
use crate::icon::geometry::{arc, bend, body, cut, fill, line, outline, placed, ring, rrect, soft};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

/// A small image frame with a mountain line, its top left at `x`, `y`.
fn picture(x: f32, y: f32, w: f32, h: f32) -> Vec<Part> {
    vec![
        outline(rrect(x, y, w, h, 1.4)),
        bend(
            &[
                (x + 0.8, y + h * 0.82),
                (x + w * 0.38, y + h * 0.42),
                (x + w * 0.62, y + h * 0.66),
                (x + w * 0.78, y + h * 0.52),
                (x + w - 0.8, y + h * 0.8),
            ],
            0.6,
        ),
    ]
}

/// A small frame holding a play triangle.
fn clip(x: f32, y: f32, w: f32, h: f32) -> Vec<Part> {
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    vec![
        outline(rrect(x, y, w, h, 1.4)),
        fill(soft(
            &[(cx - 1.4, cy - 1.9), (cx + 2.0, cy), (cx - 1.4, cy + 1.9)],
            0.6,
            true,
        )),
    ]
}

/// A curved arrow from the upper left down round to the lower right.
fn turn_arrow() -> Vec<Part> {
    vec![
        quad((-5.6, -1.4), (-5.6, 5.0), (-0.6, 5.0), 0.0, 1.0),
        arrow_head((0.0, 5.0), (1.0, 0.0), 2.2),
    ]
}

/// A mode drawing: `from` at the upper left, the turn arrow, `to` at the lower right.
fn mode(from: Vec<Part>, to: Vec<Part>) -> Vec<Part> {
    let mut parts = from;
    parts.extend(turn_arrow());
    parts.extend(to);
    parts
}

fn t_mark() -> Vec<Part> {
    glyph('T', -9.0, -9.0, 7.6, 7.2)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon("prompt", Ai, &["prompt", "ask", "describe", "input"], {
            // The prompt field: a sparkle at its start, a typed line, the send arrow at its end.
            let mut parts = vec![
                outline(rrect(-9.6, -4.6, 19.2, 9.2, 4.6)),
                fill(spark(-5.4, 0.0, 2.6)),
                line(&[(-1.6, 0.0), (1.6, 0.0)]),
            ];
            parts.extend(arrow_to((5.6, 2.4), (5.6, -2.6), 1.8));
            parts
        }),
        icon(
            "regenerate",
            Ai,
            &["regenerate", "retry", "reroll", "again"],
            {
                let r = 7.4;
                let tip = |deg: f32| -> (Pt, Pt) {
                    let (s, c) = deg.to_radians().sin_cos();
                    ((r * c, r * s), (-s, c))
                };
                let (a, ta) = tip(343.0);
                let (b, tb) = tip(163.0);
                vec![
                    of_kind(arc(0.0, 0.0, r, 200.0, 340.0), false, Kind::Line),
                    arrow_head(a, ta, 2.4),
                    of_kind(arc(0.0, 0.0, r, 20.0, 160.0), false, Kind::Line),
                    arrow_head(b, tb, 2.4),
                    fill(spark(0.0, 0.0, 3.4)),
                ]
            },
        ),
        icon(
            "variations",
            Ai,
            &["variations", "alternatives", "more like this", "vary"],
            vec![
                outline(rrect(-8.8, -8.8, 7.4, 7.4, 1.8)),
                outline(rrect(1.4, -8.8, 7.4, 7.4, 1.8)),
                outline(rrect(-8.8, 1.4, 7.4, 7.4, 1.8)),
                fill(spark(5.1, 5.1, 4.2)),
            ],
        ),
        icon(
            "inpaint",
            Ai,
            &[
                "inpaint",
                "generative fill",
                "fill selection",
                "replace area",
            ],
            {
                let mut parts = vec![
                    outline(rrect(-9.0, -7.6, 18.0, 15.2, 2.4)),
                    bend(
                        &[
                            (-8.0, 5.6),
                            (-4.6, 1.8),
                            (-2.0, 4.4),
                            (2.0, 0.6),
                            (8.0, 5.6),
                        ],
                        0.8,
                    ),
                    clear(rrect(-5.2, -5.4, 10.4, 8.4, 1.4)),
                ];
                parts.extend(dashed(&rrect(-4.4, -4.6, 8.8, 6.8, 1.2), 8, 0.5));
                parts.push(fill(spark(0.0, -1.2, 2.4)));
                parts
            },
        ),
        icon(
            "outpaint",
            Ai,
            &["outpaint", "generative expand", "extend canvas", "uncrop"],
            {
                let mut parts = dashed(&rrect(-9.0, -9.0, 18.0, 18.0, 2.8), 14, 0.5);
                parts.push(body(rrect(-4.6, -3.6, 9.2, 8.0, 1.6)));
                parts.push(cut(bend(
                    &[(-3.8, 3.0), (-1.2, 0.2), (0.8, 1.8), (2.2, 0.8), (3.8, 2.6)],
                    0.5,
                )));
                parts.push(fill(spark(5.6, -5.6, 2.4)));
                parts
            },
        ),
        icon(
            "remove-object",
            Ai,
            &[
                "remove object",
                "magic eraser",
                "generative remove",
                "clean up",
            ],
            {
                let eraser = vec![
                    body(rrect(-8.8, -4.2, 17.6, 8.4, 2.4)),
                    cut(line(&[(-1.6, -4.2), (-1.6, 4.2)])),
                ];
                let mut parts = placed(all_turned(eraser, -40.0), 0.8, -1.6, 1.6);
                parts.push(clear(spark(5.6, -5.6, 4.0)));
                parts.push(fill(spark(5.6, -5.6, 3.2)));
                parts
            },
        ),
        icon(
            "remove-background",
            Ai,
            &["remove background", "cut out", "bg remover", "isolate"],
            {
                let mut parts = dashed(&rrect(-3.4, -9.0, 12.4, 12.4, 2.4), 10, 0.5);
                parts.push(clear(rrect(-10.0, -4.0, 13.0, 14.0, 3.0)));
                parts.push(body(ring(-3.4, -0.4, 3.0)));
                parts.push(body(soft(
                    &[
                        (-9.2, 8.8),
                        (-8.6, 5.4),
                        (-5.6, 3.6),
                        (-1.2, 3.6),
                        (1.8, 5.4),
                        (2.4, 8.8),
                    ],
                    1.6,
                    true,
                )));
                parts
            },
        ),
        icon(
            "upscale",
            Ai,
            &["upscale", "super resolution", "enhance", "enlarge", "4x"],
            {
                let mut parts = vec![
                    outline(rrect(-9.0, 1.8, 7.2, 7.2, 1.2)),
                    line(&[(-5.4, 1.8), (-5.4, 9.0)]),
                    line(&[(-9.0, 5.4), (-1.8, 5.4)]),
                    bend(&[(2.4, -8.6), (8.6, -8.6), (8.6, -2.4)], 1.4),
                ];
                parts.extend(arrow_to((-0.4, 0.4), (5.6, -5.6), 2.6));
                parts
            },
        ),
        icon(
            "style-reference",
            Ai,
            &["style reference", "sref", "style match", "look"],
            {
                let mut parts = picture(-9.0, -8.6, 15.0, 12.6);
                let brush = vec![
                    body(rrect(-1.2, -7.0, 2.4, 6.6, 1.0)),
                    body(soft(
                        &[
                            (-1.8, -0.2),
                            (1.8, -0.2),
                            (1.4, 3.2),
                            (0.0, 5.6),
                            (-1.4, 3.2),
                        ],
                        0.8,
                        true,
                    )),
                ];
                parts.push(clear(ring(5.0, 5.0, 4.8)));
                parts.extend(placed(all_turned(brush, 225.0), 1.0, 5.0, 5.0));
                parts
            },
        ),
        icon(
            "text-to-image",
            Ai,
            &["text to image", "generate image", "t2i"],
            mode(t_mark(), picture(1.4, 1.2, 7.6, 7.6)),
        ),
        icon(
            "image-to-image",
            Ai,
            &["image to image", "img2img", "transform image", "restyle"],
            mode(picture(-9.0, -9.0, 7.6, 7.0), picture(1.4, 1.2, 7.6, 7.6)),
        ),
        icon(
            "text-to-video",
            Ai,
            &["text to video", "generate video", "t2v"],
            mode(t_mark(), clip(1.4, 1.2, 7.6, 7.6)),
        ),
        icon(
            "image-to-video",
            Ai,
            &["image to video", "animate", "i2v", "motion"],
            mode(picture(-9.0, -9.0, 7.6, 7.0), clip(1.4, 1.2, 7.6, 7.6)),
        ),
        icon(
            "text-to-speech",
            Ai,
            &["text to speech", "tts", "voiceover", "read aloud"],
            mode(
                t_mark(),
                vec![
                    line(&[(3.0, 3.2), (3.0, 7.0)]),
                    line(&[(5.6, 1.4), (5.6, 8.8)]),
                    line(&[(8.2, 3.2), (8.2, 7.0)]),
                ],
            ),
        ),
        icon("model", Ai, &["model", "llm", "checkpoint", "ai model"], {
            // A brain: two hemispheres side by side, a fold drawn in each.
            let half = [
                (-0.8, -7.8),
                (-4.4, -8.2),
                (-7.4, -6.0),
                (-8.6, -2.4),
                (-7.6, 0.8),
                (-8.4, 4.0),
                (-6.4, 7.2),
                (-3.0, 7.8),
                (-0.8, 6.2),
            ];
            let other: Vec<Pt> = half.iter().map(|&(x, y)| (-x, y)).collect();
            vec![
                body(soft(&half, 2.0, true)),
                cut(quad((-6.4, -3.4), (-3.0, -2.4), (-4.0, 1.4), 0.0, 1.0)),
                cut(quad((-6.0, 4.4), (-3.4, 3.4), (-2.6, 5.6), 0.0, 1.0)),
                body(soft(&other, 2.0, true)),
                cut(quad((6.4, -3.4), (3.0, -2.4), (4.0, 1.4), 0.0, 1.0)),
                cut(quad((6.0, 4.4), (3.4, 3.4), (2.6, 5.6), 0.0, 1.0)),
            ]
        }),
        icon("agent", Ai, &["agent", "autonomous", "automate", "task"], {
            let robot = vec![
                line(&[(0.0, -4.6), (0.0, -7.6)]),
                body(ring(0.0, -8.4, 1.5)),
                line(&[(-9.4, 0.2), (-9.4, 3.0)]),
                line(&[(9.4, 0.2), (9.4, 3.0)]),
                body(rrect(-7.2, -4.6, 14.4, 12.4, 3.2)),
                of_kind(ring(-3.0, 0.4, 1.35), true, Kind::CutDot),
                of_kind(ring(3.0, 0.4, 1.35), true, Kind::CutDot),
                cut(line(&[(-2.0, 4.4), (2.0, 4.4)])),
            ];
            let mut parts = placed(robot, 0.82, -1.8, -1.2);
            let r = 3.2;
            let (s, c) = 30.0_f32.to_radians().sin_cos();
            parts.push(clear(ring(5.0, 5.0, 4.6)));
            parts.push(of_kind(arc(5.0, 5.0, r, 60.0, 330.0), false, Kind::Line));
            parts.push(arrow_head((5.0 + r * c, 5.0 - r * s), (-s, -c), 1.8));
            parts
        }),
        icon(
            "assistant",
            Ai,
            &["assistant", "ask ai", "copilot", "ai chat"],
            vec![
                body(soft(
                    &[
                        (-8.6, -8.0),
                        (8.6, -8.0),
                        (8.6, 4.2),
                        (-2.4, 4.2),
                        (-8.6, 8.8),
                    ],
                    2.6,
                    true,
                )),
                of_kind(spark(0.0, -1.9, 4.2), true, Kind::CutBody),
            ],
        ),
        icon(
            "rewrite",
            Ai,
            &["rewrite", "improve", "rephrase", "magic write"],
            {
                let pencil = vec![
                    body(soft(
                        &[
                            (-8.4, 8.4),
                            (-7.2, 3.4),
                            (3.4, -7.2),
                            (7.2, -3.4),
                            (-3.4, 7.2),
                        ],
                        1.5,
                        true,
                    )),
                    cut(line(&[(0.6, -4.4), (4.4, -0.6)])),
                ];
                let mut parts = vec![
                    line(&[(-8.6, -7.4), (8.6, -7.4)]),
                    line(&[(-8.6, -2.6), (4.6, -2.6)]),
                ];
                parts.extend(placed(all_turned(pencil, 45.0), 0.62, 1.6, 5.4));
                parts.push(fill(spark(-6.4, 2.2, 2.2)));
                parts
            },
        ),
        icon(
            "summarize",
            Ai,
            &["summarize", "tl;dr", "digest", "recap"],
            {
                let mut parts = vec![
                    line(&[(-8.6, -8.0), (8.6, -8.0)]),
                    line(&[(-8.6, -4.4), (8.6, -4.4)]),
                    line(&[(-8.6, -0.8), (8.6, -0.8)]),
                ];
                parts.extend(arrow_to((0.0, 1.6), (0.0, 5.4), 1.8));
                parts.push(line(&[(-3.2, 8.4), (3.2, 8.4)]));
                parts
            },
        ),
        icon(
            "ai-label",
            Ai,
            &[
                "ai generated",
                "made with ai",
                "content credentials",
                "label",
            ],
            vec![
                body(soft(
                    &[
                        (-8.4, -8.4),
                        (-0.4, -8.4),
                        (8.6, 0.6),
                        (0.6, 8.6),
                        (-8.4, -0.4),
                    ],
                    2.4,
                    true,
                )),
                of_kind(spark(-3.8, -3.8, 2.8), true, Kind::CutBody),
            ],
        ),
    ]
}
