//! Icons that change state (Morph, row 63): the parts of a moment between two icons. Matched
//! parts are resampled to as many points along their length and each point goes from one to
//! the other; a part with no match shrinks to a point.

use super::Variant;
use super::geometry::{Kind, Part, body, line, soft};

/// Where a part with no match shrinks to (or grows from).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Anchor {
    /// The middle of its points.
    Middle,
    /// Its first point (a line that draws itself on).
    Start,
    /// A point on the 24-unit grid.
    At(f32, f32),
}

/// Which part of the first icon becomes which of the second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Link {
    Both(usize, usize),
    /// Two parts drawn by hand with as many corners, corner to corner, eased by the radius
    /// at every moment.
    Corners(usize, usize, f32),
    /// A part that shrinks to its anchor, gone by the moment given (1 at the end).
    Leave(usize, Anchor, f32),
    /// A part that grows from its anchor, from the moment given (0 at the start).
    Arrive(usize, Anchor, f32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Plan {
    pub links: Vec<Link>,
}

impl Plan {
    /// Part by part in order, ink with ink and what clears with what clears (a line never
    /// turns into a hole); the rest shrinks to its middle or grows from it.
    pub fn general(a: &[Part], b: &[Part], solid: bool) -> Plan {
        let clears = |p: &Part| {
            matches!(p.kind, Kind::Gap | Kind::Clear)
                || (solid
                    && matches!(
                        p.kind,
                        Kind::Cut | Kind::CutBody | Kind::CutFill | Kind::CutDot
                    ))
        };
        let mut taken = vec![false; b.len()];
        let mut links = Vec::new();
        for (i, pa) in a.iter().enumerate() {
            let partner = (0..b.len()).find(|&j| !taken[j] && clears(&b[j]) == clears(pa));
            match partner {
                Some(j) => {
                    taken[j] = true;
                    links.push(Link::Both(i, j));
                }
                None => links.push(Link::Leave(i, Anchor::Middle, 1.0)),
            }
        }
        links.extend(
            (0..b.len())
                .filter(|j| !taken[*j])
                .map(|j| Link::Arrive(j, Anchor::Middle, 0.0)),
        );
        Plan { links }
    }
}

impl Plan {
    /// The same plan the other way: from the second icon to the first.
    fn inverted(&self) -> Plan {
        Plan {
            links: self
                .links
                .iter()
                .map(|l| match *l {
                    Link::Both(i, j) => Link::Both(j, i),
                    Link::Corners(i, j, r) => Link::Corners(j, i, r),
                    Link::Leave(i, a, by) => Link::Arrive(i, a, 1.0 - by),
                    Link::Arrive(j, a, from) => Link::Leave(j, a, 1.0 - from),
                })
                .collect(),
        }
    }
}

/// The parts to bend between and how: a pair drawn by hand (either way), else part by part.
pub(crate) fn plan_for(
    from: (&str, Variant),
    to: (&str, Variant),
    a: Vec<Part>,
    b: Vec<Part>,
    solid: bool,
) -> (Vec<Part>, Vec<Part>, Plan) {
    if let Some(hand) = by_hand(from, to, &a, &b, solid) {
        return hand;
    }
    if let Some((b2, a2, plan)) = by_hand(to, from, &b, &a, solid) {
        return (a2, b2, plan.inverted());
    }
    let plan = Plan::general(&a, &b, solid);
    (a, b, plan)
}

/// The pairs drawn by hand (the design's eight), one way round.
fn by_hand(
    from: (&str, Variant),
    to: (&str, Variant),
    a: &[Part],
    b: &[Part],
    solid: bool,
) -> Option<(Vec<Part>, Vec<Part>, Plan)> {
    use Anchor::*;
    use Link::*;
    let plan = |links: Vec<Link>| Plan { links };
    let plain = from.1 == Variant::Plain && to.1 == Variant::Plain;
    match (from.0, to.0) {
        // The triangle splits in two halves, one to each bar (as on the board).
        // In the fine style the triangle's outline bends into one bar and the other grows
        // from its tip (two halves would show their seam as a line).
        ("play", "pause") if plain && !solid => Some((
            a.to_vec(),
            b.to_vec(),
            plan(vec![Both(0, 0), Arrive(1, At(7.8, 0.0), 0.0)]),
        )),
        ("play", "pause") if plain => {
            // Corner to corner: the tip is two corners that part into a bar's two.
            let quad = |p: [(f32, f32); 4]| body(p.to_vec());
            Some((
                vec![
                    quad([(-4.8, -7.8), (7.8, 0.0), (7.8, 0.0), (-4.8, 0.0)]),
                    quad([(-4.8, 0.0), (7.8, 0.0), (7.8, 0.0), (-4.8, 7.8)]),
                ],
                vec![
                    quad([(-6.6, -7.6), (-2.0, -7.6), (-2.0, 7.6), (-6.6, 7.6)]),
                    quad([(2.0, -7.6), (6.6, -7.6), (6.6, 7.6), (2.0, 7.6)]),
                ],
                plan(vec![Corners(0, 0, 2.0), Corners(1, 1, 2.0)]),
            ))
        }
        // The top and bottom lines to the two strokes; the middle one to the centre.
        ("menu", "close") if plain => Some((
            a.to_vec(),
            b.to_vec(),
            plan(vec![Both(0, 0), Leave(1, At(0.0, 0.0), 1.0), Both(2, 1)]),
        )),
        // Across to the short stroke, up to the long one (the check in two strokes).
        ("plus", "check") if plain => Some((
            a.to_vec(),
            vec![
                line(&[(-7.5, 0.6), (-2.6, 5.6)]),
                line(&[(-2.6, 5.6), (7.5, -5.4)]),
            ],
            plan(vec![Both(0, 0), Both(1, 1)]),
        )),
        // Each line to the stroke it turns into.
        ("plus", "close") if plain => {
            Some((a.to_vec(), b.to_vec(), plan(vec![Both(0, 0), Both(1, 1)])))
        }
        // Shaft to shaft, head to head: the head folds through flat.
        ("arrow-down", "arrow-up") | ("volume", "volume-x") if plain => {
            Some((a.to_vec(), b.to_vec(), Plan::general(a, b, solid)))
        }
        // Any icon switched off: the slash and the gap under it draw themselves on from the
        // slash's start.
        (x, y) if x == y && from.1 == Variant::Plain && to.1 == Variant::Slashed => {
            let mut links: Vec<Link> = (0..a.len()).map(|i| Both(i, i)).collect();
            links.extend((a.len()..b.len()).map(|j| Arrive(j, Start, 0.0)));
            Some((a.to_vec(), b.to_vec(), plan(links)))
        }
        // The ring to the moon; the rays draw back into their inner ends.
        ("sun", "moon") if plain => {
            let mut links = vec![Both(0, 0)];
            // (Gone by halfway: the moon grows clear of them.)
            links.extend((1..a.len()).map(|i| Leave(i, Start, 0.5)));
            Some((a.to_vec(), b.to_vec(), plan(links)))
        }
        _ => None,
    }
}

type P = (f32, f32);

/// How many points each matched part is resampled to.
const N: usize = 64;
/// How far past its ends a morph goes (a spring that overshoots), at most.
const PAST: f32 = 0.25;

/// The parts of the moment `t` (0 the first icon, 1 the second) between `a` and `b`, and how
/// wide each is drawn (1 as the icon; less as a part shrinks away, so it ends as nothing, not
/// a dot).
pub(crate) fn morph(a: &[Part], b: &[Part], plan: &Plan, t: f32) -> (Vec<Part>, Vec<f32>) {
    if t == 0.0 {
        return (a.to_vec(), vec![1.0; a.len()]);
    }
    if t == 1.0 {
        return (b.to_vec(), vec![1.0; b.len()]);
    }
    let t = if t.is_finite() {
        t.clamp(-PAST, 1.0 + PAST)
    } else {
        0.0
    };
    let shown = t.clamp(0.0, 1.0);
    let mut out = Vec::new();
    let mut widths = Vec::new();
    for link in &plan.links {
        match *link {
            Link::Both(i, j) => {
                let (Some(pa), Some(pb)) = (a.get(i), b.get(j)) else {
                    continue;
                };
                let (ra, rb, closed) = matched(pa, pb);
                out.push(Part {
                    points: ra.iter().zip(&rb).map(|(p, q)| lerp(*p, *q, t)).collect(),
                    closed,
                    kind: if t < 0.5 { pa.kind } else { pb.kind },
                });
                widths.push(1.0);
            }
            Link::Corners(i, j, radius) => {
                let (Some(pa), Some(pb)) = (a.get(i), b.get(j)) else {
                    continue;
                };
                // (Not past the ends: hand corners past them cross.)
                let corners: Vec<P> = pa
                    .points
                    .iter()
                    .zip(&pb.points)
                    .map(|(p, q)| lerp(*p, *q, shown))
                    .collect();
                out.push(Part {
                    points: soft(&corners, radius, pa.closed),
                    closed: pa.closed,
                    kind: if t < 0.5 { pa.kind } else { pb.kind },
                });
                widths.push(1.0);
            }
            Link::Leave(i, anchor, by) => {
                let gone = (shown / by.max(1e-3)).clamp(0.0, 1.0);
                if let Some(pa) = a.get(i)
                    && gone < 1.0
                {
                    out.push(shrunk(pa, anchor, gone));
                    widths.push(1.0 - gone);
                }
            }
            Link::Arrive(j, anchor, from) => {
                let grown = ((shown - from) / (1.0 - from).max(1e-3)).clamp(0.0, 1.0);
                if let Some(pb) = b.get(j)
                    && grown > 0.0
                {
                    out.push(shrunk(pb, anchor, 1.0 - grown));
                    widths.push(grown);
                }
            }
        }
    }
    (out, widths)
}

fn lerp(p: P, q: P, t: f32) -> P {
    (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)
}

/// A part drawn `by` of the way (0 to 1) toward its anchor.
fn shrunk(part: &Part, anchor: Anchor, by: f32) -> Part {
    let to = match anchor {
        Anchor::Middle => {
            let n = part.points.len().max(1) as f32;
            let (x, y) = part
                .points
                .iter()
                .fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
            (x / n, y / n)
        }
        Anchor::Start => part.points.first().copied().unwrap_or_default(),
        Anchor::At(x, y) => (x, y),
    };
    Part {
        points: part.points.iter().map(|p| lerp(*p, to, by)).collect(),
        ..part.clone()
    }
}

/// Points evenly along a path: `n` round a closed one (no point twice), `n` end to end on
/// an open one.
fn resample(points: &[P], closed: bool, n: usize) -> Vec<P> {
    let mut path = points.to_vec();
    if closed && path.len() > 1 {
        path.push(path[0]);
    }
    let Some(first) = path.first().copied() else {
        return vec![(0.0, 0.0); n];
    };
    let mut along = vec![0.0_f32];
    for w in path.windows(2) {
        let d = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        along.push(along.last().copied().unwrap_or(0.0) + d);
    }
    let total = along.last().copied().unwrap_or(0.0);
    if total <= 1e-6 {
        return vec![first; n];
    }
    let steps = if closed {
        n
    } else {
        n.saturating_sub(1).max(1)
    };
    let mut out = Vec::with_capacity(n);
    let mut seg = 0;
    for i in 0..n {
        let d = total * i as f32 / steps as f32;
        while seg + 2 < along.len() && along[seg + 1] < d {
            seg += 1;
        }
        let span = (along[seg + 1] - along[seg]).max(1e-9);
        let f = ((d - along[seg]) / span).clamp(0.0, 1.0);
        out.push(lerp(path[seg], path[seg + 1], f));
    }
    out
}

fn apart(a: &[P], b: &[P]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(p, q)| (p.0 - q.0).powi(2) + (p.1 - q.1).powi(2))
        .sum()
}

/// A ring of points turned and set the way that keeps them nearest `to`; closed again at the
/// end when `reclose` (to stand for a closed part among open ones).
fn turned(ring: &[P], to: &[P], reclose: bool) -> Vec<P> {
    let mut best = (f32::INFINITY, Vec::new());
    for backwards in [false, true] {
        let mut r = ring.to_vec();
        if backwards {
            r.reverse();
        }
        for k in 0..r.len() {
            let mut c: Vec<P> = r[k..].iter().chain(&r[..k]).copied().collect();
            if reclose && let Some(first) = c.first().copied() {
                c.push(first);
            }
            let d = apart(&c, to);
            if d < best.0 {
                best = (d, c);
            }
        }
    }
    best.1
}

/// Two parts as as many points each, matched point to point, and whether the moment between
/// is closed.
fn matched(a: &Part, b: &Part) -> (Vec<P>, Vec<P>, bool) {
    match (a.closed, b.closed) {
        (true, true) => {
            let ra = resample(&a.points, true, N);
            let rb = resample(&b.points, true, N);
            let rb = turned(&rb, &ra, false);
            (ra, rb, true)
        }
        (false, false) => {
            let ra = resample(&a.points, false, N);
            let mut rb = resample(&b.points, false, N);
            let mut back = rb.clone();
            back.reverse();
            if apart(&ra, &back) < apart(&ra, &rb) {
                rb = back;
            }
            (ra, rb, false)
        }
        // A closed part and an open one: the closed one is drawn open, round to its start.
        (true, false) => {
            let rb = resample(&b.points, false, N);
            let ra = turned(&resample(&a.points, true, N - 1), &rb, true);
            (ra, rb, false)
        }
        (false, true) => {
            let ra = resample(&a.points, false, N);
            let rb = turned(&resample(&b.points, true, N - 1), &ra, true);
            (ra, rb, false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon::{Variant, all, get, parts, rasterise};

    fn icon(name: &str) -> Vec<Part> {
        parts(get(name).unwrap(), Variant::Plain)
    }

    #[test]
    fn the_ends_are_the_icons() {
        let (a, b) = (icon("menu"), icon("close"));
        let plan = Plan::general(&a, &b, false);
        let at = |t| morph(&a, &b, &plan, t).0;
        let points = |p: &[Part]| p.iter().map(|p| p.points.clone()).collect::<Vec<_>>();
        assert_eq!(points(&at(0.0)), points(&a));
        assert_eq!(points(&at(1.0)), points(&b));
    }

    #[test]
    fn a_lone_part_shrinks_to_its_anchor() {
        let (a, b) = (icon("menu"), icon("close"));
        let plan = Plan {
            links: vec![
                Link::Both(0, 0),
                Link::Leave(1, Anchor::At(0.0, 0.0), 1.0),
                Link::Both(2, 1),
            ],
        };
        let near_end = morph(&a, &b, &plan, 0.999).0;
        assert_eq!(near_end.len(), 3);
        assert!(
            near_end[1]
                .points
                .iter()
                .all(|p| p.0.abs() < 0.02 && p.1.abs() < 0.02),
            "the middle line is (nearly) a point at the centre"
        );
        let half = morph(&a, &b, &plan, 0.5).0;
        let len = |p: &Part| {
            p.points
                .windows(2)
                .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt())
                .sum::<f32>()
        };
        assert!(
            (len(&half[1]) - 8.0).abs() < 0.2,
            "half as long: {}",
            len(&half[1])
        );
    }

    #[test]
    fn a_closed_part_bends_the_short_way() {
        let ring: Vec<(f32, f32)> = (0..40)
            .map(|i| {
                let a = (i as f32 * 9.0).to_radians();
                (8.0 * a.cos(), 8.0 * a.sin())
            })
            .collect();
        // The same square drawn from a far corner, the other way round.
        let square = vec![(6.0, -6.0), (-6.0, -6.0), (-6.0, 6.0), (6.0, 6.0)];
        let part = |points: Vec<(f32, f32)>| Part {
            points,
            closed: true,
            kind: crate::icon::Kind::Line,
        };
        let (a, b) = (vec![part(ring)], vec![part(square)]);
        let plan = Plan::general(&a, &b, false);
        let start = morph(&a, &b, &plan, 0.001).0;
        let end = morph(&a, &b, &plan, 0.999).0;
        assert_eq!(start.len(), 1);
        let most = start[0]
            .points
            .iter()
            .zip(&end[0].points)
            .map(|(p, q)| ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt())
            .fold(0.0_f32, f32::max);
        assert!(most < 6.0, "no point crosses the shape: {most}");
    }

    #[test]
    fn a_line_never_turns_into_a_hole() {
        let line = |points: Vec<(f32, f32)>, kind| Part {
            points,
            closed: false,
            kind,
        };
        let a = vec![line(vec![(-6.0, 0.0), (6.0, 0.0)], crate::icon::Kind::Line)];
        let b = vec![
            line(vec![(-8.0, -8.0), (8.0, 8.0)], crate::icon::Kind::Gap),
            line(vec![(-8.0, -8.0), (8.0, 8.0)], crate::icon::Kind::Line),
        ];
        let plan = Plan::general(&a, &b, false);
        assert!(
            plan.links.contains(&Link::Both(0, 1)),
            "the line goes to the line: {plan:?}"
        );
        let m = morph(&a, &b, &plan, 0.7).0;
        let gaps = m
            .iter()
            .filter(|p| p.kind == crate::icon::Kind::Gap)
            .count();
        assert_eq!(gaps, 1, "one gap, arriving");
    }

    #[test]
    fn every_pair_morphs() {
        let icons = all();
        let variants = [
            Variant::Plain,
            Variant::Slashed,
            Variant::Badged,
            Variant::Circle,
            Variant::Square,
        ];
        let n = icons.len();
        for (i, from) in icons.iter().enumerate() {
            for (k, step) in [7usize, 13, 31].iter().enumerate() {
                let to = &icons[(i * step + 3) % n];
                let a = parts(from, variants[i % 5]);
                let b = parts(to, variants[(i + k) % 5]);
                let solid = i % 2 == 0;
                let plan = Plan::general(&a, &b, solid);
                for t in [-0.1, 0.3, 0.5, 1.1] {
                    let m = morph(&a, &b, &plan, t).0;
                    assert!(
                        m.iter()
                            .flat_map(|p| p.points.iter())
                            .all(|p| p.0.is_finite() && p.1.is_finite()),
                        "{} to {} at {t}",
                        from.name,
                        to.name
                    );
                    let mask = rasterise(&m, i % 2 == 0, 24);
                    assert!(
                        mask.iter().any(|a| *a > 0),
                        "{} to {} at {t} draws something",
                        from.name,
                        to.name
                    );
                }
            }
        }
    }
}
