//! Time and calendar (world 15), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Calendars are the kit's `calendar`; whatever a calendar carries sits in its grid, below the
//! line. A second thing on a calendar or a globe (a clock, a repeat arrow) is a small badge at
//! the bottom right, in a clear place of its own, as on `user-shield`.

use super::{clear, icon};
use crate::icon::Group::Time;
use crate::icon::geometry::{arc, bend, body, cut, dot, line, placed, ring, rrect};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

/// The kit's `calendar`, with `inside` in its grid (the grid's middle is 0, 3.5).
fn calendar(inside: Vec<Part>) -> Vec<Part> {
    let mut parts = vec![
        body(rrect(-7.8, -6.4, 15.6, 14.8, 2.8)),
        cut(line(&[(-7.8, -1.4), (7.8, -1.4)])),
        line(&[(-3.6, -9.0), (-3.6, -5.2)]),
        line(&[(3.6, -9.0), (3.6, -5.2)]),
    ];
    parts.extend(inside);
    parts
}

/// The kit's `clock` hands for a clock of radius `r` at `cx, cy`.
fn hands(cx: f32, cy: f32, r: f32) -> Part {
    cut(bend(
        &[
            (cx, cy - 0.54 * r),
            (cx, cy + 0.02 * r),
            (cx + 0.38 * r, cy + 0.26 * r),
        ],
        (0.1 * r).max(0.5),
    ))
}

/// `under`, made smaller towards the top left, with `badge` at the bottom right in a clear
/// place of its own.
fn with_badge(under: Vec<Part>, badge: Vec<Part>) -> Vec<Part> {
    let mut parts = placed(under, 0.86, -1.2, -1.2);
    parts.push(clear(ring(4.9, 4.9, 5.6)));
    parts.extend(badge);
    parts
}

/// A small clock badge at the bottom right.
fn clock_badge() -> Vec<Part> {
    vec![body(ring(4.9, 4.9, 4.2)), hands(4.9, 4.9, 4.2)]
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon(
            "calendar-range",
            Time,
            &["date range", "from to", "period"],
            // A start day and an end day, joined: from, to.
            calendar(vec![
                cut(line(&[(-3.6, 3.5), (3.6, 3.5)])),
                of_kind(ring(-4.0, 3.5, 1.7), true, Kind::CutDot),
                of_kind(ring(4.0, 3.5, 1.7), true, Kind::CutDot),
            ]),
        ),
        icon(
            "calendar-plus",
            Time,
            &["add event", "schedule", "new"],
            calendar(vec![
                cut(line(&[(-2.7, 3.5), (2.7, 3.5)])),
                cut(line(&[(0.0, 0.8), (0.0, 6.2)])),
            ]),
        ),
        icon(
            "calendar-check",
            Time,
            &["booked", "confirmed", "attending"],
            calendar(vec![cut(bend(
                &[(-3.0, 3.6), (-0.9, 5.7), (3.2, 1.3)],
                0.9,
            ))]),
        ),
        icon(
            "calendar-x",
            Time,
            &["cancelled", "declined", "no date"],
            calendar(vec![
                cut(line(&[(-2.2, 1.3), (2.2, 5.7)])),
                cut(line(&[(-2.2, 5.7), (2.2, 1.3)])),
            ]),
        ),
        icon(
            "calendar-clock",
            Time,
            &["schedule", "later", "date and time", "deadline"],
            with_badge(calendar(vec![]), clock_badge()),
        ),
        icon(
            "calendar-day",
            Time,
            &["day view", "today", "single day"],
            // One day, large.
            calendar(vec![of_kind(
                rrect(-2.7, 0.9, 5.4, 5.2, 1.2),
                true,
                Kind::CutDot,
            )]),
        ),
        icon(
            "calendar-week",
            Time,
            &["week view", "seven days"],
            // One whole row of days.
            calendar(vec![of_kind(
                rrect(-5.0, 1.9, 10.0, 3.2, 1.0),
                true,
                Kind::CutDot,
            )]),
        ),
        icon(
            "calendar-list",
            Time,
            &["agenda", "schedule list", "upcoming"],
            // Two events listed in place of the grid, each a dot and a line.
            calendar(vec![
                of_kind(ring(-4.0, 1.9, 1.2), true, Kind::CutDot),
                cut(line(&[(-1.4, 1.9), (4.4, 1.9)])),
                of_kind(ring(-4.0, 5.3, 1.2), true, Kind::CutDot),
                cut(line(&[(-1.4, 5.3), (3.0, 5.3)])),
            ]),
        ),
        icon(
            "calendar-repeat",
            Time,
            &["recurring", "repeat", "every week"],
            // The kit's `refresh`, small, as a badge.
            with_badge(
                calendar(vec![]),
                placed(
                    vec![
                        of_kind(arc(0.0, 0.0, 7.6, -30.0, -330.0), false, Kind::Line),
                        bend(&[(7.4, -8.8), (7.4, -3.6), (2.2, -3.6)], 1.3),
                    ],
                    0.42,
                    4.9,
                    4.9,
                ),
            ),
        ),
        icon(
            "timer",
            Time,
            &["countdown", "timer", "delay"],
            // The time left, as a wedge from twelve to four o'clock.
            {
                let (cx, cy, r) = (0.0, 1.4, 4.6);
                let mut wedge = vec![(cx, cy)];
                wedge.extend(arc(cx, cy, r, -90.0, 30.0));
                vec![
                    body(ring(cx, cy, 7.4)),
                    of_kind(
                        crate::icon::geometry::soft(&wedge, 0.7, true),
                        true,
                        Kind::CutDot,
                    ),
                    line(&[(-2.2, -9.0), (2.2, -9.0)]),
                    line(&[(0.0, -9.0), (0.0, -6.0)]),
                ]
            },
        ),
        icon(
            "snooze",
            Time,
            &["snooze", "later", "remind"],
            // The kit's `alarm`, with a z on its face in place of the hands.
            vec![
                line(&[(-8.4, -5.4), (-5.2, -8.4)]),
                line(&[(8.4, -5.4), (5.2, -8.4)]),
                body(ring(0.0, 1.0, 7.2)),
                cut(bend(
                    &[(-2.6, -1.7), (2.6, -1.7), (-2.6, 3.7), (2.6, 3.7)],
                    0.5,
                )),
            ],
        ),
        icon("clock-alert", Time, &["overdue", "late", "deadline"], {
            let mut parts = placed(
                vec![body(ring(0.0, 0.0, 8.6)), hands(0.0, 0.0, 8.6)],
                0.82,
                -2.0,
                0.0,
            );
            parts.push(line(&[(8.2, -6.6), (8.2, 1.8)]));
            parts.push(dot(8.2, 6.0, 1.3));
            parts
        }),
        icon(
            "time-zone",
            Time,
            &["time zone", "world clock", "utc"],
            with_badge(
                vec![
                    body(ring(0.0, 0.0, 8.6)),
                    cut(line(&[(-8.6, 0.0), (8.6, 0.0)])),
                    of_kind(
                        (0..40)
                            .map(|i| {
                                let a = (i as f32 * 9.0).to_radians();
                                (3.7 * a.cos(), 8.6 * a.sin())
                            })
                            .collect(),
                        true,
                        Kind::Cut,
                    ),
                ],
                clock_badge(),
            ),
        ),
    ]
}
