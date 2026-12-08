//! Commerce (world 16), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Carts and cards are the kit's `cart` and `card`. Something added to one (a plus, a renewal
//! arrow) is a badge in a clear place of its own, as on `calendar-clock`.

use super::{arrow_head, clear, icon};
use crate::icon::Group::Commerce;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, heart_pts, line, placed, ring, rrect, soft,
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

/// Points along an ellipse, from `from` to `to` degrees.
fn ell(cx: f32, cy: f32, rx: f32, ry: f32, from: f32, to: f32) -> Vec<Pt> {
    let steps = (((to - from).abs() / 9.0).ceil() as usize).max(2);
    (0..=steps)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / steps as f32).to_radians();
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// A paper slip with a zigzag bottom edge.
fn slip() -> Vec<Pt> {
    let mut pts = arc(-4.6, -7.0, 2.2, 180.0, 270.0);
    pts.extend(arc(4.6, -7.0, 2.2, 270.0, 360.0));
    pts.extend([
        (6.8, 8.8),
        (4.5, 6.8),
        (2.25, 8.8),
        (0.0, 6.8),
        (-2.25, 8.8),
        (-4.5, 6.8),
        (-6.8, 8.8),
    ]);
    soft(&pts, 0.6, true)
}

/// The kit's `cart`.
fn cart() -> Vec<Part> {
    vec![
        bend(
            &[
                (-9.4, -7.6),
                (-7.0, -7.6),
                (-4.6, 3.4),
                (6.0, 3.4),
                (8.2, -4.2),
                (-6.2, -4.2),
            ],
            1.2,
        ),
        dot(-3.6, 7.4, 1.5),
        dot(5.2, 7.4, 1.5),
    ]
}

/// The kit's `card`.
fn card() -> Vec<Part> {
    vec![
        body(rrect(-9.2, -6.4, 18.4, 12.8, 2.8)),
        cut(line(&[(-9.2, -2.2), (9.2, -2.2)])),
        cut(line(&[(-5.6, 2.6), (-2.2, 2.6)])),
    ]
}

/// A plus of arms `arm` at `cx, cy`.
fn plus(cx: f32, cy: f32, arm: f32) -> Vec<Part> {
    vec![
        line(&[(cx - arm, cy), (cx + arm, cy)]),
        line(&[(cx, cy - arm), (cx, cy + arm)]),
    ]
}

/// The kit's `refresh`, small, at `cx, cy`.
fn refresh_badge(cx: f32, cy: f32) -> Vec<Part> {
    placed(
        vec![
            of_kind(arc(0.0, 0.0, 7.6, -30.0, -330.0), false, Kind::Line),
            bend(&[(7.4, -8.8), (7.4, -3.6), (2.2, -3.6)], 1.3),
        ],
        0.42,
        cx,
        cy,
    )
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon(
            "receipt",
            Commerce,
            &["receipt", "invoice", "bill", "order"],
            vec![
                body(slip()),
                cut(line(&[(-3.4, -4.4), (3.4, -4.4)])),
                cut(line(&[(-3.4, -0.9), (3.4, -0.9)])),
                cut(line(&[(-3.4, 2.6), (0.8, 2.6)])),
            ],
        ),
        icon(
            "coins",
            Commerce,
            &["credits", "coins", "tokens", "balance"],
            // Three coins stacked, seen at a slant: the top face and two rims below it.
            {
                let (rx, ry) = (7.6, 3.4);
                let mut stack = ell(0.0, -4.6, rx, ry, 180.0, 360.0);
                stack.extend(ell(0.0, 4.4, rx, ry, 0.0, 180.0));
                vec![
                    body(stack),
                    cut(of_kind(
                        ell(0.0, -4.6, rx, ry, 0.0, 180.0),
                        false,
                        Kind::Line,
                    )),
                    cut(of_kind(
                        ell(0.0, -1.6, rx, ry, 0.0, 180.0),
                        false,
                        Kind::Line,
                    )),
                    cut(of_kind(
                        ell(0.0, 1.4, rx, ry, 0.0, 180.0),
                        false,
                        Kind::Line,
                    )),
                ]
            },
        ),
        icon(
            "banknote",
            Commerce,
            &["money", "cash", "price", "payment"],
            vec![
                body(rrect(-9.6, -6.0, 19.2, 12.0, 2.4)),
                of_kind(ring(0.0, 0.0, 2.6), true, Kind::Cut),
                of_kind(ring(-5.9, 0.0, 1.1), true, Kind::CutDot),
                of_kind(ring(5.9, 0.0, 1.1), true, Kind::CutDot),
            ],
        ),
        icon(
            "store",
            Commerce,
            &["shop", "store", "marketplace", "extensions"],
            // A scalloped awning over a shop front with a door.
            {
                let mut awning = vec![(-8.2, -8.8), (8.2, -8.8)];
                for k in 0..4 {
                    let cx = 7.05 - 4.7 * k as f32;
                    // Each scallop an arc of 120°, meeting the next at a soft point.
                    let r = 2.35 / 30.0_f32.to_radians().cos();
                    awning.extend(
                        arc(cx, -4.2 - r * 0.5, r, 30.0, 150.0)
                            .into_iter()
                            .skip(if k == 0 { 0 } else { 1 }),
                    );
                }
                vec![
                    body(soft(&awning, 0.8, true)),
                    bend(&[(-7.4, 0.6), (-7.4, 8.6), (7.4, 8.6), (7.4, 0.6)], 1.6),
                    bend(&[(-2.4, 8.6), (-2.4, 3.6), (2.4, 3.6), (2.4, 8.6)], 0.8),
                ]
            },
        ),
        icon(
            "truck",
            Commerce,
            &["shipping", "delivery", "freight"],
            vec![
                body(rrect(-9.6, -6.8, 11.6, 11.0, 1.8)),
                body(soft(
                    &[(3.4, -3.0), (6.6, -3.0), (9.6, 0.8), (9.6, 4.2), (3.4, 4.2)],
                    1.2,
                    true,
                )),
                clear(ring(-5.2, 6.0, 3.6)),
                clear(ring(5.6, 6.0, 3.6)),
                body(ring(-5.2, 6.0, 2.2)),
                body(ring(5.6, 6.0, 2.2)),
            ],
        ),
        icon(
            "parcel",
            Commerce,
            &["package", "box", "parcel", "order"],
            // A closed box in three-quarter view, a band of tape across its top and down its front.
            vec![
                body(soft(
                    &[
                        (-8.6, -2.2),
                        (-3.6, -7.6),
                        (8.6, -7.6),
                        (8.6, 3.4),
                        (3.4, 8.6),
                        (-8.6, 8.6),
                    ],
                    1.4,
                    true,
                )),
                cut(line(&[(-8.6, -2.2), (3.4, -2.2), (8.6, -7.6)])),
                cut(line(&[(3.4, -2.2), (3.4, 8.6)])),
                cut(line(&[(-2.6, 1.6), (-2.6, -2.2), (2.6, -7.6)])),
            ],
        ),
        icon(
            "seal-percent",
            Commerce,
            &["discount", "sale", "offer", "promo"],
            {
                let rosette: Vec<Pt> = (0..96)
                    .map(|i| {
                        let t = i as f32 / 96.0 * std::f32::consts::TAU;
                        let r = 8.0 + 0.9 * (12.0 * t).cos();
                        (r * t.cos(), r * t.sin())
                    })
                    .collect();
                vec![
                    body(rosette),
                    of_kind(ring(-2.5, -2.5, 1.3), true, Kind::CutDot),
                    of_kind(ring(2.5, 2.5, 1.3), true, Kind::CutDot),
                    cut(line(&[(3.0, -3.0), (-3.0, 3.0)])),
                ]
            },
        ),
        icon("cart-plus", Commerce, &["add to cart", "buy"], {
            let mut parts = cart();
            parts.push(clear(ring(6.0, -6.2, 4.2)));
            parts.extend(plus(6.0, -6.2, 2.6));
            parts
        }),
        icon(
            "card-plus",
            Commerce,
            &["add card", "new payment method"],
            {
                let mut parts = placed(card(), 0.9, -1.0, -1.8);
                parts.push(clear(ring(5.6, 5.4, 4.8)));
                parts.extend(plus(5.6, 5.4, 2.8));
                parts
            },
        ),
        icon(
            "barcode",
            Commerce,
            &["barcode", "sku", "product code", "upc"],
            {
                // Bars of two widths, read left to right: thin ones are lines, wide ones fills.
                let mut parts = Vec::new();
                for (x, wide) in [
                    (-7.7, false),
                    (-4.5, true),
                    (-1.3, false),
                    (1.3, false),
                    (4.5, true),
                    (7.7, false),
                ] {
                    parts.push(if wide {
                        fill(rrect(x - 0.6, -6.4, 1.2, 12.8, 0.5))
                    } else {
                        line(&[(x, -7.0), (x, 7.0)])
                    });
                }
                parts
            },
        ),
        icon(
            "donate",
            Commerce,
            &["donate", "sponsor", "support", "tip"],
            // An open hand, palm up, its thumb raised, a heart floating above it.
            {
                let mut parts = vec![body(soft(
                    &[
                        (-9.6, 2.8),
                        (-5.0, 2.8),
                        (-2.6, 0.8),
                        (-1.0, 0.0),
                        (0.0, 1.0),
                        (-1.6, 3.4),
                        (7.6, 3.4),
                        (9.2, 4.9),
                        (7.6, 6.4),
                        (0.0, 6.4),
                        (-3.0, 8.4),
                        (-9.6, 8.4),
                    ],
                    0.7,
                    true,
                ))];
                parts.extend(placed(
                    vec![body(heart_pts(4.7, 4.25, -2.7, 8.6, 3.4, 1.3))],
                    0.5,
                    2.6,
                    -5.9,
                ));
                parts
            },
        ),
        icon(
            "subscription",
            Commerce,
            &["subscription", "recurring", "renew", "plan"],
            {
                let mut parts = placed(card(), 0.9, -1.0, -1.8);
                parts.push(clear(ring(5.6, 5.4, 4.8)));
                parts.extend(refresh_badge(5.6, 5.4));
                parts
            },
        ),
        icon(
            "bank",
            Commerce,
            &["bank", "payout", "transfer", "institution"],
            {
                let mut parts = vec![
                    body(soft(&[(0.0, -9.2), (9.2, -4.4), (-9.2, -4.4)], 1.2, true)),
                    line(&[(-9.2, 7.6), (9.2, 7.6)]),
                ];
                for x in [-6.0, -2.0, 2.0, 6.0] {
                    parts.push(line(&[(x, -1.4), (x, 4.6)]));
                }
                parts
            },
        ),
        icon(
            "calculator",
            Commerce,
            &["calculator", "cost", "estimate", "math"],
            {
                let mut parts = vec![
                    body(rrect(-7.2, -9.2, 14.4, 18.4, 2.6)),
                    of_kind(rrect(-3.8, -6.0, 7.6, 3.0, 0.8), true, Kind::Cut),
                ];
                for y in [1.0, 3.8, 6.6] {
                    for x in [-3.4, 0.0, 3.4] {
                        parts.push(of_kind(ring(x, y, 0.95), true, Kind::CutDot));
                    }
                }
                parts
            },
        ),
        icon(
            "refund",
            Commerce,
            &["refund", "return", "money back"],
            // A receipt with a return arrow across it, bending back to the left.
            vec![
                body(slip()),
                cut(of_kind(
                    {
                        let mut p = vec![(2.6, 4.2)];
                        p.extend(arc(0.2, -0.2, 2.4, 0.0, -90.0).into_iter().skip(1));
                        p.push((-2.4, -2.6));
                        p
                    },
                    false,
                    Kind::Line,
                )),
                cut(arrow_head((-3.0, -2.6), (-1.0, 0.0), 2.0)),
            ],
        ),
        icon(
            "gem",
            Commerce,
            &["premium", "pro", "paid", "upgrade"],
            vec![
                body(soft(
                    &[
                        (-4.6, -7.4),
                        (4.6, -7.4),
                        (9.0, -2.4),
                        (0.0, 8.6),
                        (-9.0, -2.4),
                    ],
                    1.2,
                    true,
                )),
                cut(line(&[(-8.6, -2.4), (8.6, -2.4)])),
                cut(line(&[(-1.6, -7.2), (-3.0, -2.4)])),
                cut(line(&[(1.6, -7.2), (3.0, -2.4)])),
                cut(line(&[(-3.0, -2.4), (0.0, 6.6)])),
                cut(line(&[(3.0, -2.4), (0.0, 6.6)])),
            ],
        ),
        icon(
            "briefcase",
            Commerce,
            &["work", "business", "job", "portfolio"],
            vec![
                bend(&[(-3.4, -4.4), (-3.4, -8.0), (3.4, -8.0), (3.4, -4.4)], 1.4),
                body(rrect(-9.4, -4.4, 18.8, 13.0, 2.6)),
                cut(line(&[(-9.4, 1.4), (9.4, 1.4)])),
            ],
        ),
    ]
}
