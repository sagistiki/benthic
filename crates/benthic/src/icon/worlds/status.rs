//! Status, feedback and badges (world 19), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! The faces are the kit's `smile` family (the same ring, the same eyes where they stay
//! open); the bell and the star are the kit's.

use super::{dashed, icon};
use crate::icon::Group::Status;
use crate::icon::geometry::{
    arc, body, cut, dot, fill, line, outline, placed, ring, rrect, soft, turned,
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

/// The kit's `smile` ring with `inside` on it.
fn face(inside: Vec<Part>) -> Vec<Part> {
    let mut parts = vec![body(ring(0.0, 0.0, 8.6))];
    parts.extend(inside);
    parts
}

/// The kit's `star` points.
fn star() -> Vec<Pt> {
    (0..10)
        .map(|i| {
            let a = (-90.0 + i as f32 * 36.0).to_radians();
            let r = if i % 2 == 0 { 9.0 } else { 4.3 };
            (r * a.cos(), r * a.sin() + 0.6)
        })
        .collect()
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon(
            "loader",
            Status,
            &["loading", "spinner", "busy", "wait"],
            vec![of_kind(arc(0.0, 0.0, 7.8, 0.0, 270.0), false, Kind::Line)],
        ),
        icon(
            "pending",
            Status,
            &["pending", "queued", "backlog", "waiting"],
            dashed(&ring(0.0, 0.0, 8.0), 8, 0.5),
        ),
        icon(
            "in-progress",
            Status,
            &["in progress", "started", "doing", "partial"],
            // Half done: a ring with the right half of a smaller disc filled inside it.
            {
                let mut half = arc(0.0, 0.0, 4.6, -90.0, 90.0);
                half.push((0.0, 4.6));
                vec![outline(ring(0.0, 0.0, 8.6)), fill(soft(&half, 0.5, true))]
            },
        ),
        icon(
            "blocked",
            Status,
            &["blocked", "banned", "forbidden", "no entry"],
            vec![
                outline(ring(0.0, 0.0, 8.6)),
                line(&[(-6.1, -6.1), (6.1, 6.1)]),
            ],
        ),
        icon(
            "seal",
            Status,
            &["new", "featured", "badge", "sticker"],
            vec![body(
                (0..96)
                    .map(|i| {
                        let t = i as f32 / 96.0 * std::f32::consts::TAU;
                        let r = 8.0 + 0.9 * (12.0 * t).cos();
                        (r * t.cos(), r * t.sin())
                    })
                    .collect(),
            )],
        ),
        icon(
            "star-half",
            Status,
            &["rating", "half star", "review"],
            // The kit's star as an outline, its left half filled.
            {
                let s = star();
                let left = vec![s[0], s[9], s[8], s[7], s[6], s[5]];
                vec![outline(soft(&s, 1.25, true)), fill(soft(&left, 1.0, true))]
            },
        ),
        icon(
            "bell-ring",
            Status,
            &["ringing", "alert", "notification on"],
            // The kit's bell tilted a little, an arc at each side of its top.
            {
                let mut bell = vec![(-8.3, 5.2), (-5.9, 1.8), (-5.9, -2.0)];
                bell.extend(arc(0.0, -2.0, 5.9, 195.0, 345.0));
                bell.extend([(5.9, -2.0), (5.9, 1.8), (8.3, 5.2)]);
                let mut parts: Vec<Part> = placed(
                    vec![
                        body(soft(&bell, 1.5, true)),
                        of_kind(arc(0.0, 6.9, 2.3, 15.0, 165.0), false, Kind::Line),
                    ],
                    0.86,
                    0.0,
                    0.8,
                )
                .into_iter()
                .map(|p| turned(p, 12.0))
                .collect();
                parts.push(of_kind(
                    arc(0.0, -1.0, 9.0, 205.0, 240.0),
                    false,
                    Kind::Line,
                ));
                parts.push(of_kind(
                    arc(0.0, -1.0, 9.0, -60.0, -25.0),
                    false,
                    Kind::Line,
                ));
                parts
            },
        ),
        icon(
            "construction",
            Status,
            &["construction", "maintenance", "coming soon", "wip"],
            // A barrier: a striped bar on two legs.
            {
                let mut parts = vec![
                    line(&[(-5.6, 1.0), (-5.6, 8.8)]),
                    line(&[(5.6, 1.0), (5.6, 8.8)]),
                    line(&[(-7.8, 8.8), (-3.4, 8.8)]),
                    line(&[(3.4, 8.8), (7.8, 8.8)]),
                    body(rrect(-9.4, -6.2, 18.8, 7.2, 1.6)),
                ];
                for x in [-6.6, -2.0, 2.6] {
                    parts.push(cut(line(&[(x, -0.2), (x + 2.6, -5.0)])));
                }
                parts
            },
        ),
        icon(
            "party",
            Status,
            &["celebrate", "party", "confetti", "success"],
            // A party popper, its mouth up and to the right, confetti flying out above it.
            vec![
                body(soft(&[(-8.8, 8.8), (-5.4, -1.4), (1.4, 5.4)], 1.4, true)),
                line(&[(-1.4, -4.6), (-0.6, -8.8)]),
                line(&[(4.6, 1.4), (8.8, 0.6)]),
                dot(3.4, -3.4, 1.2),
                dot(7.4, -7.4, 1.2),
                dot(2.6, -8.4, 1.0),
                dot(8.4, -2.6, 1.0),
            ],
        ),
        icon(
            "laugh",
            Status,
            &["very happy", "delighted", "great"],
            face({
                let mut mouth = vec![(-4.6, 1.2), (4.6, 1.2)];
                mouth.extend(arc(0.0, 1.2, 4.6, 0.0, 180.0).into_iter().skip(1));
                mouth.pop();
                vec![
                    cut(of_kind(
                        arc(-3.2, -1.4, 1.7, 200.0, 340.0),
                        false,
                        Kind::Line,
                    )),
                    cut(of_kind(
                        arc(3.2, -1.4, 1.7, 200.0, 340.0),
                        false,
                        Kind::Line,
                    )),
                    of_kind(soft(&mouth, 0.8, true), true, Kind::CutDot),
                ]
            }),
        ),
        icon(
            "angry",
            Status,
            &["very unhappy", "angry", "terrible"],
            face(vec![
                cut(line(&[(-5.4, -5.6), (-1.6, -3.8)])),
                cut(line(&[(5.4, -5.6), (1.6, -3.8)])),
                of_kind(ring(-3.0, -0.8, 1.1), true, Kind::CutDot),
                of_kind(ring(3.0, -0.8, 1.1), true, Kind::CutDot),
                cut(of_kind(arc(0.0, 6.8, 4.4, 205.0, 335.0), false, Kind::Line)),
            ]),
        ),
    ]
}
