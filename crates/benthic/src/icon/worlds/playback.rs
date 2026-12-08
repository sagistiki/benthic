//! Media playback (world 20), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Triangles and bars are the kit's `play` and `pause`; the loop is the kit's `repeat`;
//! numbers and letters are the Text world's glyphs, cut where they sit on a body.

use super::text::glyph;
use super::{arrow_head, icon};
use crate::icon::Group::Playback;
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

/// A circular arrow of radius `r` around 0, 0 with a gap at the top: clockwise (`cw`), its
/// head at the top left pointing right, or the mirror of that.
fn circling(r: f32, cw: bool) -> Vec<Part> {
    let s = if cw { 1.0 } else { -1.0 };
    let flip = |pts: Vec<Pt>| -> Vec<Pt> { pts.into_iter().map(|(x, y)| (x * s, y)).collect() };
    let (sn, cs) = (-110.0_f32).to_radians().sin_cos();
    let end = (r * cs, r * sn);
    // Going clockwise the arc ends at -110°, heading along (-sin, cos).
    let dir = (-sn, cs);
    vec![
        of_kind(flip(arc(0.0, 0.0, r, -50.0, 246.0)), false, Kind::Line),
        arrow_head(
            ((end.0 + dir.0 * 0.5) * s, end.1 + dir.1 * 0.5),
            (dir.0 * s, dir.1),
            2.2,
        ),
    ]
}

/// A small "1": a flag and a stem, `h` tall, its stem at `x`, its middle at `cy`.
fn one(x: f32, cy: f32, h: f32) -> Part {
    bend(
        &[
            (x - 1.5, cy - h / 2.0 + 1.2),
            (x, cy - h / 2.0),
            (x, cy + h / 2.0),
        ],
        0.6,
    )
}

/// "10" in the middle of a circling arrow.
fn ten() -> Vec<Part> {
    let ellipse: Vec<Pt> = (0..40)
        .map(|i| {
            let t = i as f32 / 40.0 * std::f32::consts::TAU;
            (1.5 + 1.9 * t.cos(), 0.2 + 2.8 * t.sin())
        })
        .collect();
    vec![one(-2.2, 0.2, 5.6), outline(ellipse)]
}

/// The kit's `repeat`: two loops chasing each other.
fn repeat() -> Vec<Part> {
    let mut parts = Vec::new();
    for s in [1.0_f32, -1.0] {
        parts.push(bend(
            &[
                (-8.4 * s, -0.8 * s),
                (-8.4 * s, -5.0 * s),
                (7.8 * s, -5.0 * s),
            ],
            3.0,
        ));
        let (tip, size) = ((8.4 * s, -5.0 * s), 3.2);
        parts.push(bend(
            &[
                (tip.0 - s * size, tip.1 - size),
                tip,
                (tip.0 - s * size, tip.1 + size),
            ],
            1.1,
        ));
    }
    parts
}

/// A play triangle pointing right (`dir` 1) or left (-1), from `x0` to `x1`.
fn tri(x0: f32, x1: f32, half: f32) -> Part {
    body(soft(&[(x0, -half), (x1, 0.0), (x0, half)], 1.8, true))
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon(
            "fast-forward",
            Playback,
            &["fast forward", "ff", "shuttle"],
            vec![tri(-9.4, 0.4, 6.6), tri(0.2, 10.0, 6.6)],
        ),
        icon(
            "rewind",
            Playback,
            &["rewind", "rw", "back"],
            vec![tri(9.4, -0.4, 6.6), tri(-0.2, -10.0, 6.6)],
        ),
        icon(
            "forward-10",
            Playback,
            &["skip 10", "seek forward", "+10"],
            {
                let mut parts = circling(8.4, true);
                parts.extend(ten());
                parts
            },
        ),
        icon("back-10", Playback, &["back 10", "seek back", "-10"], {
            let mut parts = circling(8.4, false);
            parts.extend(ten());
            parts
        }),
        icon("repeat-one", Playback, &["repeat once", "loop one"], {
            let mut parts = repeat();
            parts.push(one(0.6, 0.0, 4.2));
            parts
        }),
        icon(
            "play-pause",
            Playback,
            &["toggle play", "space"],
            vec![
                tri(-9.4, -0.4, 6.2),
                body(rrect(2.2, -6.2, 2.5, 12.4, 1.1)),
                body(rrect(7.1, -6.2, 2.5, 12.4, 1.1)),
            ],
        ),
        icon("replay", Playback, &["replay", "again", "restart"], {
            let mut parts = circling(8.4, false);
            parts.push(of_kind(
                soft(&[(-2.0, -3.4), (3.6, 0.0), (-2.0, 3.4)], 0.9, true),
                true,
                Kind::Dot,
            ));
            parts
        }),
        icon("captions", Playback, &["cc", "subtitles"], {
            let mut parts = vec![body(rrect(-9.4, -6.8, 18.8, 13.6, 2.8))];
            for x in [-5.4, 0.8] {
                parts.extend(glyph('C', x, -2.9, 4.6, 5.8).into_iter().map(cut));
            }
            parts
        }),
        icon(
            "picture-in-picture",
            Playback,
            &["pip", "mini player", "float video"],
            vec![
                outline(rrect(-9.4, -7.4, 18.8, 14.8, 2.6)),
                fill(rrect(0.8, 0.2, 5.8, 4.4, 1.0)),
            ],
        ),
        icon(
            "podcast",
            Playback,
            &["podcast", "show", "episode"],
            // A round mic head on a short stem, two arcs open at the bottom around it.
            vec![
                body(ring(0.0, -1.0, 2.4)),
                body(rrect(-1.4, 2.8, 2.8, 6.2, 1.4)),
                of_kind(arc(0.0, -1.0, 5.1, 135.0, 405.0), false, Kind::Line),
                of_kind(arc(0.0, -1.0, 8.0, 125.0, 415.0), false, Kind::Line),
            ],
        ),
        icon(
            "playback-speed",
            Playback,
            &["speed", "rate", "2x"],
            // A speedometer: an open arc over a needle pointing up and to the right.
            vec![
                of_kind(arc(0.0, 1.6, 8.6, 145.0, 395.0), false, Kind::Line),
                line(&[(0.0, 1.6), (4.2, -2.6)]),
                dot(0.0, 1.6, 1.9),
            ],
        ),
        icon(
            "lyrics",
            Playback,
            &["lyrics", "words", "sing along"],
            // The kit's `chat` bubble with a note in it.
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
                of_kind(ring(-1.2, 0.2, 1.8), true, Kind::CutDot),
                cut(line(&[(0.5, 0.2), (0.5, -5.2)])),
                cut(line(&[(0.5, -5.2), (3.6, -3.8)])),
            ],
        ),
    ]
}
