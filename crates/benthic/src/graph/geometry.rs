//! The graph's geometry: the wire's curve (as on the board), even dashes along it, and how
//! near a point is to a wire.

use egui::{Pos2, vec2};

/// Steps a wire is drawn in.
const STEPS: usize = 64;

/// A wire from an output at `from` to an input at `to`: it leaves toward the reading end and
/// arrives from the reading start, level at both ends, bending between. `zoom` scales the
/// shortest pull (36 on the board); `toward` is +1 when the reading end is at the right.
pub fn wire_points(from: Pos2, to: Pos2, zoom: f32, toward: f32) -> Vec<Pos2> {
    let pull = ((to.x - from.x).abs() / 2.0).max(36.0 * zoom);
    let (c1, c2) = (
        from + vec2(toward * pull, 0.0),
        to - vec2(toward * pull, 0.0),
    );
    (0..=STEPS)
        .map(|i| {
            let t = i as f32 / STEPS as f32;
            let u = 1.0 - t;
            (from.to_vec2() * (u * u * u)
                + c1.to_vec2() * (3.0 * u * u * t)
                + c2.to_vec2() * (3.0 * u * t * t)
                + to.to_vec2() * (t * t * t))
                .to_pos2()
        })
        .collect()
}

/// The pieces of a dashed line along `points`: each `dash` long and `gap` apart, measured along
/// the line itself (so dashes stay even where the curve bends). The last may be shorter.
pub fn dashes(points: &[Pos2], dash: f32, gap: f32) -> Vec<Vec<Pos2>> {
    let usable = dash.is_finite() && dash > 0.0 && gap.is_finite() && gap >= 0.0;
    if points.len() < 2 || !usable {
        return Vec::new();
    }
    let mut along = vec![0.0_f32; points.len()];
    for i in 1..points.len() {
        along[i] = along[i - 1] + points[i].distance(points[i - 1]);
    }
    let total = along[points.len() - 1];
    if !total.is_finite() {
        return Vec::new();
    }
    let place = |s: f32| -> Pos2 {
        let i = (along.partition_point(|&v| v <= s).max(1) - 1).min(points.len() - 2);
        let span = (along[i + 1] - along[i]).max(1e-4);
        points[i].lerp(points[i + 1], ((s - along[i]) / span).clamp(0.0, 1.0))
    };
    let mut pieces = Vec::new();
    let mut s = 0.0;
    while s < total {
        let end = (s + dash).min(total);
        // The corners of the line inside the dash, between its two ends.
        let mut piece = vec![place(s)];
        let first = along.partition_point(|&v| v <= s);
        let last = along.partition_point(|&v| v < end);
        piece.extend_from_slice(&points[first.min(last)..last]);
        piece.push(place(end));
        pieces.push(piece);
        s += dash + gap;
    }
    pieces
}

/// How far `p` is from the line through `points`.
pub fn distance_to(points: &[Pos2], p: Pos2) -> f32 {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let ab = b - a;
            let t = if ab.length_sq() > 0.0 {
                ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0)
            } else {
                0.0
            };
            p.distance(a + ab * t)
        })
        .fold(f32::INFINITY, f32::min)
}

/// The length of a line along its points.
#[cfg(test)]
fn length(points: &[Pos2]) -> f32 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn the_dashes_are_even_along_the_wire() {
        // A wire that bends hard (the one pulled out of "Tempo" on the board).
        let wire = wire_points(pos2(270.0, 384.0), pos2(354.0, 292.0), 1.0, 1.0);
        let pieces = dashes(&wire, 6.0, 5.0);
        assert!(pieces.len() > 5);
        for piece in &pieces[..pieces.len() - 1] {
            assert!((length(piece) - 6.0).abs() < 0.05, "{}", length(piece));
        }
        // The gaps: from one dash's end to the next's start, along the wire.
        let mut at = 0.0;
        for piece in &pieces {
            let start = piece[0];
            let along = along_to(&wire, start);
            assert!(
                (along - at).abs() < 0.05,
                "a dash starts at {along}, not {at}"
            );
            at += 11.0;
        }
    }

    /// How far along `wire` its point nearest to `p` is.
    fn along_to(wire: &[Pos2], p: Pos2) -> f32 {
        let mut best = (f32::INFINITY, 0.0);
        let mut s = 0.0;
        for w in wire.windows(2) {
            let (a, b) = (w[0], w[1]);
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_sq().max(1e-9)).clamp(0.0, 1.0);
            let d = p.distance(a + ab * t);
            if d < best.0 {
                best = (d, s + ab.length() * t);
            }
            s += ab.length();
        }
        best.1
    }

    #[test]
    fn a_wire_leaves_and_arrives_level() {
        let wire = wire_points(pos2(0.0, 0.0), pos2(200.0, 100.0), 1.0, 1.0);
        assert_eq!(wire[0], pos2(0.0, 0.0));
        assert_eq!(*wire.last().unwrap(), pos2(200.0, 100.0));
        assert!((wire[1].y - wire[0].y).abs() < 0.5 && wire[1].x > wire[0].x);
        let n = wire.len();
        assert!((wire[n - 1].y - wire[n - 2].y).abs() < 0.5 && wire[n - 2].x < wire[n - 1].x);
    }

    #[test]
    fn from_the_right_a_wire_leaves_leftward() {
        let wire = wire_points(pos2(200.0, 0.0), pos2(0.0, 100.0), 1.0, -1.0);
        assert!(wire[1].x < wire[0].x);
    }

    #[test]
    fn distance_to_a_wire() {
        let line = [pos2(0.0, 0.0), pos2(10.0, 0.0)];
        assert!((distance_to(&line, pos2(5.0, 3.0)) - 3.0).abs() < 1e-4);
        assert!((distance_to(&line, pos2(13.0, 4.0)) - 5.0).abs() < 1e-4);
    }

    #[test]
    fn nothing_to_dash() {
        assert!(dashes(&[pos2(0.0, 0.0)], 6.0, 5.0).is_empty());
        assert!(dashes(&[pos2(0.0, 0.0), pos2(1.0, 0.0)], 0.0, 5.0).is_empty());
        let short = dashes(&[pos2(0.0, 0.0), pos2(4.0, 0.0)], 6.0, 5.0);
        assert_eq!(short.len(), 1);
        assert!((length(&short[0]) - 4.0).abs() < 1e-4);
    }
}
