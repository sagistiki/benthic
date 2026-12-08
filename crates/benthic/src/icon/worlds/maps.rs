//! Maps, travel and transport (world 17), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Vehicles are seen from the front (car, bus, train) or the side (bike, ship), never in
//! perspective. The pin is the kit's `pin`.

use super::{arrow_head, icon};
use crate::icon::Group::Maps;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, line, outline, placed, ring, rrect, soft, turned,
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

/// The kit's `pin` outline: a round head over a point.
fn tear(cy: f32, r: f32, tip: f32, round: f32) -> Vec<Pt> {
    let open = (r / (tip - cy).abs()).acos().to_degrees();
    let toward = if cy < tip { 90.0 } else { -90.0 };
    let mut pts = arc(0.0, cy, r, toward + open, toward + 360.0 - open);
    pts.push((0.0, tip));
    soft(&pts, round, true)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon(
            "navigate",
            Maps,
            &["navigation", "heading", "gps", "arrow"],
            // An arrowhead notched at its tail, turned to point up and to the right.
            placed(
                vec![turned(
                    body(soft(
                        &[(0.0, -9.2), (7.2, 8.0), (0.0, 4.2), (-7.2, 8.0)],
                        1.3,
                        true,
                    )),
                    45.0,
                )],
                1.0,
                1.1,
                -1.1,
            ),
        ),
        icon(
            "route",
            Maps,
            &["route", "path", "trip", "waypoints"],
            // From a small circle at the bottom left, a winding road to a pin at the top right.
            {
                let mut road = vec![(-4.8, 7.0), (4.4, 7.0)];
                road.extend(arc(4.4, 3.8, 3.2, 90.0, -90.0).into_iter().skip(1));
                road.push((-4.4, 0.6));
                road.extend(arc(-4.4, -2.6, 3.2, 90.0, 270.0).into_iter().skip(1));
                road.push((0.8, -5.8));
                let mut parts = vec![
                    outline(ring(-6.8, 7.0, 2.0)),
                    of_kind(road, false, Kind::Line),
                ];
                parts.extend(placed(
                    vec![
                        body(tear(-2.6, 6.0, 9.0, 2.0)),
                        of_kind(ring(0.0, -2.6, 2.0), true, Kind::CutDot),
                    ],
                    0.46,
                    6.0,
                    -5.6,
                ));
                parts
            },
        ),
        icon(
            "directions",
            Maps,
            &["directions", "turn", "way"],
            // A road sign turned on its corner, with a right turn in it.
            vec![
                body(soft(
                    &[(0.0, -9.6), (9.6, 0.0), (0.0, 9.6), (-9.6, 0.0)],
                    2.2,
                    true,
                )),
                cut(bend(&[(-2.6, 4.4), (-2.6, -0.6), (2.6, -0.6)], 1.6)),
                cut(arrow_head((3.4, -0.6), (1.0, 0.0), 2.2)),
            ],
        ),
        icon(
            "car",
            Maps,
            &["car", "drive", "vehicle"],
            // From the front: the cabin over a wide body, two lights, two wheels below.
            vec![
                body(soft(
                    &[
                        (-4.6, -7.8),
                        (4.6, -7.8),
                        (6.4, -2.0),
                        (8.8, -1.2),
                        (8.8, 5.2),
                        (-8.8, 5.2),
                        (-8.8, -1.2),
                        (-6.4, -2.0),
                    ],
                    1.4,
                    true,
                )),
                cut(line(&[(-6.4, -2.0), (6.4, -2.0)])),
                of_kind(ring(-5.2, 1.7, 1.25), true, Kind::CutDot),
                of_kind(ring(5.2, 1.7, 1.25), true, Kind::CutDot),
                line(&[(-6.0, 5.2), (-6.0, 8.6)]),
                line(&[(6.0, 5.2), (6.0, 8.6)]),
            ],
        ),
        icon(
            "bus",
            Maps,
            &["bus", "transit", "public transport"],
            // From the front: tall and square, a wide windshield, two wheels below.
            vec![
                body(rrect(-7.4, -9.2, 14.8, 15.8, 2.6)),
                of_kind(rrect(-4.8, -6.4, 9.6, 5.6, 1.2), true, Kind::Cut),
                of_kind(ring(-3.8, 3.0, 1.15), true, Kind::CutDot),
                of_kind(ring(3.8, 3.0, 1.15), true, Kind::CutDot),
                line(&[(-4.6, 6.6), (-4.6, 9.2)]),
                line(&[(4.6, 6.6), (4.6, 9.2)]),
            ],
        ),
        icon(
            "train",
            Maps,
            &["train", "rail", "metro", "tram"],
            // From the front: a rounded top, a window, two lights, rails spreading below.
            vec![
                body(rrect(-6.8, -9.2, 13.6, 15.2, 4.4)),
                of_kind(rrect(-4.2, -5.8, 8.4, 4.6, 1.0), true, Kind::Cut),
                of_kind(ring(-3.2, 2.6, 1.15), true, Kind::CutDot),
                of_kind(ring(3.2, 2.6, 1.15), true, Kind::CutDot),
                line(&[(-3.6, 7.2), (-5.4, 9.6)]),
                line(&[(3.6, 7.2), (5.4, 9.6)]),
            ],
        ),
        icon(
            "airplane",
            Maps,
            &["plane", "flight", "travel", "airplane mode"],
            // Seen from above, nose up, then turned to point up and to the right.
            vec![turned(
                body(soft(
                    &[
                        (0.0, -9.8),
                        (1.4, -7.6),
                        (1.4, -2.6),
                        (9.0, 1.6),
                        (9.0, 3.4),
                        (1.4, 1.4),
                        (1.4, 5.6),
                        (3.8, 7.6),
                        (3.8, 9.0),
                        (0.0, 8.0),
                        (-3.8, 9.0),
                        (-3.8, 7.6),
                        (-1.4, 5.6),
                        (-1.4, 1.4),
                        (-9.0, 3.4),
                        (-9.0, 1.6),
                        (-1.4, -2.6),
                        (-1.4, -7.6),
                    ],
                    0.7,
                    true,
                )),
                45.0,
            )],
        ),
        icon(
            "bike",
            Maps,
            &["bike", "bicycle", "cycling"],
            // From the side: two wheels, the frame between them, a seat and a handlebar.
            vec![
                outline(ring(-5.6, 3.6, 3.8)),
                outline(ring(5.6, 3.6, 3.8)),
                bend(&[(-5.6, 3.6), (-2.6, -2.4), (3.6, -2.4), (5.6, 3.6)], 0.6),
                bend(&[(-2.6, -2.4), (0.2, 3.6), (-5.6, 3.6)], 0.6),
                line(&[(-4.0, -4.8), (-1.6, -4.8)]),
                line(&[(-2.6, -2.4), (-2.9, -4.8)]),
                bend(&[(3.6, -2.4), (2.8, -5.6), (4.8, -5.6)], 0.6),
            ],
        ),
        icon("walk", Maps, &["walk", "pedestrian", "on foot"], {
            // A walker as a sign pictogram (his pick of three): head and limbs as round-ended bands, filled in both styles.
            let cap = |a: Pt, b: Pt, r: f32| -> Part {
                let ang = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
                let mut pts = arc(b.0, b.1, r, ang - 90.0, ang + 90.0);
                pts.extend(arc(a.0, a.1, r, ang + 90.0, ang + 270.0));
                of_kind(pts, true, Kind::Dot)
            };
            vec![
                of_kind(ring(2.2, -7.4, 2.2), true, Kind::Dot),
                cap((1.2, -3.6), (-0.6, 2.0), 1.7),
                cap((-0.6, 2.0), (2.0, 5.2), 1.2),
                cap((2.0, 5.2), (2.6, 9.0), 1.2),
                cap((-0.6, 2.0), (-3.0, 5.4), 1.2),
                cap((-3.0, 5.4), (-6.0, 8.0), 1.2),
                cap((1.0, -3.0), (3.6, -0.6), 1.0),
                cap((3.6, -0.6), (6.0, -1.6), 1.0),
                cap((0.6, -2.6), (-2.2, -0.8), 1.0),
                cap((-2.2, -0.8), (-3.6, 1.6), 1.0),
            ]
        }),
        icon(
            "ship",
            Maps,
            &["ship", "boat", "ferry", "cruise"],
            vec![
                // A ship from the side, no water (his pick of three): a big hull with portholes, a small cabin and funnel.
                body(soft(
                    &[(-9.6, -0.8), (9.8, -0.8), (6.8, 6.4), (-7.6, 6.4)],
                    1.4,
                    true,
                )),
                of_kind(ring(-4.0, 2.6, 1.0), true, Kind::CutDot),
                of_kind(ring(0.0, 2.6, 1.0), true, Kind::CutDot),
                of_kind(ring(4.0, 2.6, 1.0), true, Kind::CutDot),
                body(rrect(-5.6, -5.8, 8.4, 3.6, 1.0)),
                body(rrect(-2.6, -9.4, 2.8, 2.4, 0.8)),
            ],
        ),
        icon(
            "luggage",
            Maps,
            &["suitcase", "travel", "trip", "luggage"],
            // An upright suitcase: a handle on top, two straps, two small wheels.
            vec![
                bend(&[(-2.4, -5.4), (-2.4, -8.8), (2.4, -8.8), (2.4, -5.4)], 1.2),
                body(rrect(-6.2, -5.4, 12.4, 12.8, 2.4)),
                cut(line(&[(-2.4, -2.2), (-2.4, 4.2)])),
                cut(line(&[(2.4, -2.2), (2.4, 4.2)])),
                dot(-3.6, 9.0, 1.2),
                dot(3.6, 9.0, 1.2),
            ],
        ),
        icon(
            "bed",
            Maps,
            &["hotel", "bed", "sleep", "stay"],
            // From the side: a headboard on the left, a mattress with a pillow on it, legs.
            vec![
                line(&[(-9.2, -6.8), (-9.2, 8.6)]),
                body(rrect(-9.2, -0.6, 18.4, 5.4, 1.6)),
                body(rrect(-6.4, -5.0, 5.6, 2.8, 1.2)),
                line(&[(8.0, 4.8), (8.0, 8.6)]),
            ],
        ),
        icon(
            "utensils",
            Maps,
            &["restaurant", "food", "dining", "eat"],
            // A fork and a knife, upright, side by side.
            vec![
                bend(
                    &[(-8.6, -9.6), (-8.6, -4.0), (-2.6, -4.0), (-2.6, -9.6)],
                    2.4,
                ),
                line(&[(-5.6, -9.6), (-5.6, 9.6)]),
                body(soft(
                    &[
                        (8.2, -9.6),
                        (8.2, 2.4),
                        (4.2, 2.4),
                        (4.2, -4.2),
                        (6.0, -8.4),
                    ],
                    1.4,
                    true,
                )),
                line(&[(7.0, 2.4), (7.0, 9.6)]),
            ],
        ),
    ]
}
