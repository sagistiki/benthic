//! Weather and nature (world 18), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Clouds are the kit's `cloud`, placed as the kit's `rain` places it; something behind a
//! cloud is hidden by it, as on `cloud-sun`. The moon is the kit's `moon`.

use super::{arrow_to, clear, cloud_pts, icon, quad};
use crate::icon::Group::Weather;
use crate::icon::geometry::{arc, body, dot, line, moon_pts, placed, ring, soft};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

/// The kit's cloud where `rain` puts it, over room for what falls from it.
fn rain_cloud() -> Vec<Part> {
    placed(vec![body(cloud_pts())], 0.82, 0.0, -2.8)
}

/// A cloud that hides what is behind it.
fn covering(parts: Vec<Part>) -> Vec<Part> {
    parts
        .into_iter()
        .map(|part| Part {
            kind: Kind::Cover,
            ..part
        })
        .collect()
}

/// A line along `y` from `x0` to `x1`, curling back over itself at its right end, up
/// (`up`) or down.
fn curl(x0: f32, x1: f32, y: f32, r: f32, up: bool) -> Part {
    let mut pts = vec![(x0, y)];
    if up {
        pts.extend(arc(x1, y - r, r, 90.0, -200.0));
    } else {
        pts.extend(arc(x1, y + r, r, -90.0, 200.0));
    }
    of_kind(pts, false, Kind::Line)
}

/// A leaf from `a` to `b`, `w` wide at its middle: two curves, eased at the tips.
fn leaf(a: Pt, b: Pt, w: f32) -> Vec<Pt> {
    let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt();
    let (px, py) = (-dy / len * w, dx / len * w);
    let mut pts = quad(a, (mx + px, my + py), b, 0.0, 1.0).points;
    pts.extend(
        quad(b, (mx - px, my - py), a, 0.0, 1.0)
            .points
            .into_iter()
            .skip(1),
    );
    pts.pop();
    soft(&pts, 0.7, true)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        icon("sunset", Weather, &["sunset", "dusk", "evening"], {
            // The kit's `sunrise`, its top ray turned into an arrow going down.
            let mut parts = arrow_to((0.0, -9.6), (0.0, -3.2), 2.2);
            parts.extend([
                line(&[(-8.2, -3.6), (-6.4, -1.8)]),
                line(&[(8.2, -3.6), (6.4, -1.8)]),
                body(soft(
                    &{
                        let mut h = arc(0.0, 4.2, 4.8, 180.0, 360.0);
                        h.insert(0, (-4.8, 4.2));
                        h
                    },
                    0.6,
                    true,
                )),
                line(&[(-9.2, 4.2), (9.2, 4.2)]),
                line(&[(-4.6, 8.0), (4.6, 8.0)]),
            ]);
            parts
        }),
        icon("cloud-moon", Weather, &["night", "cloudy night"], {
            // As `cloud-sun`, with the moon in place of the sun.
            let mut parts = placed(vec![body(moon_pts())], 0.46, 4.6, -5.4);
            parts.extend(covering(placed(vec![body(cloud_pts())], 0.8, -1.2, 2.2)));
            parts
        }),
        icon("clouds", Weather, &["overcast", "cloudy"], {
            // A small cloud behind and up to the right of a larger one.
            let mut parts = placed(vec![body(cloud_pts())], 0.56, 4.4, -4.8);
            parts.extend(covering(placed(vec![body(cloud_pts())], 0.8, -1.4, 2.4)));
            parts
        }),
        icon(
            "drizzle",
            Weather,
            &["drizzle", "light rain", "showers"],
            // As the kit's `rain`, its drops broken into dots.
            {
                let mut parts = rain_cloud();
                for x in [-4.0, 0.2, 4.4] {
                    parts.push(dot(x, 6.2, 1.05));
                    parts.push(dot(x - 0.8, 9.0, 1.05));
                }
                parts
            },
        ),
        icon("storm", Weather, &["storm", "thunder", "lightning"], {
            // The kit's `bolt` at half size, filled, coming out of the cloud in a clear place
            // of its own.
            let bolt = [
                (1.4, 1.1),
                (-2.5, 6.4),
                (0.4, 6.4),
                (-0.2, 10.1),
                (3.7, 4.8),
                (0.8, 4.8),
            ];
            let (cx, cy) = (0.6_f32, 5.6_f32);
            // The bolt's room, grown around its middle; its bottom tip, below the cloud, stays put.
            let room: Vec<Pt> = bolt
                .iter()
                .map(|&(x, y)| {
                    if y > 10.0 {
                        (x, y + 0.2)
                    } else {
                        (cx + (x - cx) * 1.55, cy + (y - cy) * 1.55)
                    }
                })
                .collect();
            let mut parts = rain_cloud();
            parts.push(clear(soft(&room, 1.2, true)));
            parts.push(of_kind(soft(&bolt, 0.9, true), true, Kind::Dot));
            parts
        }),
        icon(
            "wind",
            Weather,
            &["wind", "breeze", "air", "force"],
            vec![
                curl(-9.4, 2.0, -4.8, 2.4, true),
                line(&[(-9.4, 0.0), (7.0, 0.0)]),
                curl(-9.4, 4.0, 4.8, 2.4, false),
            ],
        ),
        icon(
            "tornado",
            Weather,
            &["vortex", "twister", "swirl", "turbulence"],
            // Lines stacked into a funnel, each shorter and a little shifted.
            [
                (-8.4, 0.0, 9.0),
                (-4.8, 0.8, 7.0),
                (-1.2, 1.4, 5.0),
                (2.4, 1.0, 3.2),
                (6.0, 0.2, 1.4),
            ]
            .iter()
            .map(|&(y, cx, half)| line(&[(cx - half, y), (cx + half, y)]))
            .collect(),
        ),
        icon(
            "flower",
            Weather,
            &["flower", "macro", "bloom", "spring"],
            // Five round petals joined into one outline, a round middle cut in it.
            {
                let (d, r) = (5.0_f32, 3.4_f32);
                // Where a petal meets the next: on the line halfway between their centres.
                let half = 36.0_f32.to_radians();
                let rho = d * half.cos() + (r * r - d * d * half.sin().powi(2)).sqrt();
                let mut outline = Vec::new();
                for k in 0..5 {
                    let t = (-90.0 + 72.0 * k as f32).to_radians();
                    let (cx, cy) = (d * t.cos(), d * t.sin());
                    let meet = |off: f32| {
                        let (x, y) = (rho * (t + off).cos(), rho * (t + off).sin());
                        (y - cy).atan2(x - cx).to_degrees()
                    };
                    let (from, mut to) = (meet(-half), meet(half));
                    if to < from {
                        to += 360.0;
                    }
                    let petal = arc(cx, cy, r, from, to);
                    // Each petal starts where the last one ended: keep that point once.
                    outline.extend(petal.into_iter().skip(if k == 0 { 0 } else { 1 }));
                }
                outline.pop();
                vec![
                    body(soft(&outline, 0.6, true)),
                    of_kind(ring(0.0, 0.0, 2.0), true, Kind::Cut),
                ]
            },
        ),
        icon(
            "sprout",
            Weather,
            &["sprout", "grow", "beginner", "seedling"],
            vec![
                line(&[(0.0, 8.6), (0.0, -0.4)]),
                body(leaf((0.0, -0.4), (-7.6, -5.0), 2.4)),
                body(leaf((0.0, -1.8), (7.0, -8.4), 2.4)),
                line(&[(-6.0, 8.6), (6.0, 8.6)]),
            ],
        ),
        icon(
            "sun-moon",
            Weather,
            &["theme", "auto", "light dark", "appearance"],
            // The left half a sun with its rays, the right half a crescent.
            {
                let mut half = arc(-0.8, 0.0, 4.4, 90.0, 270.0);
                half.push((-0.8, -4.4));
                // A crescent: the outer arc, then a flatter arc back, their tips blunt.
                let mut crescent = arc(0.6, 0.0, 9.0, -78.0, 78.0);
                crescent.extend((0..=16).map(|i| {
                    let a = (78.0 - 156.0 * i as f32 / 16.0).to_radians();
                    (0.6 + 4.0 * a.cos(), 8.0 * a.sin())
                }));
                let mut parts = vec![
                    body(soft(&half, 0.6, true)),
                    body(soft(&crescent, 1.0, true)),
                ];
                for deg in [112.5_f32, 157.5, 202.5, 247.5] {
                    let (s, c) = deg.to_radians().sin_cos();
                    parts.push(line(&[
                        (-0.8 + 6.6 * c, 6.6 * s),
                        (-0.8 + 9.0 * c, 9.0 * s),
                    ]));
                }
                parts
            },
        ),
    ]
}
