//! The icons drawn after the first 256, one file per world, each from its row of
//! `docs/icons/catalogue.md`.

mod ai;
mod arrows;
mod audio;
mod code;
mod commerce;
mod data;
mod design;
mod devices;
mod files;
mod interface;
mod maps;
mod paint;
mod people;
mod playback;
mod security;
mod stage;
mod status;
mod text;
mod three_d;
mod time;
mod video;
mod weather;

use super::geometry::{bend, dot, line, outline, ring, rrect, soft, turned};
use super::{Group, IconDef, Kind, Part};

/// A new icon: its name, world, search words and drawing.
#[allow(dead_code)]
pub(crate) fn icon(
    name: &'static str,
    group: Group,
    words: &'static [&'static str],
    parts: Vec<Part>,
) -> IconDef {
    IconDef {
        name,
        group,
        words,
        parts,
    }
}

/// Every icon of the worlds, in the order they were approved.
pub(crate) fn all() -> Vec<IconDef> {
    let mut every = Vec::new();
    every.extend(design::icons());
    every.extend(paint::icons());
    every.extend(interface::icons());
    every.extend(arrows::icons());
    every.extend(files::icons());
    every.extend(text::icons());
    every.extend(video::icons());
    every.extend(audio::icons());
    every.extend(three_d::icons());
    every.extend(code::icons());
    every.extend(stage::icons());
    every.extend(ai::icons());
    every.extend(data::icons());
    every.extend(people::icons());
    every.extend(devices::icons());
    every.extend(security::icons());
    every.extend(time::icons());
    every.extend(commerce::icons());
    every.extend(maps::icons());
    every.extend(weather::icons());
    every.extend(status::icons());
    every.extend(playback::icons());
    every
}

// ---- Drawing helpers shared by the worlds

/// A node of a path: a small filled square, as `bezier` draws it.
pub(crate) fn node(cx: f32, cy: f32) -> Part {
    Part {
        points: rrect(cx - 1.7, cy - 1.7, 3.4, 3.4, 0.9),
        closed: true,
        kind: Kind::Dot,
    }
}

/// A node not selected, or an open end: a small square outline.
pub(crate) fn hollow(cx: f32, cy: f32) -> Part {
    outline(rrect(cx - 1.6, cy - 1.6, 3.2, 3.2, 0.9))
}

/// An open path along a quadratic curve.
pub(crate) fn quad(a: (f32, f32), c: (f32, f32), b: (f32, f32), from: f32, to: f32) -> Part {
    let points = (0..=20)
        .map(|i| {
            let t = from + (to - from) * i as f32 / 20.0;
            let u = 1.0 - t;
            (
                u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
            )
        })
        .collect();
    Part {
        points,
        closed: false,
        kind: Kind::Line,
    }
}

/// An arrowhead whose tip is at `tip`, pointing along `dir` (a unit vector).
pub(crate) fn head(tip: (f32, f32), dir: (f32, f32), size: f32) -> Part {
    let (px, py) = (-dir.1, dir.0);
    bend(
        &[
            (
                tip.0 - dir.0 * size + px * size * 0.85,
                tip.1 - dir.1 * size + py * size * 0.85,
            ),
            tip,
            (
                tip.0 - dir.0 * size - px * size * 0.85,
                tip.1 - dir.1 * size - py * size * 0.85,
            ),
        ],
        0.9,
    )
}

/// A closed shape of the colour behind the icon (`Kind::Clear`): a hole in what is under it.
pub(crate) fn clear(points: Vec<(f32, f32)>) -> Part {
    Part {
        points,
        closed: true,
        kind: Kind::Clear,
    }
}

/// `n` points evenly along a closed path.
pub(crate) fn along(points: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    let m = points.len();
    let seg = |i: usize| {
        let (a, b) = (points[i], points[(i + 1) % m]);
        (b.0 - a.0).hypot(b.1 - a.1)
    };
    let total: f32 = (0..m).map(seg).sum();
    let mut out = Vec::new();
    let (mut i, mut walked) = (0, 0.0);
    for k in 0..n {
        let want = total * k as f32 / n as f32;
        while walked + seg(i) < want {
            walked += seg(i);
            i = (i + 1) % m;
        }
        let (a, b) = (points[i], points[(i + 1) % m]);
        let t = (want - walked) / seg(i).max(1e-6);
        out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
    }
    out
}

/// A closed path drawn as dashes: up to `n` dashes, leaving enough gap (`>= 3.5` grid units)
/// that the round caps of solid strokes (`<= 2.3`) never weld the dashes into a continuous line.
pub(crate) fn dashed(points: &[(f32, f32)], n: usize, share: f32) -> Vec<Part> {
    if points.len() <= 2 {
        return dashed_open(points, n, share);
    }
    let m = points.len();
    let total: f32 = (0..m)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % m]);
            (b.0 - a.0).hypot(b.1 - a.1)
        })
        .sum();
    let min_gap = 3.5_f32;
    let min_stride = 5.2_f32;
    let n_eff = n.min(((total / min_stride).floor() as usize).max(3));
    let stride = total / n_eff as f32;
    let eff_share = ((stride - min_gap).max(1.2) / stride).clamp(0.22, share);
    let steps = 16usize;
    let marks = along(points, n_eff * steps);
    (0..n_eff)
        .map(|k| {
            let from = k * steps;
            let to = from + ((steps as f32 * eff_share).round() as usize).max(1);
            line(&marks[from..=to.min(marks.len() - 1)])
        })
        .collect()
}

/// An open polyline drawn as `n` dashes without wrapping back from end to start,
/// preserving clear gaps in solid mode.
pub(crate) fn dashed_open(points: &[(f32, f32)], n: usize, share: f32) -> Vec<Part> {
    if points.len() < 2 || n == 0 {
        return Vec::new();
    }
    let m = points.len() - 1;
    let segs: Vec<f32> = (0..m)
        .map(|i| (points[i + 1].0 - points[i].0).hypot(points[i + 1].1 - points[i].1))
        .collect();
    let total: f32 = segs.iter().sum();
    if total < 1e-4 {
        return Vec::new();
    }
    let min_gap = 3.4_f32;
    let max_n = (((total + min_gap) / (min_gap + 1.4)).floor() as usize).max(2);
    let n_eff = n.min(max_n);
    let gap = min_gap.max((total / n_eff as f32) * (1.0 - share));
    let dash = ((total - gap * (n_eff - 1) as f32) / n_eff as f32).max(1.0);
    let at = |dist: f32| -> (f32, f32) {
        let d = dist.clamp(0.0, total);
        let mut walked = 0.0;
        for (i, &len) in segs.iter().enumerate() {
            if walked + len >= d || i + 1 == m {
                let t = ((d - walked) / len.max(1e-6)).clamp(0.0, 1.0);
                return (
                    points[i].0 + (points[i + 1].0 - points[i].0) * t,
                    points[i].1 + (points[i + 1].1 - points[i].1) * t,
                );
            }
            walked += len;
        }
        *points.last().unwrap()
    };
    (0..n_eff)
        .map(|k| {
            let start = k as f32 * (dash + gap);
            let end = (start + dash).min(total);
            let samples = ((end - start) / 0.8).ceil().max(1.0) as usize;
            let pts: Vec<(f32, f32)> = (0..=samples)
                .map(|s| at(start + (end - start) * s as f32 / samples as f32))
                .collect();
            line(&pts)
        })
        .collect()
}

/// A path drawn as dots: ink dots (`hole` false) or holes in what is under them (`hole` true).
pub(crate) fn dotted(points: &[(f32, f32)], n: usize, r: f32, hole: bool) -> Vec<Part> {
    along(points, n)
        .into_iter()
        .map(|(x, y)| {
            if hole {
                clear(ring(x, y, r))
            } else {
                dot(x, y, r)
            }
        })
        .collect()
}

pub(crate) fn all_turned(parts: Vec<Part>, deg: f32) -> Vec<Part> {
    parts.into_iter().map(|p| turned(p, deg)).collect()
}

/// The kit's cursor (as `cursor` draws it), scaled by `k` and moved.
pub(crate) fn cursor_shape(k: f32, dx: f32, dy: f32) -> Vec<(f32, f32)> {
    soft(
        &[(-6.6, -8.4), (7.6, -2.6), (1.4, 0.2), (-1.2, 7.6)],
        1.6,
        true,
    )
    .into_iter()
    .map(|(x, y)| (x * k + dx, y * k + dy))
    .collect()
}

/// A wave from `x0` to `x1` at height `y`, `amp` high, as points.
pub(crate) fn wave(x0: f32, x1: f32, y: f32, amp: f32, n: usize) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            (
                x0 + (x1 - x0) * t,
                y - amp * (2.0 * std::f32::consts::PI * t).sin(),
            )
        })
        .collect()
}

/// An arrowhead like the kit's `arrow-right`: its tip at `tip`, pointing along `dir`,
/// arms at 45° as long back as they are wide (`size`).
pub(crate) fn arrow_head(tip: (f32, f32), dir: (f32, f32), size: f32) -> Part {
    let len = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
    let (dx, dy) = (dir.0 / len, dir.1 / len);
    let (px, py) = (-dy, dx);
    bend(
        &[
            (tip.0 - dx * size + px * size, tip.1 - dy * size + py * size),
            tip,
            (tip.0 - dx * size - px * size, tip.1 - dy * size - py * size),
        ],
        (1.5 * size / 5.6).max(1.0),
    )
}

/// A straight line with an `arrow_head` at each end.
pub(crate) fn double_arrow(a: (f32, f32), b: (f32, f32), size: f32) -> Vec<Part> {
    let d = (b.0 - a.0, b.1 - a.1);
    let len = (d.0 * d.0 + d.1 * d.1).sqrt();
    let (ux, uy) = (d.0 / len, d.1 / len);
    vec![
        line(&[
            (a.0 + ux * 0.4, a.1 + uy * 0.4),
            (b.0 - ux * 0.4, b.1 - uy * 0.4),
        ]),
        arrow_head(a, (-ux, -uy), size),
        arrow_head(b, (ux, uy), size),
    ]
}

/// A straight line from `from` with an `arrow_head` at `to`.
pub(crate) fn arrow_to(from: (f32, f32), to: (f32, f32), size: f32) -> Vec<Part> {
    let d = (to.0 - from.0, to.1 - from.1);
    let len = (d.0 * d.0 + d.1 * d.1).sqrt();
    let (ux, uy) = (d.0 / len, d.1 / len);
    vec![
        line(&[from, (to.0 - ux * 0.4, to.1 - uy * 0.4)]),
        arrow_head(to, (ux, uy), size),
    ]
}

/// The kit's `sparkles` star as points: four long points and four short ones, `r` from
/// its middle to a long point.
pub(crate) fn spark(cx: f32, cy: f32, r: f32) -> Vec<(f32, f32)> {
    soft(
        &(0..8)
            .map(|i| {
                let (sin, cos) = (i as f32 * 45.0 - 90.0).to_radians().sin_cos();
                let rr = if i % 2 == 0 { r } else { r * 0.395 };
                (cx + rr * cos, cy + rr * sin)
            })
            .collect::<Vec<_>>(),
        (r * 0.2).max(0.55),
        true,
    )
}

/// The kit's `user`: a head and rounded shoulders, scaled by `k` and moved.
pub(crate) fn person(k: f32, dx: f32, dy: f32) -> Vec<Part> {
    let mut shoulders = vec![(-7.8, 8.4)];
    shoulders.extend(super::geometry::arc(0.0, 8.4, 7.8, 200.0, 340.0));
    shoulders.push((7.8, 8.4));
    let parts = vec![
        super::geometry::body(ring(0.0, -4.4, 3.9)),
        super::geometry::body(soft(&shoulders, 1.6, true)),
    ];
    super::geometry::placed(parts, k, dx, dy)
}

/// The kit's `cloud` as points.
pub(crate) fn cloud_pts() -> Vec<(f32, f32)> {
    let mut pts = super::geometry::arc(-4.6, 3.2, 4.4, 90.0, 262.4);
    pts.extend(
        super::geometry::arc(0.4, -1.6, 5.6, 175.5, 373.4)
            .into_iter()
            .skip(1),
    );
    pts.extend(
        super::geometry::arc(5.0, 3.6, 4.0, 282.3, 450.0)
            .into_iter()
            .skip(1),
    );
    soft(&pts, 1.1, true)
}
