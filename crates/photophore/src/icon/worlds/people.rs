//! Communication and people (world 11), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! People are the kit's `user`; a person with a badge is moved up and left, the badge in
//! a cleared ring at the bottom right. Bubbles are the kit's `chat`.

use super::{all_turned, arrow_head, clear, cloud_pts, icon, person, quad, spark};
use crate::icon::Group::People;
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

/// The kit's `chat` bubble as points.
fn bubble() -> Vec<Pt> {
    soft(
        &[
            (-8.6, -8.0),
            (8.6, -8.0),
            (8.6, 4.2),
            (-2.4, 4.2),
            (-8.6, 8.8),
        ],
        2.6,
        true,
    )
}

/// A telephone handset: a thick quarter ring, earpiece top left, mouthpiece bottom right.
fn handset() -> Vec<Pt> {
    let (cx, cy) = (8.4, -8.4);
    let mut pts = arc(cx, cy, 15.4, 90.0, 180.0);
    pts.extend(arc(cx, cy, 10.6, 180.0, 90.0));
    soft(&pts, 2.0, true)
}

/// A person with a badge (`badge`, drawn round 5.4, 5.4) at the bottom right.
fn badged(badge: Vec<Part>) -> Vec<Part> {
    let mut parts = person(0.86, -2.2, -0.8);
    parts.push(clear(ring(5.4, 5.4, 4.8)));
    parts.extend(badge);
    parts
}

/// A curved reply arrow: the head pointing left at `x`, the line running right then down.
fn reply_path(x: f32) -> Part {
    bend(&[(x + 0.4, -2.4), (4.4, -2.4), (8.4, 1.6), (8.4, 7.6)], 4.0)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- calls
        icon(
            "phone",
            People,
            &["call", "telephone", "handset", "contact"],
            vec![body(handset())],
        ),
        icon("phone-call", People, &["ringing", "voice call", "dial"], {
            let mut parts = placed(vec![body(handset())], 0.84, -1.4, 1.4);
            parts.push(of_kind(
                arc(-0.4, 0.6, 5.2, 280.0, 350.0),
                false,
                Kind::Line,
            ));
            parts.push(of_kind(
                arc(-0.4, 0.6, 8.6, 280.0, 350.0),
                false,
                Kind::Line,
            ));
            parts
        }),
        icon(
            "phone-hang-up",
            People,
            &["end call", "hang up", "leave call", "disconnect"],
            {
                // The handset put down: lying level, both ends turned down onto the cradle.
                let parts = all_turned(vec![body(handset())], 135.0);
                placed(parts, 0.9, 0.0, -4.4)
            },
        ),
        icon("phone-missed", People, &["missed call", "unanswered"], {
            let mut parts = placed(vec![body(handset())], 0.84, -1.4, 1.4);
            parts.push(bend(&[(1.4, -8.8), (4.6, -5.4), (8.2, -8.6)], 0.8));
            parts.push(arrow_head((8.6, -9.0), (3.6, -3.2), 2.0));
            parts
        }),
        // ---- replies
        icon(
            "reply",
            People,
            &["respond", "answer", "back"],
            vec![
                bend(&[(-3.6, -7.0), (-8.2, -2.4), (-3.6, 2.2)], 1.4),
                reply_path(-8.2),
            ],
        ),
        icon(
            "reply-all",
            People,
            &["respond all", "answer everyone"],
            vec![
                bend(&[(-4.4, -7.0), (-9.0, -2.4), (-4.4, 2.2)], 1.4),
                bend(&[(0.4, -7.0), (-4.2, -2.4), (0.4, 2.2)], 1.4),
                reply_path(-4.2),
            ],
        ),
        icon(
            "forward",
            People,
            &["pass on", "resend", "share"],
            vec![
                bend(&[(3.6, -7.0), (8.2, -2.4), (3.6, 2.2)], 1.4),
                bend(&[(7.8, -2.4), (-4.4, -2.4), (-8.4, 1.6), (-8.4, 7.6)], 4.0),
            ],
        ),
        // ---- conversations
        icon(
            "chats",
            People,
            &["messages", "threads", "conversations", "forum"],
            {
                let back: Vec<Pt> = bubble()
                    .into_iter()
                    .map(|(x, y)| (x * 0.72 + 2.6, y * 0.72 - 2.6))
                    .collect();
                let front: Vec<Pt> = bubble()
                    .into_iter()
                    .map(|(x, y)| (x * 0.72 - 2.2, y * 0.72 + 2.4))
                    .collect();
                vec![
                    outline(back),
                    clear(front.clone()),
                    of_kind(front.clone(), true, Kind::Gap),
                    body(front),
                ]
            },
        ),
        icon(
            "chat-plus",
            People,
            &["new comment", "add note", "annotate"],
            vec![
                body(bubble()),
                cut(line(&[(-3.2, -1.9), (3.2, -1.9)])),
                cut(line(&[(0.0, -5.1), (0.0, 1.3)])),
            ],
        ),
        icon(
            "chat-check",
            People,
            &["resolve", "done", "mark resolved"],
            vec![
                body(bubble()),
                cut(bend(&[(-3.4, -1.8), (-1.0, 0.6), (3.6, -4.2)], 0.9)),
            ],
        ),
        icon(
            "chat-alert",
            People,
            &["feedback", "report", "issue"],
            vec![
                body(bubble()),
                cut(line(&[(0.0, -5.4), (0.0, -1.2)])),
                of_kind(ring(0.0, 1.4, 1.0), true, Kind::CutDot),
            ],
        ),
        icon(
            "mail-open",
            People,
            &["read", "opened", "envelope open"],
            vec![
                body(soft(
                    &[
                        (-8.8, -2.2),
                        (0.0, -8.6),
                        (8.8, -2.2),
                        (8.8, 7.6),
                        (-8.8, 7.6),
                    ],
                    2.0,
                    true,
                )),
                cut(bend(&[(-8.6, -0.6), (0.0, 4.8), (8.6, -0.6)], 1.4)),
            ],
        ),
        icon("smile-plus", People, &["reaction", "emoji", "react"], {
            let face = vec![
                body(ring(0.0, 0.0, 8.6)),
                of_kind(ring(-3.0, -2.2, 1.1), true, Kind::CutDot),
                of_kind(ring(3.0, -2.2, 1.1), true, Kind::CutDot),
                cut(of_kind(arc(0.0, 0.6, 4.4, 25.0, 155.0), false, Kind::Line)),
            ];
            let mut parts = placed(face, 0.82, -1.6, 1.6);
            parts.push(clear(ring(6.2, -6.2, 4.2)));
            parts.push(line(&[(3.6, -6.2), (8.8, -6.2)]));
            parts.push(line(&[(6.2, -8.8), (6.2, -3.6)]));
            parts
        }),
        icon(
            "thumbs-up",
            People,
            &["like", "approve", "upvote", "good"],
            vec![
                body(rrect(-9.0, -0.6, 4.4, 9.6, 1.2)),
                body(soft(
                    &[
                        (-2.6, -0.6),
                        (-0.6, -7.6),
                        (1.8, -8.8),
                        (3.0, -6.8),
                        (2.2, -1.2),
                        (7.4, -1.2),
                        (8.8, 0.8),
                        (7.8, 7.8),
                        (6.0, 9.0),
                        (-2.6, 9.0),
                    ],
                    1.4,
                    true,
                )),
            ],
        ),
        icon(
            "thumbs-down",
            People,
            &["dislike", "downvote", "bad"],
            all_turned(
                vec![
                    body(rrect(-9.0, -0.6, 4.4, 9.6, 1.2)),
                    body(soft(
                        &[
                            (-2.6, -0.6),
                            (-0.6, -7.6),
                            (1.8, -8.8),
                            (3.0, -6.8),
                            (2.2, -1.2),
                            (7.4, -1.2),
                            (8.8, 0.8),
                            (7.8, 7.8),
                            (6.0, 9.0),
                            (-2.6, 9.0),
                        ],
                        1.4,
                        true,
                    )),
                ],
                180.0,
            ),
        ),
        icon(
            "hand-raised",
            People,
            &["raise hand", "question", "attention"],
            vec![body(soft(
                &[
                    (-3.0, 9.0),
                    (-6.4, 4.6),
                    (-8.6, 0.8),
                    (-7.8, -0.6),
                    (-6.0, -0.4),
                    (-5.2, -2.0),
                    (-5.2, -6.0),
                    (-4.1, -7.2),
                    (-3.0, -6.0),
                    (-3.0, -1.6),
                    (-2.0, -1.6),
                    (-2.0, -8.0),
                    (-0.9, -9.2),
                    (0.2, -8.0),
                    (0.2, -1.6),
                    (1.2, -1.6),
                    (1.2, -7.2),
                    (2.3, -8.4),
                    (3.4, -7.2),
                    (3.4, -1.2),
                    (4.4, -1.2),
                    (4.4, -5.2),
                    (5.5, -6.4),
                    (6.6, -5.2),
                    (6.6, 3.0),
                    (4.6, 9.0),
                ],
                0.45,
                true,
            ))],
        ),
        icon(
            "screen-share",
            People,
            &["present", "screen sharing", "broadcast screen"],
            vec![
                body(rrect(-9.2, -8.0, 18.4, 12.4, 2.6)),
                line(&[(0.0, 4.4), (0.0, 8.2)]),
                line(&[(-4.0, 8.2), (4.0, 8.2)]),
                cut(line(&[(0.0, 1.6), (0.0, -4.4)])),
                cut(bend(&[(-2.8, -2.0), (0.0, -4.8), (2.8, -2.0)], 0.8)),
            ],
        ),
        icon(
            "contacts",
            People,
            &["address book", "directory", "people list"],
            vec![
                body(rrect(-7.4, -9.0, 13.6, 18.0, 2.4)),
                of_kind(ring(-0.6, -2.4, 2.4), true, Kind::CutBody),
                cut(of_kind(
                    arc(-0.6, 5.6, 4.8, 200.0, 340.0),
                    false,
                    Kind::Line,
                )),
                line(&[(8.4, -6.0), (8.4, -3.4)]),
                line(&[(8.4, -1.2), (8.4, 1.4)]),
                line(&[(8.4, 3.6), (8.4, 6.2)]),
            ],
        ),
        icon(
            "megaphone",
            People,
            &["announce", "news", "campaign", "promote"],
            vec![
                body(soft(
                    &[
                        (-7.4, -3.0),
                        (-2.6, -3.0),
                        (7.4, -8.4),
                        (7.4, 6.4),
                        (-2.6, 1.6),
                        (-7.4, 1.6),
                    ],
                    1.2,
                    true,
                )),
                bend(&[(-5.6, 1.6), (-4.2, 7.6), (-1.8, 7.6), (-2.6, 1.6)], 0.8),
                line(&[(-9.4, -2.0), (-9.4, 0.6)]),
            ],
        ),
        // ---- members
        icon(
            "team",
            People,
            &["group", "organisation", "workspace", "people"],
            {
                let mut parts = person(0.6, -5.6, -1.6);
                parts.extend(person(0.6, 5.6, -1.6));
                parts.push(clear(rrect(-5.2, -6.0, 10.4, 16.0, 4.0)));
                parts.extend(person(0.78, 0.0, 1.6));
                parts
            },
        ),
        icon(
            "user-minus",
            People,
            &["remove member", "kick", "unshare"],
            badged(vec![line(&[(2.6, 5.4), (8.2, 5.4)])]),
        ),
        icon(
            "user-check",
            People,
            &["approved", "verified member", "joined"],
            badged(vec![bend(&[(2.4, 5.4), (4.4, 7.4), (8.4, 3.2)], 0.8)]),
        ),
        icon(
            "user-clock",
            People,
            &["pending invite", "waiting", "invited"],
            badged(vec![
                outline(ring(5.4, 5.4, 3.4)),
                bend(&[(5.4, 3.6), (5.4, 5.4), (6.8, 6.2)], 0.5),
            ]),
        ),
        icon(
            "user-settings",
            People,
            &["profile settings", "account", "manage account"],
            badged({
                let mut pts = Vec::new();
                for i in 0..6 {
                    for (r, off) in [(2.3_f32, -16.0_f32), (3.6, -10.0), (3.6, 10.0), (2.3, 16.0)] {
                        let t = (i as f32 * 60.0 + off).to_radians();
                        pts.push((5.4 + r * t.cos(), 5.4 + r * t.sin()));
                    }
                }
                vec![outline(soft(&pts, 0.4, true)), dot(5.4, 5.4, 0.9)]
            }),
        ),
        icon(
            "user-search",
            People,
            &["find member", "look up", "people search"],
            badged(vec![
                outline(ring(4.6, 4.6, 2.6)),
                line(&[(6.6, 6.6), (8.6, 8.6)]),
            ]),
        ),
        icon(
            "user-edit",
            People,
            &["edit profile", "rename user"],
            badged(placed(
                vec![body(soft(
                    &[
                        (-8.4, 8.4),
                        (-7.2, 3.4),
                        (3.4, -7.2),
                        (7.2, -3.4),
                        (-3.4, 7.2),
                    ],
                    1.5,
                    true,
                ))],
                0.42,
                5.4,
                5.4,
            )),
        ),
        icon(
            "user-switch",
            People,
            &["change account", "switch user", "swap profile"],
            badged({
                let r = 3.2;
                let (s1, c1) = 345.0_f32.to_radians().sin_cos();
                let (s2, c2) = 165.0_f32.to_radians().sin_cos();
                vec![
                    of_kind(arc(5.4, 5.4, r, 200.0, 340.0), false, Kind::Line),
                    arrow_head((5.4 + r * c1, 5.4 + r * s1), (-s1, c1), 1.6),
                    of_kind(arc(5.4, 5.4, r, 20.0, 160.0), false, Kind::Line),
                    arrow_head((5.4 + r * c2, 5.4 + r * s2), (-s2, c2), 1.6),
                ]
            }),
        ),
        icon(
            "user-voice",
            People,
            &["voice", "speaker", "narrate", "tts"],
            {
                let mut parts = person(0.86, -3.4, -0.4);
                for r in [3.0, 5.6] {
                    parts.push(of_kind(arc(1.4, -4.2, r, -40.0, 40.0), false, Kind::Line));
                }
                parts
            },
        ),
    ]
}
