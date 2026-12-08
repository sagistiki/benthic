//! The approved icons, each described once on a 24-unit grid (x and y from -12 to 12,
//! the icon's centre at 0,0), drawn as a fine line or solid. Moved from the option
//! sheets' code (`squircle-ui/src/icon_set.rs`), where Sagi approved them block by block.
//!
//! The style: round ends, and every corner eased. No path keeps a sharp point.

#![allow(clippy::excessive_precision, clippy::type_complexity)]

/// What a part of an icon is, which decides how each style draws it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// A stroke.
    Line,
    /// A closed shape: an outline as a fine line, filled when solid.
    Body,
    /// A detail inside a body: a line in the fine style, cut out of the fill when solid.
    Cut,
    /// A closed shape that hides what is under it: a knob over its track.
    Cover,
    /// A small filled dot.
    Dot,
    /// A dot inside a body: filled in the fine style, cut out when solid.
    CutDot,
    /// A closed shape inside a container: an outline in the fine style, cut out of the fill when solid.
    CutBody,
    /// A stroke of the colour behind the icon, wider than a line: it clears a path for a line drawn over it.
    Gap,
    /// A closed shape of the colour behind the icon: it clears a place for a dot drawn over it.
    Clear,
    /// An area filled in both styles, its meaning being which part is filled (the overlap of
    /// `boolean-intersect`). An icon with a fill keeps its bodies as outlines when solid, so
    /// the solid version keeps the meaning.
    Fill,
    /// A fill inside a container (a variant's circle or square): filled in the fine style, cut
    /// out of the container when solid.
    CutFill,
}

#[derive(Clone)]
pub struct Part {
    pub points: Vec<(f32, f32)>,
    pub closed: bool,
    pub kind: Kind,
}

/// An icon's drawing on a 24-unit grid centred at 0,0.
pub struct IconDef {
    pub name: &'static str,
    /// Its world.
    pub group: Group,
    /// What people type to find it ("delete" finds `trash`).
    pub words: &'static [&'static str],
    pub parts: Vec<Part>,
}

/// The block an icon of the first 256 was approved in (history; its world is in `words.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub(crate) enum Block {
    Interface,
    Things,
    Doing,
    Navigation,
    State,
    Variants,
    Pairs,
    Editing,
    Stage,
    Places,
    Making,
    Rig,
    World,
}

/// The worlds the icons are sorted into: where apps use them (`docs/icons/catalogue.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Interface,
    Arrows,
    Files,
    Text,
    Design,
    Paint,
    Video,
    Audio,
    ThreeD,
    Code,
    People,
    Data,
    Devices,
    Security,
    Time,
    Commerce,
    Maps,
    Weather,
    Status,
    Playback,
    Ai,
    Stage,
}

impl Group {
    /// Every world, in the catalogue's numbering.
    pub const ALL: [Group; 22] = [
        Group::Interface,
        Group::Arrows,
        Group::Files,
        Group::Text,
        Group::Design,
        Group::Paint,
        Group::Video,
        Group::Audio,
        Group::ThreeD,
        Group::Code,
        Group::People,
        Group::Data,
        Group::Devices,
        Group::Security,
        Group::Time,
        Group::Commerce,
        Group::Maps,
        Group::Weather,
        Group::Status,
        Group::Playback,
        Group::Ai,
        Group::Stage,
    ];

    /// The world's name, as in the catalogue.
    pub fn title(self) -> &'static str {
        match self {
            Group::Interface => "Interface and window",
            Group::Arrows => "Arrows and navigation",
            Group::Files => "Files and documents",
            Group::Text => "Text and writing",
            Group::Design => "Design and vector",
            Group::Paint => "Colour, paint and photo",
            Group::Video => "Video and motion editing",
            Group::Audio => "Audio and music production",
            Group::ThreeD => "3D",
            Group::Code => "Code, development and git",
            Group::People => "Communication and people",
            Group::Data => "Data and charts",
            Group::Devices => "Devices and connectivity",
            Group::Security => "Security and privacy",
            Group::Time => "Time and calendar",
            Group::Commerce => "Commerce",
            Group::Maps => "Maps, travel and transport",
            Group::Weather => "Weather and nature",
            Group::Status => "Status, feedback and badges",
            Group::Playback => "Media playback",
            Group::Ai => "AI and generation",
            Group::Stage => "Stage and lighting",
        }
    }
}

pub(crate) fn arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    let steps = (((to - from).abs() / 9.0).ceil() as usize).max(2);
    (0..=steps)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / steps as f32).to_radians();
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

/// The kit's `heart` as points: two arcs of radius `r` whose centres are `c` either side of
/// the middle at height `cy`, meeting at a tip at `tip`; `bottom` eases the tip, `notch` the top.
pub(crate) fn heart_pts(
    r: f32,
    c: f32,
    cy: f32,
    tip: f32,
    bottom: f32,
    notch: f32,
) -> Vec<(f32, f32)> {
    let from = 180.0 + (c / r).acos().to_degrees();
    let d = c.hypot(tip - cy);
    let to = 360.0 + (tip - cy).atan2(-c).to_degrees() - (r / d).acos().to_degrees();
    let right = arc(c, cy, r, from, to);
    let mut pts = right.clone();
    pts.push((0.0, tip));
    pts.extend(right.iter().skip(1).rev().map(|&(x, y)| (-x, y)));
    ease(&pts, true, |p| if 2.0 < p.1 { bottom } else { notch })
}

/// The kit's `moon` as points: a disc with a bite out of it.
pub(crate) fn moon_pts() -> Vec<(f32, f32)> {
    // A disc with a bite out of it: the outer arc, then the bite's arc back. Its two tips are eased.
    let (big, small, bx, by) = (8.6_f32, 7.6_f32, 4.4_f32, -3.8_f32);
    let d = bx.hypot(by);
    let toward = by.atan2(bx).to_degrees();
    let open = ((d * d + big * big - small * small) / (2.0 * d * big))
        .acos()
        .to_degrees();
    let outer = arc(0.0, 0.0, big, toward + open, toward + 360.0 - open);
    let seen = |p: (f32, f32)| {
        ((p.1 - by).atan2(p.0 - bx).to_degrees() - toward - 180.0 + 540.0).rem_euclid(360.0) - 180.0
    };
    let (from, to) = (seen(outer[outer.len() - 1]), seen(outer[0]));
    let inner = arc(bx, by, small, toward + 180.0 + from, toward + 180.0 + to);
    // One outline: the outer arc, then the bite's arc back. Easing every vertex leaves
    // the arcs as they are and takes the point off the two tips.
    let mut pts = outer;
    pts.extend(inner[1..inner.len() - 1].iter());
    soft(&pts, 1.3, true)
}

pub(crate) fn ring(cx: f32, cy: f32, r: f32) -> Vec<(f32, f32)> {
    let mut pts = arc(cx, cy, r, 0.0, 360.0);
    pts.pop();
    pts
}

/// A vertex that turns the path by more than this many degrees is a corner; less is a curve drawn in steps.
const CORNER: f32 = 14.0;

/// Eases every corner of a path with one radius.
pub(crate) fn soft(points: &[(f32, f32)], radius: f32, closed: bool) -> Vec<(f32, f32)> {
    ease(points, closed, |_| radius)
}

/// Eases every corner of a path, however finely the path is drawn: from each corner it walks
/// `radius` back and forward along the path (at most half way to the next corner or the end)
/// and joins the two places with a curve. `radius` is asked for each corner by its position.
fn ease(
    points: &[(f32, f32)],
    closed: bool,
    radius: impl Fn((f32, f32)) -> f32,
) -> Vec<(f32, f32)> {
    let n = points.len();
    if n < 3 {
        return points.to_vec();
    }
    let at = |i: usize| points[i % n];
    let segs = if closed { n } else { n - 1 };
    // along[i]: the length of the path up to vertex i; along[segs]: all of it.
    let mut along = vec![0.0_f32; segs + 1];
    for i in 0..segs {
        let (a, b) = (at(i), at(i + 1));
        along[i + 1] = along[i] + (b.0 - a.0).hypot(b.1 - a.1);
    }
    let total = along[segs];
    let place = |s: f32| -> (f32, f32) {
        let s = if closed {
            s.rem_euclid(total)
        } else {
            s.clamp(0.0, total)
        };
        let i = (along.partition_point(|&v| v <= s).max(1) - 1).min(segs - 1);
        let (a, b) = (at(i), at(i + 1));
        let t = ((s - along[i]) / (along[i + 1] - along[i]).max(1e-6)).clamp(0.0, 1.0);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    };
    let turn = |i: usize| -> f32 {
        let (a, b, c) = (at(i + n - 1), at(i), at(i + 1));
        let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
        (u.0 * v.1 - u.1 * v.0)
            .atan2(u.0 * v.0 + u.1 * v.1)
            .to_degrees()
            .abs()
    };
    let corners: Vec<usize> = (0..n)
        .filter(|&i| (closed || (0 < i && i < n - 1)) && CORNER < turn(i))
        .collect();
    if corners.is_empty() {
        return points.to_vec();
    }
    let m = corners.len();
    // How far the path runs from corner k to the one after it (or to the end of an open path).
    let gap = |k: usize| -> f32 {
        if closed {
            let d = (along[corners[(k + 1) % m]] - along[corners[k]]).rem_euclid(total);
            if d <= 1e-6 { total } else { d }
        } else if k + 1 < m {
            along[corners[k + 1]] - along[corners[k]]
        } else {
            total - along[corners[k]]
        }
    };
    let reach: Vec<(f32, f32)> = (0..m)
        .map(|k| {
            let r = radius(points[corners[k]]);
            let before = if closed {
                gap((k + m - 1) % m)
            } else if k == 0 {
                along[corners[0]]
            } else {
                gap(k - 1)
            };
            (r.min(before / 2.0), r.min(gap(k) / 2.0))
        })
        .collect();
    let mut out = Vec::new();
    let curve = |out: &mut Vec<(f32, f32)>, k: usize| {
        let (s, b) = (along[corners[k]], points[corners[k]]);
        let (p1, p2) = (place(s - reach[k].0), place(s + reach[k].1));
        // A conic weighted by the corner's own angle: with equal reaches it is an arc of a circle
        // that touches both sides, the roundest join there is.
        let (a1, a2) = ((p1.0 - b.0, p1.1 - b.1), (p2.0 - b.0, p2.1 - b.1));
        let inside = (a1.0 * a2.1 - a1.1 * a2.0)
            .atan2(a1.0 * a2.0 + a1.1 * a2.1)
            .abs();
        let w = (inside / 2.0).sin();
        for step in 0..=12 {
            let t = step as f32 / 12.0;
            let u = 1.0 - t;
            let (k1, kb, k2) = (u * u, 2.0 * u * t * w, t * t);
            let sum = k1 + kb + k2;
            out.push((
                (k1 * p1.0 + kb * b.0 + k2 * p2.0) / sum,
                (k1 * p1.1 + kb * b.1 + k2 * p2.1) / sum,
            ));
        }
    };
    if !closed {
        out.extend(
            points[..corners[0]]
                .iter()
                .enumerate()
                .filter(|(i, _)| along[*i] < along[corners[0]] - reach[0].0 - 1e-4)
                .map(|(_, p)| *p),
        );
    }
    for k in 0..m {
        curve(&mut out, k);
        // The path's own vertices between this corner's curve and the next one's.
        let (from, last) = (corners[k], k + 1 == m);
        let until = if closed {
            corners[(k + 1) % m] + if corners[(k + 1) % m] <= from { n } else { 0 }
        } else if last {
            n
        } else {
            corners[k + 1]
        };
        for j in from + 1..until {
            let past = if closed {
                (along[j % n] - along[from]).rem_euclid(total)
            } else {
                along[j] - along[from]
            };
            let left = if !closed && last {
                f32::MAX
            } else {
                gap(k) - past
            };
            let next = if !closed && last {
                0.0
            } else {
                reach[(k + 1) % m].0
            };
            if reach[k].1 + 1e-4 < past && next + 1e-4 < left {
                out.push(at(j));
            }
        }
    }
    out
}

pub(crate) fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    soft(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], r, true)
}

pub(crate) fn line(points: &[(f32, f32)]) -> Part {
    Part {
        points: points.to_vec(),
        closed: false,
        kind: Kind::Line,
    }
}

/// An open path with eased corners.
pub(crate) fn bend(points: &[(f32, f32)], radius: f32) -> Part {
    Part {
        points: soft(points, radius, false),
        closed: false,
        kind: Kind::Line,
    }
}

pub(crate) fn body(points: Vec<(f32, f32)>) -> Part {
    Part {
        points,
        closed: true,
        kind: Kind::Body,
    }
}

/// An area filled in both styles (`Kind::Fill`).
pub(crate) fn fill(points: Vec<(f32, f32)>) -> Part {
    Part {
        points,
        closed: true,
        kind: Kind::Fill,
    }
}

pub(crate) fn outline(points: Vec<(f32, f32)>) -> Part {
    Part {
        points,
        closed: true,
        kind: Kind::Line,
    }
}

pub(crate) fn cut(part: Part) -> Part {
    Part {
        kind: Kind::Cut,
        ..part
    }
}

pub(crate) fn dot(cx: f32, cy: f32, r: f32) -> Part {
    Part {
        points: ring(cx, cy, r),
        closed: true,
        kind: Kind::Dot,
    }
}

/// One of the first 256: its world and words come from `words.rs`.
fn icon(name: &'static str, _block: Block, parts: Vec<Part>) -> IconDef {
    let (group, words) = super::words::of(name);
    IconDef {
        name,
        group,
        words,
        parts,
    }
}

/// Moves and scales parts: each point becomes `(x * k + dx, y * k + dy)`.
/// A part turned by `deg` degrees about the centre.
pub(crate) fn turned(part: Part, deg: f32) -> Part {
    let (sin, cos) = deg.to_radians().sin_cos();
    Part {
        points: part
            .points
            .iter()
            .map(|&(x, y)| (x * cos - y * sin, x * sin + y * cos))
            .collect(),
        ..part
    }
}

pub(crate) fn placed(parts: Vec<Part>, k: f32, dx: f32, dy: f32) -> Vec<Part> {
    parts
        .into_iter()
        .map(|part| Part {
            points: part
                .points
                .iter()
                .map(|&(x, y)| (x * k + dx, y * k + dy))
                .collect(),
            ..part
        })
        .collect()
}

/// Any icon, switched off: a line across it, with a clear path under the line.
pub fn slashed(mut parts: Vec<Part>) -> Vec<Part> {
    let across = [(-8.4, -8.4), (8.4, 8.4)];
    parts.push(Part {
        points: across.to_vec(),
        closed: false,
        kind: Kind::Gap,
    });
    parts.push(line(&across));
    parts
}

/// Any icon, with something new on it: a dot at its upper right, in a clear place of its own.
pub fn badged(mut parts: Vec<Part>) -> Vec<Part> {
    parts.push(Part {
        points: ring(6.2, -6.2, 4.2),
        closed: true,
        kind: Kind::Clear,
    });
    parts.push(dot(6.2, -6.2, 2.8));
    parts
}

/// Any simple icon, in a circle or in the kit's square: outlined in the fine style;
/// when solid the container is filled and the icon is cut out of it.
pub fn contained(parts: Vec<Part>, square: bool) -> Vec<Part> {
    let inner_keeps = parts.iter().any(|p| p.kind == Kind::Fill);
    let mut out = vec![body(if square {
        rrect(-9.2, -9.2, 18.4, 18.4, 5.6)
    } else {
        ring(0.0, 0.0, 9.4)
    })];
    for part in placed(parts, 0.6, 0.0, 0.0) {
        let kind = match part.kind {
            Kind::Fill => Kind::CutFill,
            Kind::CutFill => Kind::Fill,
            Kind::Line => Kind::Cut,
            Kind::Cut if inner_keeps => Kind::Cut,
            Kind::Cut => Kind::Line,
            Kind::Body if inner_keeps => Kind::Cut,
            Kind::Body | Kind::Cover => Kind::CutBody,
            Kind::Dot => Kind::CutDot,
            Kind::CutDot => Kind::Dot,
            other => other,
        };
        out.push(Part { kind, ..part });
    }
    out
}

/// Every approved icon, built once by `super::all`.
pub(super) fn build() -> Vec<IconDef> {
    const UI: Block = Block::Interface;
    const THINGS: Block = Block::Things;
    const DO: Block = Block::Doing;
    const NAV: Block = Block::Navigation;
    const STATE: Block = Block::State;
    const OBJ: Block = THINGS;
    const TOOLS: Block = DO;
    // Approved as blocks M, A, B and C.
    const MODS: Block = Block::Variants;
    const PAIRS: Block = Block::Pairs;
    const EDIT: Block = Block::Editing;
    const STAGE: Block = Block::Stage;
    // Blocks under review, shown to him as sheets in the conversation.
    const EDIT2: Block = EDIT;
    const PLACES: Block = Block::Places;
    const MAKE: Block = Block::Making;
    const RIG: Block = Block::Rig;
    const WORLD: Block = Block::World;
    let tray = || bend(&[(-8.0, 3.5), (-8.0, 8.0), (8.0, 8.0), (8.0, 3.5)], 2.6);
    // A heart from two round lobes and a point, then eased: the point generously, the notch a little.
    let heart = heart_pts;
    // A link as two open halves, with or without a bar through them, turned by `turn` degrees.
    let link = |centre: f32, r: f32, open: f32, bar: f32, turn: f32| -> Vec<Part> {
        let (sin, cos) = turn.to_radians().sin_cos();
        let spin = |pts: Vec<(f32, f32)>| -> Vec<(f32, f32)> {
            pts.into_iter()
                .map(|(x, y)| (x * cos - y * sin, x * sin + y * cos))
                .collect()
        };
        let mut half = vec![(-open, r)];
        half.extend(arc(-centre, 0.0, r, 90.0, 270.0));
        half.push((-open, -r));
        let other: Vec<(f32, f32)> = half.iter().map(|&(x, y)| (-x, -y)).collect();
        let mut parts = vec![
            Part {
                points: spin(half),
                closed: false,
                kind: Kind::Line,
            },
            Part {
                points: spin(other),
                closed: false,
                kind: Kind::Line,
            },
        ];
        if 0.0 < bar {
            parts.push(Part {
                points: spin(vec![(-bar, 0.0), (bar, 0.0)]),
                closed: false,
                kind: Kind::Line,
            });
        }
        parts
    };
    // An arrow drawn pointing right, then turned by `to`.
    let arrow = |to: fn((f32, f32)) -> (f32, f32)| -> Vec<Part> {
        let m = |pts: &[(f32, f32)]| pts.iter().map(|&q| to(q)).collect::<Vec<_>>();
        vec![
            line(&m(&[(-8.0, 0.0), (7.6, 0.0)])),
            bend(&m(&[(2.4, -5.6), (8.0, 0.0), (2.4, 5.6)]), 1.5),
        ]
    };
    // A turn-back arrow; `s` is 1 for undo and -1 for redo.
    let turn_back = |s: f32| -> Vec<Part> {
        let mut path = vec![(-8.0 * s, -3.0), (2.5 * s, -3.0)];
        path.extend(
            arc(2.5, 2.5, 5.5, -90.0, 90.0)
                .into_iter()
                .skip(1)
                .map(|(x, y)| (x * s, y)),
        );
        path.push((-1.5 * s, 8.0));
        vec![
            bend(&[(-3.4 * s, -7.6), (-8.0 * s, -3.0), (-3.4 * s, 1.6)], 1.4),
            Part {
                points: path,
                closed: false,
                kind: Kind::Line,
            },
        ]
    };
    // A disc with a point: a drop when the point is up, a map pin when it is down.
    let tear = |cy: f32, r: f32, tip: f32, round: f32| -> Vec<(f32, f32)> {
        let open = (r / (tip - cy).abs()).acos().to_degrees();
        let toward = if cy < tip { 90.0 } else { -90.0 };
        let mut pts = arc(0.0, cy, r, toward + open, toward + 360.0 - open);
        pts.push((0.0, tip));
        soft(&pts, round, true)
    };
    let spin = |part: Part, deg: f32| -> Part {
        let (sin, cos) = deg.to_radians().sin_cos();
        Part {
            points: part
                .points
                .iter()
                .map(|&(x, y)| (x * cos - y * sin, x * sin + y * cos))
                .collect(),
            ..part
        }
    };
    let in_ring = |inside: Vec<Part>| -> Vec<Part> {
        let mut parts = vec![body(ring(0.0, 0.0, 8.6))];
        parts.extend(inside);
        parts
    };
    let gear: Vec<(f32, f32)> = {
        let mut pts = Vec::new();
        for i in 0..8 {
            for (r, off) in [(6.5_f32, -13.0_f32), (8.9, -8.0), (8.9, 8.0), (6.5, 13.0)] {
                let t = (i as f32 * 45.0 + off).to_radians();
                pts.push((r * t.cos(), r * t.sin()));
            }
        }
        soft(&pts, 0.9, true)
    };
    // Three discs on a flat base. The angles are where the discs meet.
    let cloud: Vec<(f32, f32)> = {
        let mut pts = arc(-4.6, 3.2, 4.4, 90.0, 262.4);
        pts.extend(arc(0.4, -1.6, 5.6, 175.5, 373.4).into_iter().skip(1));
        pts.extend(arc(5.0, 3.6, 4.0, 282.3, 450.0).into_iter().skip(1));
        soft(&pts, 1.1, true)
    };
    let star: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let a = (-90.0 + i as f32 * 36.0).to_radians();
            let r = if i % 2 == 0 { 9.0 } else { 4.3 };
            (r * a.cos(), r * a.sin() + 0.6)
        })
        .collect();
    let eye: Vec<(f32, f32)> = {
        let top = (0..=16).map(|k| {
            let x = -9.5 + 19.0 * k as f32 / 16.0;
            (x, -6.2 * (1.0 - (x / 9.5).powi(2)))
        });
        let bottom = (1..16).rev().map(|k| {
            let x = -9.5 + 19.0 * k as f32 / 16.0;
            (x, 6.2 * (1.0 - (x / 9.5).powi(2)))
        });
        soft(&top.chain(bottom).collect::<Vec<_>>(), 1.4, true)
    };
    let moon = moon_pts();

    let icons = vec![
        // ---- navigation and layout
        icon("arrow-left", NAV, arrow(|(x, y)| (-x, y))),
        icon("arrow-up", NAV, arrow(|(x, y)| (y, -x))),
        icon("arrow-down", NAV, arrow(|(x, y)| (-y, x))),
        icon(
            "chevron-left",
            NAV,
            vec![bend(&[(3.2, -6.5), (-3.2, 0.0), (3.2, 6.5)], 1.6)],
        ),
        icon(
            "chevron-up",
            NAV,
            vec![bend(&[(-6.5, 3.2), (0.0, -3.2), (6.5, 3.2)], 1.6)],
        ),
        icon(
            "chevrons-vertical",
            NAV,
            vec![
                bend(&[(-4.6, -2.8), (0.0, -7.4), (4.6, -2.8)], 1.4),
                bend(&[(-4.6, 2.8), (0.0, 7.4), (4.6, 2.8)], 1.4),
            ],
        ),
        icon(
            "external",
            NAV,
            vec![
                bend(
                    &[
                        (-1.6, -6.4),
                        (-7.8, -6.4),
                        (-7.8, 7.8),
                        (6.4, 7.8),
                        (6.4, 1.6),
                    ],
                    2.6,
                ),
                line(&[(-0.4, 0.4), (8.0, -8.0)]),
                bend(&[(2.8, -8.2), (8.2, -8.2), (8.2, -2.8)], 1.3),
            ],
        ),
        icon("undo", NAV, turn_back(1.0)),
        icon("redo", NAV, turn_back(-1.0)),
        icon(
            "expand",
            NAV,
            Vec::from([(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(
                |(sx, sy): (f32, f32)| {
                    bend(
                        &[
                            (8.2 * sx, 3.0 * sy),
                            (8.2 * sx, 8.2 * sy),
                            (3.0 * sx, 8.2 * sy),
                        ],
                        2.4,
                    )
                },
            )),
        ),
        icon(
            "sidebar",
            NAV,
            vec![
                body(rrect(-8.6, -7.4, 17.2, 14.8, 2.8)),
                cut(line(&[(-2.8, -7.4), (-2.8, 7.4)])),
            ],
        ),
        icon(
            "grid",
            NAV,
            Vec::from(
                [(-8.2, -8.2), (1.4, -8.2), (-8.2, 1.4), (1.4, 1.4)]
                    .map(|(x, y): (f32, f32)| body(rrect(x, y, 6.8, 6.8, 2.0))),
            ),
        ),
        icon("list", NAV, {
            let mut parts = Vec::new();
            for y in [-6.0, 0.0, 6.0] {
                parts.push(dot(-7.3, y, 1.3));
                parts.push(line(&[(-3.0, y), (8.4, y)]));
            }
            parts
        }),
        icon("grip", NAV, {
            let mut parts = Vec::new();
            for y in [-6.2, 0.0, 6.2] {
                parts.push(dot(-3.3, y, 1.6));
                parts.push(dot(3.3, y, 1.6));
            }
            parts
        }),
        // ---- state and messages
        icon(
            "info",
            STATE,
            in_ring(vec![
                cut(line(&[(0.0, -0.6), (0.0, 4.6)])),
                Part {
                    points: ring(0.0, -4.3, 1.15),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ]),
        ),
        icon(
            "help",
            STATE,
            in_ring(vec![
                cut(bend(
                    &{
                        let mut q = arc(0.0, -2.9, 3.0, 190.0, 395.0);
                        q.extend([(0.0, 0.7), (0.0, 2.1)]);
                        q
                    },
                    1.2,
                )),
                Part {
                    points: ring(0.0, 4.9, 1.15),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ]),
        ),
        icon(
            "success",
            STATE,
            in_ring(vec![cut(bend(
                &[(-4.2, 0.3), (-1.3, 3.2), (4.3, -2.9)],
                1.0,
            ))]),
        ),
        icon(
            "error",
            STATE,
            in_ring(vec![
                cut(line(&[(-3.1, -3.1), (3.1, 3.1)])),
                cut(line(&[(-3.1, 3.1), (3.1, -3.1)])),
            ]),
        ),
        icon(
            "warning",
            STATE,
            vec![
                body(soft(&[(0.0, -8.4), (9.4, 7.4), (-9.4, 7.4)], 2.6, true)),
                cut(line(&[(0.0, -2.4), (0.0, 2.0)])),
                Part {
                    points: ring(0.0, 4.7, 1.1),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        // ---- things
        icon(
            "settings",
            OBJ,
            vec![
                body(gear),
                Part {
                    points: ring(0.0, 0.0, 2.9),
                    closed: true,
                    kind: Kind::Cut,
                },
            ],
        ),
        icon(
            "mail",
            OBJ,
            vec![
                body(rrect(-8.8, -6.6, 17.6, 13.2, 2.8)),
                cut(bend(&[(-8.6, -4.4), (0.0, 1.6), (8.6, -4.4)], 1.6)),
            ],
        ),
        icon(
            "chat",
            OBJ,
            vec![body(soft(
                &[
                    (-8.6, -8.0),
                    (8.6, -8.0),
                    (8.6, 4.2),
                    (-2.4, 4.2),
                    (-8.6, 8.8),
                ],
                2.6,
                true,
            ))],
        ),
        icon(
            "globe",
            OBJ,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                cut(line(&[(-8.6, 0.0), (8.6, 0.0)])),
                Part {
                    points: (0..40)
                        .map(|i| {
                            let a = (i as f32 * 9.0).to_radians();
                            (3.7 * a.cos(), 8.6 * a.sin())
                        })
                        .collect(),
                    closed: true,
                    kind: Kind::Cut,
                },
            ],
        ),
        icon(
            "bookmark",
            OBJ,
            vec![body(soft(
                &[
                    (-5.8, -8.6),
                    (5.8, -8.6),
                    (5.8, 8.6),
                    (0.0, 4.4),
                    (-5.8, 8.6),
                ],
                2.0,
                true,
            ))],
        ),
        icon(
            "tag",
            OBJ,
            vec![
                body(soft(
                    &[
                        (-8.4, -8.4),
                        (-0.4, -8.4),
                        (8.6, 0.6),
                        (0.6, 8.6),
                        (-8.4, -0.4),
                    ],
                    2.4,
                    true,
                )),
                Part {
                    points: ring(-4.2, -4.2, 1.4),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon("cloud", OBJ, vec![body(cloud)]),
        icon(
            "key",
            OBJ,
            vec![
                spin(outline(ring(-5.8, 0.0, 3.8)), -45.0),
                spin(bend(&[(-2.0, 0.0), (8.2, 0.0), (8.2, 3.2)], 1.2), -45.0),
                spin(line(&[(4.4, 0.0), (4.4, 3.0)]), -45.0),
            ],
        ),
        icon(
            "shield",
            OBJ,
            vec![
                body(soft(
                    &[
                        (0.0, -8.8),
                        (7.2, -6.0),
                        (7.2, 0.4),
                        (5.6, 4.6),
                        (0.0, 8.8),
                        (-5.6, 4.6),
                        (-7.2, 0.4),
                        (-7.2, -6.0),
                    ],
                    2.2,
                    true,
                )),
                cut(bend(&[(-3.2, -0.4), (-0.8, 2.0), (3.4, -2.8)], 1.0)),
            ],
        ),
        icon(
            "pin",
            OBJ,
            vec![
                body(tear(-2.6, 6.0, 9.0, 2.0)),
                Part {
                    points: ring(0.0, -2.6, 2.0),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "flag",
            OBJ,
            vec![
                body(ease(
                    &[
                        (-6.4, -7.8),
                        (7.6, -7.8),
                        (4.2, -2.6),
                        (7.6, 2.6),
                        (-6.4, 2.6),
                    ],
                    true,
                    |q| if q.0 < -6.0 { 0.6 } else { 1.8 },
                )),
                line(&[(-6.4, -7.8), (-6.4, 9.0)]),
            ],
        ),
        icon(
            "layers",
            OBJ,
            vec![
                body(soft(
                    &[(0.0, -8.6), (8.8, -4.2), (0.0, 0.2), (-8.8, -4.2)],
                    1.6,
                    true,
                )),
                bend(&[(-8.8, 0.0), (0.0, 4.4), (8.8, 0.0)], 1.6),
                bend(&[(-8.8, 4.2), (0.0, 8.6), (8.8, 4.2)], 1.6),
            ],
        ),
        icon(
            "cube",
            OBJ,
            vec![
                body(soft(
                    &[
                        (0.0, -8.8),
                        (7.8, -4.4),
                        (7.8, 4.4),
                        (0.0, 8.8),
                        (-7.8, 4.4),
                        (-7.8, -4.4),
                    ],
                    1.8,
                    true,
                )),
                cut(bend(&[(-7.4, -4.1), (0.0, 0.1), (7.4, -4.1)], 1.0)),
                cut(line(&[(0.0, 0.1), (0.0, 8.4)])),
            ],
        ),
        icon("drop", OBJ, vec![body(tear(2.4, 6.2, -9.0, 2.0))]),
        // ---- media and tools
        icon(
            "mic",
            TOOLS,
            vec![
                body(rrect(-3.4, -9.0, 6.8, 12.4, 3.4)),
                Part {
                    points: {
                        let mut c = vec![(6.6, -2.6)];
                        c.extend(arc(0.0, -0.6, 6.6, 0.0, 180.0));
                        c.push((-6.6, -2.6));
                        c
                    },
                    closed: false,
                    kind: Kind::Line,
                },
                line(&[(0.0, 6.0), (0.0, 9.2)]),
            ],
        ),
        icon(
            "volume",
            TOOLS,
            vec![
                body(soft(
                    &[
                        (-8.6, -2.8),
                        (-4.6, -2.8),
                        (0.2, -7.0),
                        (0.2, 7.0),
                        (-4.6, 2.8),
                        (-8.6, 2.8),
                    ],
                    1.6,
                    true,
                )),
                Part {
                    points: arc(1.0, 0.0, 3.6, -50.0, 50.0),
                    closed: false,
                    kind: Kind::Line,
                },
                Part {
                    points: arc(1.0, 0.0, 7.4, -50.0, 50.0),
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon(
            "music",
            TOOLS,
            vec![
                bend(&[(-2.4, 5.6), (-2.4, -6.2), (7.6, -8.2), (7.6, 3.6)], 1.4),
                body(ring(-5.0, 5.6, 2.6)),
                body(ring(5.0, 3.6, 2.6)),
            ],
        ),
        icon(
            "camera",
            TOOLS,
            vec![
                body(soft(
                    &[
                        (-8.8, -5.0),
                        (-4.6, -5.0),
                        (-2.8, -7.8),
                        (2.8, -7.8),
                        (4.6, -5.0),
                        (8.8, -5.0),
                        (8.8, 7.6),
                        (-8.8, 7.6),
                    ],
                    2.0,
                    true,
                )),
                Part {
                    points: ring(0.0, 1.2, 3.4),
                    closed: true,
                    kind: Kind::Cut,
                },
            ],
        ),
        icon(
            "code",
            TOOLS,
            vec![
                bend(&[(-4.4, -5.6), (-9.0, 0.0), (-4.4, 5.6)], 1.5),
                bend(&[(4.4, -5.6), (9.0, 0.0), (4.4, 5.6)], 1.5),
                line(&[(1.8, -7.6), (-1.8, 7.6)]),
            ],
        ),
        icon(
            "terminal",
            TOOLS,
            vec![
                body(rrect(-8.8, -7.2, 17.6, 14.4, 2.8)),
                cut(bend(&[(-4.8, -2.6), (-1.8, 0.4), (-4.8, 3.4)], 1.0)),
                cut(line(&[(0.8, 3.6), (4.8, 3.6)])),
            ],
        ),
        icon(
            "chart",
            TOOLS,
            vec![
                body(rrect(-8.0, 1.0, 4.0, 7.4, 1.6)),
                body(rrect(-2.0, -8.4, 4.0, 16.8, 1.6)),
                body(rrect(4.0, -3.4, 4.0, 11.8, 1.6)),
            ],
        ),
        icon(
            "send",
            TOOLS,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                cut(line(&[(0.0, 4.4), (0.0, -3.8)])),
                cut(bend(&[(-3.7, -0.5), (0.0, -4.2), (3.7, -0.5)], 1.2)),
            ],
        ),
        icon(
            "share",
            TOOLS,
            vec![
                line(&[(-3.2, -1.2), (3.2, -4.8)]),
                line(&[(-3.2, 1.2), (3.2, 4.8)]),
                body(ring(5.4, -6.0, 2.5)),
                body(ring(-5.4, 0.0, 2.5)),
                body(ring(5.4, 6.0, 2.5)),
            ],
        ),
        // ---- interface
        icon(
            "plus",
            UI,
            vec![
                line(&[(-7.5, 0.0), (7.5, 0.0)]),
                line(&[(0.0, -7.5), (0.0, 7.5)]),
            ],
        ),
        icon("minus", UI, vec![line(&[(-7.5, 0.0), (7.5, 0.0)])]),
        icon(
            "close",
            UI,
            vec![
                line(&[(-6.3, -6.3), (6.3, 6.3)]),
                line(&[(-6.3, 6.3), (6.3, -6.3)]),
            ],
        ),
        icon(
            "check",
            UI,
            vec![bend(&[(-7.5, 0.6), (-2.6, 5.6), (7.5, -5.4)], 1.4)],
        ),
        icon(
            "search",
            UI,
            vec![
                outline(ring(-1.6, -1.6, 6.4)),
                line(&[(3.2, 3.2), (8.4, 8.4)]),
            ],
        ),
        icon(
            "menu",
            UI,
            vec![
                line(&[(-8.0, -6.0), (8.0, -6.0)]),
                line(&[(-8.0, 0.0), (8.0, 0.0)]),
                line(&[(-8.0, 6.0), (8.0, 6.0)]),
            ],
        ),
        icon(
            "more",
            UI,
            vec![dot(-7.0, 0.0, 1.7), dot(0.0, 0.0, 1.7), dot(7.0, 0.0, 1.7)],
        ),
        icon("sliders", UI, {
            let mut parts = Vec::new();
            for (y, knob) in [(-6.0, 3.0), (0.0, -3.5), (6.0, 4.0)] {
                parts.push(line(&[(-8.5, y), (8.5, y)]));
                parts.push(Part {
                    points: ring(knob, y, 2.4),
                    closed: true,
                    kind: Kind::Cover,
                });
            }
            parts
        }),
        icon(
            "filter",
            UI,
            vec![body(soft(
                &[
                    (-8.5, -7.0),
                    (8.5, -7.0),
                    (2.2, 0.8),
                    (2.2, 7.5),
                    (-2.2, 5.3),
                    (-2.2, 0.8),
                ],
                1.9,
                true,
            ))],
        ),
        icon(
            "chevron-down",
            UI,
            vec![bend(&[(-6.5, -3.2), (0.0, 3.2), (6.5, -3.2)], 1.6)],
        ),
        icon(
            "chevron-right",
            UI,
            vec![bend(&[(-3.2, -6.5), (3.2, 0.0), (-3.2, 6.5)], 1.6)],
        ),
        icon(
            "arrow-right",
            UI,
            vec![
                line(&[(-8.0, 0.0), (7.6, 0.0)]),
                bend(&[(2.4, -5.6), (8.0, 0.0), (2.4, 5.6)], 1.5),
            ],
        ),
        // ---- things
        icon(
            "home",
            THINGS,
            vec![
                body(soft(
                    &[
                        (-8.0, -1.0),
                        (0.0, -8.4),
                        (8.0, -1.0),
                        (8.0, 8.2),
                        (-8.0, 8.2),
                    ],
                    2.2,
                    true,
                )),
                cut(bend(
                    &[(-2.7, 8.2), (-2.7, 2.6), (2.7, 2.6), (2.7, 8.2)],
                    1.3,
                )),
            ],
        ),
        icon(
            "bell",
            THINGS,
            vec![
                body(soft(
                    &{
                        let mut b = vec![(-8.3, 5.2), (-5.9, 1.8), (-5.9, -2.0)];
                        b.extend(arc(0.0, -2.0, 5.9, 195.0, 345.0));
                        b.extend([(5.9, -2.0), (5.9, 1.8), (8.3, 5.2)]);
                        b
                    },
                    1.5,
                    true,
                )),
                Part {
                    points: arc(0.0, 6.9, 2.3, 15.0, 165.0),
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon("star", THINGS, vec![body(soft(&star, 1.25, true))]),
        icon(
            "heart",
            THINGS,
            vec![body(heart(4.7, 4.25, -2.7, 8.6, 3.4, 1.3))],
        ),
        icon(
            "user",
            THINGS,
            vec![
                body(ring(0.0, -4.4, 3.9)),
                body(soft(
                    &{
                        let mut s = vec![(-7.8, 8.4)];
                        s.extend(arc(0.0, 8.4, 7.8, 200.0, 340.0));
                        s.push((7.8, 8.4));
                        s
                    },
                    1.6,
                    true,
                )),
            ],
        ),
        icon(
            "folder",
            THINGS,
            vec![body(soft(
                &[
                    (-8.6, -6.6),
                    (-2.8, -6.6),
                    (-0.6, -4.0),
                    (8.6, -4.0),
                    (8.6, 7.2),
                    (-8.6, 7.2),
                ],
                2.1,
                true,
            ))],
        ),
        icon(
            "file",
            THINGS,
            vec![
                body(soft(
                    &[
                        (-6.4, -8.6),
                        (1.8, -8.6),
                        (6.4, -4.0),
                        (6.4, 8.6),
                        (-6.4, 8.6),
                    ],
                    2.0,
                    true,
                )),
                cut(bend(&[(1.8, -8.6), (1.8, -4.0), (6.4, -4.0)], 1.3)),
            ],
        ),
        icon(
            "image",
            THINGS,
            vec![
                body(rrect(-8.6, -7.2, 17.2, 14.4, 2.8)),
                cut(bend(
                    &[
                        (-8.6, 3.8),
                        (-3.4, -1.0),
                        (1.2, 3.4),
                        (3.8, 1.0),
                        (8.6, 5.4),
                    ],
                    1.5,
                )),
                Part {
                    points: ring(3.6, -2.8, 1.5),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "calendar",
            THINGS,
            vec![
                body(rrect(-7.8, -6.4, 15.6, 14.8, 2.8)),
                cut(line(&[(-7.8, -1.4), (7.8, -1.4)])),
                line(&[(-3.6, -9.0), (-3.6, -5.2)]),
                line(&[(3.6, -9.0), (3.6, -5.2)]),
            ],
        ),
        icon(
            "clock",
            THINGS,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                cut(bend(&[(0.0, -4.6), (0.0, 0.2), (3.3, 2.2)], 0.9)),
            ],
        ),
        icon(
            "lock",
            THINGS,
            vec![
                Part {
                    points: {
                        let mut s = vec![(-4.2, -0.8), (-4.2, -4.4)];
                        s.extend(arc(0.0, -4.4, 4.2, 190.0, 350.0));
                        s.extend([(4.2, -4.4), (4.2, -0.8)]);
                        s
                    },
                    closed: false,
                    kind: Kind::Line,
                },
                body(rrect(-6.8, -0.8, 13.6, 9.6, 2.7)),
                Part {
                    points: ring(0.0, 3.9, 1.4),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "eye",
            THINGS,
            vec![
                body(eye),
                Part {
                    points: ring(0.0, 0.0, 2.9),
                    closed: true,
                    kind: Kind::Cut,
                },
            ],
        ),
        // ---- actions and media
        icon("sun", DO, {
            let mut parts = vec![body(ring(0.0, 0.0, 4.0))];
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                parts.push(line(&[
                    (7.0 * a.cos(), 7.0 * a.sin()),
                    (9.4 * a.cos(), 9.4 * a.sin()),
                ]));
            }
            parts
        }),
        icon("moon", DO, vec![body(moon)]),
        icon(
            "play",
            DO,
            vec![body(soft(
                &[(-4.8, -7.8), (7.8, 0.0), (-4.8, 7.8)],
                2.4,
                true,
            ))],
        ),
        icon(
            "pause",
            DO,
            vec![
                body(rrect(-6.6, -7.6, 4.6, 15.2, 2.0)),
                body(rrect(2.0, -7.6, 4.6, 15.2, 2.0)),
            ],
        ),
        icon(
            "edit",
            DO,
            vec![
                body(soft(
                    &[
                        (-8.4, 8.4),
                        (-7.2, 3.4),
                        (3.4, -7.2),
                        (7.2, -3.4),
                        (-3.4, 7.2),
                    ],
                    1.5,
                    true,
                )),
                cut(line(&[(0.6, -4.4), (4.4, -0.6)])),
            ],
        ),
        icon(
            "trash",
            DO,
            vec![
                line(&[(-8.2, -5.0), (8.2, -5.0)]),
                bend(&[(-3.2, -5.0), (-3.2, -8.4), (3.2, -8.4), (3.2, -5.0)], 1.5),
                body(soft(
                    &[(-6.2, -5.0), (6.2, -5.0), (5.2, 8.4), (-5.2, 8.4)],
                    2.2,
                    true,
                )),
                cut(line(&[(-2.1, -0.8), (-2.1, 4.6)])),
                cut(line(&[(2.1, -0.8), (2.1, 4.6)])),
            ],
        ),
        icon(
            "download",
            DO,
            vec![
                line(&[(0.0, -8.4), (0.0, 3.0)]),
                bend(&[(-4.6, -1.4), (0.0, 3.4), (4.6, -1.4)], 1.4),
                tray(),
            ],
        ),
        icon(
            "upload",
            DO,
            vec![
                line(&[(0.0, 3.2), (0.0, -8.0)]),
                bend(&[(-4.6, -3.6), (0.0, -8.4), (4.6, -3.6)], 1.4),
                tray(),
            ],
        ),
        icon(
            "copy",
            DO,
            vec![
                outline(rrect(-8.6, -8.6, 11.6, 11.6, 2.7)),
                Part {
                    points: rrect(-3.0, -3.0, 11.6, 11.6, 2.7),
                    closed: true,
                    kind: Kind::Cover,
                },
            ],
        ),
        icon("link", DO, link(6.0, 3.8, 2.2, 4.4, -45.0)),
        icon(
            "refresh",
            DO,
            vec![
                Part {
                    points: arc(0.0, 0.0, 7.6, -30.0, -330.0),
                    closed: false,
                    kind: Kind::Line,
                },
                bend(&[(7.4, -8.8), (7.4, -3.6), (2.2, -3.6)], 1.3),
            ],
        ),
        icon(
            "bolt",
            DO,
            vec![body(soft(
                &[
                    (1.6, -9.0),
                    (-6.2, 1.6),
                    (-0.4, 1.6),
                    (-1.6, 9.0),
                    (6.2, -1.6),
                    (0.4, -1.6),
                ],
                1.3,
                true,
            ))],
        ),
    ];

    // ---- blocks under review. Many are built from icons above, so the family stays one family.
    let of = |icons: &[IconDef], name: &str| -> Vec<Part> {
        icons
            .iter()
            .find(|def| def.name == name)
            .unwrap_or_else(|| panic!("no icon {name}"))
            .parts
            .clone()
    };
    let with = |mut parts: Vec<Part>, more: Vec<Part>| -> Vec<Part> {
        parts.extend(more);
        parts
    };
    let plus_at = |cx: f32, cy: f32, half: f32, inside: bool| -> Vec<Part> {
        let (a, b) = (
            line(&[(cx - half, cy), (cx + half, cy)]),
            line(&[(cx, cy - half), (cx, cy + half)]),
        );
        if inside {
            vec![cut(a), cut(b)]
        } else {
            vec![a, b]
        }
    };
    let chevron = |tip: (f32, f32), dir: (f32, f32), size: f32, round: f32| -> Part {
        // A two-stroke head at `tip`, pointing along `dir` (a unit step along x or y).
        let (back, side) = (
            (-dir.0 * size, -dir.1 * size),
            (-dir.1 * size, dir.0 * size),
        );
        bend(
            &[
                (tip.0 + back.0 + side.0, tip.1 + back.1 + side.1),
                tip,
                (tip.0 + back.0 - side.0, tip.1 + back.1 - side.1),
            ],
            round,
        )
    };
    let speaker = || {
        body(soft(
            &[
                (-8.6, -2.8),
                (-4.6, -2.8),
                (0.2, -7.0),
                (0.2, 7.0),
                (-4.6, 2.8),
                (-8.6, 2.8),
            ],
            1.6,
            true,
        ))
    };
    let wifi = vec![
        Part {
            points: arc(0.0, 5.6, 4.4, 225.0, 315.0),
            closed: false,
            kind: Kind::Line,
        },
        Part {
            points: arc(0.0, 5.6, 8.6, 225.0, 315.0),
            closed: false,
            kind: Kind::Line,
        },
        Part {
            points: arc(0.0, 5.6, 12.8, 225.0, 315.0),
            closed: false,
            kind: Kind::Line,
        },
        dot(0.0, 5.6, 1.5),
    ];
    let mut more: Vec<IconDef> = Vec::new();

    // Block M: three things that can be done to any icon.
    for (name, from) in [
        ("eye-off", "eye"),
        ("bell-off", "bell"),
        ("mic-off", "mic"),
        ("cloud-off", "cloud"),
        ("volume-off", "volume"),
        ("camera-off", "camera"),
        ("link-off", "link"),
    ] {
        more.push(icon(name, MODS, slashed(of(&icons, from))));
    }
    for (name, from) in [
        ("bell-dot", "bell"),
        ("mail-dot", "mail"),
        ("chat-dot", "chat"),
        ("calendar-dot", "calendar"),
    ] {
        more.push(icon(name, MODS, badged(of(&icons, from))));
    }
    for (name, from, square) in [
        ("plus-circle", "plus", false),
        ("minus-circle", "minus", false),
        ("play-circle", "play", false),
        ("pause-circle", "pause", false),
        ("arrow-right-circle", "arrow-right", false),
        ("check-square", "check", true),
        ("plus-square", "plus", true),
        ("close-square", "close", true),
    ] {
        more.push(icon(name, MODS, contained(of(&icons, from), square)));
    }

    // Block A: the other state of things that are already here, and their pairs.
    more.extend([
        icon(
            "lock-open",
            PAIRS,
            vec![
                Part {
                    points: {
                        let mut s = vec![(-4.2, -0.2), (-4.2, -5.0)];
                        s.extend(arc(0.0, -5.0, 4.2, 180.0, 310.0).into_iter().skip(1));
                        s
                    },
                    closed: false,
                    kind: Kind::Line,
                },
                body(rrect(-6.8, -0.2, 13.6, 9.4, 2.7)),
                Part {
                    points: ring(0.0, 4.4, 1.4),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "volume-low",
            PAIRS,
            vec![
                speaker(),
                Part {
                    points: arc(1.0, 0.0, 3.6, -50.0, 50.0),
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon(
            "volume-x",
            PAIRS,
            vec![
                speaker(),
                line(&[(3.6, -2.7), (9.0, 2.7)]),
                line(&[(3.6, 2.7), (9.0, -2.7)]),
            ],
        ),
        icon(
            "cloud-up",
            PAIRS,
            with(
                of(&icons, "cloud"),
                vec![
                    cut(line(&[(0.2, 5.0), (0.2, -1.2)])),
                    cut(chevron((0.2, -1.6), (0.0, -1.0), 3.0, 1.0)),
                ],
            ),
        ),
        icon(
            "cloud-down",
            PAIRS,
            with(
                of(&icons, "cloud"),
                vec![
                    cut(line(&[(0.2, -1.6), (0.2, 4.8)])),
                    cut(chevron((0.2, 5.2), (0.0, 1.0), 3.0, 1.0)),
                ],
            ),
        ),
        icon(
            "folder-open",
            PAIRS,
            vec![
                bend(
                    &[
                        (8.0, -0.6),
                        (8.0, -4.0),
                        (-0.6, -4.0),
                        (-2.8, -6.6),
                        (-8.6, -6.6),
                        (-8.6, 6.0),
                    ],
                    2.1,
                ),
                body(soft(
                    &[(-5.6, -0.6), (9.6, -0.6), (6.8, 7.2), (-8.6, 7.2)],
                    1.8,
                    true,
                )),
            ],
        ),
        icon(
            "folder-plus",
            PAIRS,
            with(of(&icons, "folder"), plus_at(0.0, 1.6, 2.8, true)),
        ),
        icon(
            "file-text",
            PAIRS,
            with(
                of(&icons, "file"),
                vec![
                    cut(line(&[(-3.0, 0.6), (3.0, 0.6)])),
                    cut(line(&[(-3.0, 4.4), (3.0, 4.4)])),
                ],
            ),
        ),
        icon(
            "file-plus",
            PAIRS,
            with(of(&icons, "file"), plus_at(0.0, 2.6, 2.6, true)),
        ),
        icon(
            "user-plus",
            PAIRS,
            with(
                placed(of(&icons, "user"), 0.9, -2.6, 0.6),
                plus_at(7.0, -4.2, 2.6, false),
            ),
        ),
        icon("wifi", PAIRS, wifi),
        icon(
            "battery",
            PAIRS,
            vec![
                body(rrect(-9.6, -5.0, 16.6, 10.0, 2.8)),
                line(&[(9.4, -1.6), (9.4, 1.6)]),
                Part {
                    points: rrect(-6.8, -2.3, 7.6, 4.6, 1.2),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "plug",
            PAIRS,
            vec![
                line(&[(-3.0, -9.0), (-3.0, -4.0)]),
                line(&[(3.0, -9.0), (3.0, -4.0)]),
                body(soft(
                    &[
                        (-6.4, -4.0),
                        (6.4, -4.0),
                        (6.4, 0.4),
                        (2.2, 5.0),
                        (-2.2, 5.0),
                        (-6.4, 0.4),
                    ],
                    1.8,
                    true,
                )),
                line(&[(0.0, 5.0), (0.0, 9.2)]),
            ],
        ),
    ]);

    // Block B: doing and editing.
    let clipboard = || {
        vec![
            body(rrect(-6.8, -7.2, 13.6, 16.0, 2.6)),
            Part {
                points: rrect(-3.4, -9.2, 6.8, 4.0, 1.6),
                closed: true,
                kind: Kind::Cover,
            },
        ]
    };
    let lens = || {
        vec![
            outline(ring(-1.6, -1.6, 6.4)),
            line(&[(3.2, 3.2), (8.4, 8.4)]),
        ]
    };
    let rows = |widths: [(f32, f32); 4]| -> Vec<Part> {
        widths
            .iter()
            .enumerate()
            .map(|(i, &(from, to))| {
                line(&[(from, -6.0 + 4.0 * i as f32), (to, -6.0 + 4.0 * i as f32)])
            })
            .collect()
    };
    more.extend([
        icon("clipboard", EDIT, clipboard()),
        icon(
            "clipboard-check",
            EDIT,
            with(
                clipboard(),
                vec![cut(bend(&[(-3.0, 1.6), (-0.8, 3.8), (3.2, -0.6)], 0.9))],
            ),
        ),
        icon(
            "zoom-in",
            EDIT,
            with(lens(), plus_at(-1.6, -1.6, 2.7, false)),
        ),
        icon(
            "zoom-out",
            EDIT,
            with(lens(), vec![line(&[(-4.3, -1.6), (1.1, -1.6)])]),
        ),
        icon(
            "sort",
            EDIT,
            vec![
                line(&[(-4.4, 7.0), (-4.4, -6.8)]),
                chevron((-4.4, -7.2), (0.0, -1.0), 3.6, 1.2),
                line(&[(4.4, -7.0), (4.4, 6.8)]),
                chevron((4.4, 7.2), (0.0, 1.0), 3.6, 1.2),
            ],
        ),
        icon(
            "swap",
            EDIT,
            vec![
                line(&[(-8.0, -4.2), (7.8, -4.2)]),
                chevron((8.2, -4.2), (1.0, 0.0), 3.6, 1.2),
                line(&[(8.0, 4.2), (-7.8, 4.2)]),
                chevron((-8.2, 4.2), (-1.0, 0.0), 3.6, 1.2),
            ],
        ),
        icon(
            "move",
            EDIT,
            vec![
                line(&[(-8.4, 0.0), (8.4, 0.0)]),
                line(&[(0.0, -8.4), (0.0, 8.4)]),
                chevron((0.0, -8.8), (0.0, -1.0), 2.6, 0.9),
                chevron((0.0, 8.8), (0.0, 1.0), 2.6, 0.9),
                chevron((-8.8, 0.0), (-1.0, 0.0), 2.6, 0.9),
                chevron((8.8, 0.0), (1.0, 0.0), 2.6, 0.9),
            ],
        ),
        icon(
            "crop",
            EDIT,
            vec![
                bend(&[(-4.6, -9.0), (-4.6, 4.6), (9.0, 4.6)], 1.8),
                bend(&[(-9.0, -4.6), (4.6, -4.6), (4.6, 9.0)], 1.8),
            ],
        ),
        icon(
            "collapse",
            EDIT,
            Vec::from([(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(
                |(sx, sy): (f32, f32)| {
                    bend(
                        &[
                            (8.6 * sx, 3.4 * sy),
                            (3.4 * sx, 3.4 * sy),
                            (3.4 * sx, 8.6 * sy),
                        ],
                        1.8,
                    )
                },
            )),
        ),
        icon(
            "text",
            EDIT,
            vec![
                line(&[(-6.4, -7.2), (6.4, -7.2)]),
                line(&[(0.0, -7.2), (0.0, 7.6)]),
                line(&[(-2.6, 7.6), (2.6, 7.6)]),
            ],
        ),
        icon(
            "text-align-left",
            EDIT,
            rows([(-8.0, 8.0), (-8.0, 2.0), (-8.0, 8.0), (-8.0, -1.0)]),
        ),
        icon(
            "text-align-center",
            EDIT,
            rows([(-8.0, 8.0), (-5.0, 5.0), (-8.0, 8.0), (-3.6, 3.6)]),
        ),
        icon(
            "paperclip",
            EDIT,
            vec![spin(
                Part {
                    points: {
                        let mut c = vec![(4.6, -2.4)];
                        c.extend(arc(0.0, 4.0, 4.6, 0.0, 180.0));
                        c.extend(arc(-1.5, -4.6, 3.1, 180.0, 360.0));
                        c.extend(arc(0.05, 3.4, 1.55, 0.0, 180.0));
                        c.push((-1.5, -2.2));
                        c
                    },
                    closed: false,
                    kind: Kind::Line,
                },
                40.0,
            )],
        ),
        icon(
            "archive",
            EDIT,
            vec![
                body(rrect(-9.0, -7.6, 18.0, 5.2, 1.9)),
                body(ease(
                    &[(-7.4, -2.4), (7.4, -2.4), (7.4, 7.6), (-7.4, 7.6)],
                    true,
                    |q| if q.1 < 0.0 { 0.6 } else { 2.4 },
                )),
                cut(line(&[(-2.2, 1.6), (2.2, 1.6)])),
            ],
        ),
        icon(
            "inbox",
            EDIT,
            vec![
                body(soft(
                    &[
                        (-9.0, 1.0),
                        (-5.4, -7.0),
                        (5.4, -7.0),
                        (9.0, 1.0),
                        (9.0, 7.0),
                        (-9.0, 7.0),
                    ],
                    2.0,
                    true,
                )),
                cut(bend(
                    &[
                        (-9.0, 1.0),
                        (-3.4, 1.0),
                        (-2.0, 3.6),
                        (2.0, 3.6),
                        (3.4, 1.0),
                        (9.0, 1.0),
                    ],
                    1.0,
                )),
            ],
        ),
        icon(
            "log-in",
            EDIT,
            vec![
                bend(&[(1.6, -8.0), (8.0, -8.0), (8.0, 8.0), (1.6, 8.0)], 2.6),
                line(&[(-8.6, 0.0), (2.6, 0.0)]),
                chevron((3.0, 0.0), (1.0, 0.0), 3.8, 1.2),
            ],
        ),
        icon(
            "log-out",
            EDIT,
            vec![
                bend(&[(-1.6, -8.0), (-8.0, -8.0), (-8.0, 8.0), (-1.6, 8.0)], 2.6),
                line(&[(-2.6, 0.0), (8.4, 0.0)]),
                chevron((8.8, 0.0), (1.0, 0.0), 3.8, 1.2),
            ],
        ),
        icon(
            "power",
            EDIT,
            vec![
                Part {
                    points: arc(0.0, 0.8, 7.6, -58.0, 238.0),
                    closed: false,
                    kind: Kind::Line,
                },
                line(&[(0.0, -8.8), (0.0, -1.2)]),
            ],
        ),
    ]);

    // Block C: media, and the stage.
    let loop_arrow = |s: f32| -> Vec<Part> {
        vec![
            bend(
                &[
                    (-8.4 * s, -0.8 * s),
                    (-8.4 * s, -5.0 * s),
                    (7.8 * s, -5.0 * s),
                ],
                3.0,
            ),
            chevron((8.4 * s, -5.0 * s), (s, 0.0), 3.2, 1.1),
        ]
    };
    more.extend([
        icon(
            "stop",
            STAGE,
            vec![body(rrect(-7.0, -7.0, 14.0, 14.0, 3.2))],
        ),
        icon(
            "record",
            STAGE,
            vec![outline(ring(0.0, 0.0, 8.6)), dot(0.0, 0.0, 4.4)],
        ),
        icon(
            "skip-next",
            STAGE,
            vec![
                body(soft(&[(-7.2, -7.0), (3.8, 0.0), (-7.2, 7.0)], 2.0, true)),
                line(&[(7.2, -6.6), (7.2, 6.6)]),
            ],
        ),
        icon(
            "skip-prev",
            STAGE,
            vec![
                body(soft(&[(7.2, -7.0), (-3.8, 0.0), (7.2, 7.0)], 2.0, true)),
                line(&[(-7.2, -6.6), (-7.2, 6.6)]),
            ],
        ),
        icon("repeat", STAGE, with(loop_arrow(1.0), loop_arrow(-1.0))),
        icon(
            "shuffle",
            STAGE,
            vec![
                bend(&[(-8.6, 5.6), (-4.6, 5.6), (2.0, -5.6), (8.0, -5.6)], 2.4),
                chevron((8.4, -5.6), (1.0, 0.0), 2.9, 1.0),
                bend(&[(-8.6, -5.6), (-4.6, -5.6), (-2.4, -1.87)], 2.0),
                bend(&[(0.0, 2.2), (2.0, 5.6), (8.0, 5.6)], 2.0),
                chevron((8.4, 5.6), (1.0, 0.0), 2.9, 1.0),
            ],
        ),
        icon(
            "waveform",
            STAGE,
            [(-8.0, 2.4), (-4.0, 6.4), (0.0, 9.0), (4.0, 4.4), (8.0, 2.0)]
                .iter()
                .map(|&(x, half): &(f32, f32)| line(&[(x, -half), (x, half)]))
                .collect(),
        ),
        icon(
            "equalizer",
            STAGE,
            of(&icons, "sliders")
                .into_iter()
                .map(|part| spin(part, -90.0))
                .collect(),
        ),
        icon(
            "metronome",
            STAGE,
            vec![
                body(soft(
                    &[(-3.4, -8.6), (3.4, -8.6), (7.2, 8.4), (-7.2, 8.4)],
                    2.0,
                    true,
                )),
                cut(line(&[(-6.2, 4.2), (6.2, 4.2)])),
                cut(line(&[(0.0, 4.2), (2.3, -5.2)])),
                Part {
                    points: ring(1.4, -1.6, 1.5),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "headphones",
            STAGE,
            vec![
                Part {
                    points: arc(0.0, 0.8, 8.2, 180.0, 360.0),
                    closed: false,
                    kind: Kind::Line,
                },
                body(rrect(-9.4, 0.6, 4.6, 8.2, 2.0)),
                body(rrect(4.8, 0.6, 4.6, 8.2, 2.0)),
            ],
        ),
        icon(
            "speaker",
            STAGE,
            vec![
                body(rrect(-6.6, -9.0, 13.2, 18.0, 2.8)),
                Part {
                    points: ring(0.0, 2.8, 3.4),
                    closed: true,
                    kind: Kind::Cut,
                },
                Part {
                    points: ring(0.0, -4.8, 1.3),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        // A stage light on its yoke, aimed down and to the side.
        icon(
            "spotlight",
            STAGE,
            [
                bend(&[(-5.2, -3.0), (-5.2, -8.6), (5.2, -8.6), (5.2, -3.0)], 2.2),
                body(rrect(-3.5, -6.4, 7.0, 8.2, 2.4)),
                line(&[(-2.4, 4.6), (-3.6, 7.8)]),
                line(&[(0.0, 5.0), (0.0, 8.4)]),
                line(&[(2.4, 4.6), (3.6, 7.8)]),
            ]
            .into_iter()
            .map(|part| spin(part, 28.0))
            .collect(),
        ),
        icon(
            "bulb",
            STAGE,
            vec![
                body(soft(
                    &{
                        let mut g = arc(0.0, -2.6, 6.2, 125.0, 415.0);
                        g.extend([(2.8, 4.8), (-2.8, 4.8)]);
                        g
                    },
                    1.2,
                    true,
                )),
                line(&[(-2.4, 7.8), (2.4, 7.8)]),
            ],
        ),
        icon(
            "vinyl",
            STAGE,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                Part {
                    points: ring(0.0, 0.0, 3.2),
                    closed: true,
                    kind: Kind::Cut,
                },
                Part {
                    points: ring(0.0, 0.0, 0.9),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon("broadcast", STAGE, {
            let mut parts = vec![dot(0.0, 0.0, 1.8)];
            for (r, from) in [(4.6, -50.0), (4.6, 130.0), (8.4, -50.0), (8.4, 130.0)] {
                parts.push(Part {
                    points: arc(0.0, 0.0, r, from, from + 100.0),
                    closed: false,
                    kind: Kind::Line,
                });
            }
            parts
        }),
        icon(
            "video",
            STAGE,
            vec![
                body(rrect(-9.2, -5.6, 12.4, 11.2, 2.6)),
                body(soft(
                    &[(4.8, -1.4), (9.2, -4.6), (9.2, 4.6), (4.8, 1.4)],
                    1.2,
                    true,
                )),
            ],
        ),
        icon(
            "stopwatch",
            STAGE,
            vec![
                body(ring(0.0, 1.4, 7.4)),
                cut(line(&[(0.0, 1.4), (0.0, -2.8)])),
                line(&[(-2.2, -9.0), (2.2, -9.0)]),
                line(&[(0.0, -9.0), (0.0, -6.0)]),
            ],
        ),
        icon(
            "playlist",
            STAGE,
            vec![
                line(&[(-8.4, -6.0), (2.4, -6.0)]),
                line(&[(-8.4, -1.0), (0.4, -1.0)]),
                line(&[(-8.4, 4.0), (-2.0, 4.0)]),
                bend(&[(6.2, 4.8), (6.2, -6.6), (9.2, -5.0)], 0.8),
                body(ring(4.0, 5.0, 2.3)),
            ],
        ),
    ]);

    // Redrawn after he turned the first ones down; he chose these from three of each.
    let person = |k: f32, dx: f32, dy: f32, front: bool| -> Vec<Part> {
        placed(of(&icons, "user"), k, dx, dy)
            .into_iter()
            .map(|part| {
                if front {
                    Part {
                        kind: Kind::Cover,
                        ..part
                    }
                } else {
                    part
                }
            })
            .collect()
    };
    more.extend([
        icon(
            "users",
            PAIRS,
            with(person(0.84, 3.4, 0.0, false), person(0.9, -2.8, 1.0, true)),
        ),
        icon(
            "scissors",
            EDIT,
            [
                outline(ring(-4.0, 5.2, 2.7)),
                outline(ring(4.0, 5.2, 2.7)),
                line(&[(-2.5, 2.9), (4.0, -7.8)]),
                line(&[(2.5, 2.9), (-4.0, -7.8)]),
            ]
            .into_iter()
            .map(|part| spin(part, 45.0))
            .collect(),
        ),
    ]);

    // More of doing and editing (approved as block E).
    let rows_of = |widths: [(f32, f32); 4]| -> Vec<Part> {
        widths
            .iter()
            .enumerate()
            .map(|(i, &(from, to))| {
                line(&[(from, -6.0 + 4.0 * i as f32), (to, -6.0 + 4.0 * i as f32)])
            })
            .collect()
    };
    let sorted = |down: bool| -> Vec<Part> {
        let s = if down { 1.0 } else { -1.0 };
        let mut parts = vec![
            line(&[(-5.6, -7.0 * s), (-5.6, 6.8 * s)]),
            chevron((-5.6, 7.2 * s), (0.0, s), 3.2, 1.1),
        ];
        for (i, to) in [8.6, 6.0, 3.4].into_iter().enumerate() {
            parts.push(line(&[
                (0.4, -6.0 + 6.0 * i as f32),
                (to, -6.0 + 6.0 * i as f32),
            ]));
        }
        parts
    };
    // Two arrowheads facing away from a line between them: one full, one its reflection.
    let mirror = || {
        vec![
            body(soft(&[(-3.4, -5.8), (-3.4, 5.8), (-9.4, 0.0)], 1.7, true)),
            outline(soft(&[(3.4, -5.8), (3.4, 5.8), (9.4, 0.0)], 1.7, true)),
            line(&[(0.0, -8.8), (0.0, 8.8)]),
        ]
    };
    let stood = |s: f32| {
        vec![
            line(&[(-8.6, -8.4 * s), (8.6, -8.4 * s)]),
            body(rrect(
                -6.2,
                if 0.0 < s { -5.0 } else { -7.6 },
                4.6,
                12.6,
                1.8,
            )),
            body(rrect(1.6, if 0.0 < s { -5.0 } else { -2.4 }, 4.6, 7.4, 1.8)),
        ]
    };
    more.extend([
        // A stem and two bowls, each bowl an open stroke that runs into the stem.
        icon(
            "bold",
            EDIT2,
            vec![
                line(&[(-4.4, -7.6), (-4.4, 7.6)]),
                Part {
                    points: {
                        let mut g = vec![(-4.4, -7.6)];
                        g.extend(arc(0.6, -3.8, 3.8, -90.0, 90.0));
                        g.push((-4.4, 0.0));
                        g
                    },
                    closed: false,
                    kind: Kind::Line,
                },
                Part {
                    points: {
                        let mut g = vec![(-4.4, 0.0)];
                        g.extend(arc(1.4, 3.8, 3.8, -90.0, 90.0));
                        g.push((-4.4, 7.6));
                        g
                    },
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon(
            "italic",
            EDIT2,
            vec![
                line(&[(-1.0, -7.4), (5.6, -7.4)]),
                line(&[(-5.6, 7.4), (1.0, 7.4)]),
                line(&[(2.3, -7.4), (-2.3, 7.4)]),
            ],
        ),
        icon(
            "underline",
            EDIT2,
            vec![
                Part {
                    points: {
                        let mut u = vec![(-5.0, -8.2)];
                        u.extend(arc(0.0, 0.2, 5.0, 180.0, 0.0));
                        u.push((5.0, -8.2));
                        u
                    },
                    closed: false,
                    kind: Kind::Line,
                },
                line(&[(-6.6, 8.4), (6.6, 8.4)]),
            ],
        ),
        icon(
            "heading",
            EDIT2,
            vec![
                line(&[(-5.4, -7.4), (-5.4, 7.4)]),
                line(&[(5.4, -7.4), (5.4, 7.4)]),
                line(&[(-5.4, 0.0), (5.4, 0.0)]),
            ],
        ),
        icon(
            "text-align-right",
            EDIT2,
            rows_of([(-8.0, 8.0), (-2.0, 8.0), (-8.0, 8.0), (1.0, 8.0)]),
        ),
        icon(
            "text-align-justify",
            EDIT2,
            rows_of([(-8.0, 8.0), (-8.0, 8.0), (-8.0, 8.0), (-8.0, 8.0)]),
        ),
        icon("checklist", EDIT2, {
            let mut parts = Vec::new();
            for y in [-4.6, 4.6] {
                parts.push(bend(
                    &[(-9.0, y - 0.2), (-6.6, y + 2.2), (-2.6, y - 2.6)],
                    0.9,
                ));
                parts.push(line(&[(1.4, y), (8.6, y)]));
            }
            parts
        }),
        icon(
            "indent",
            EDIT2,
            vec![
                line(&[(-8.0, -6.0), (8.0, -6.0)]),
                line(&[(-0.6, -2.0), (8.0, -2.0)]),
                line(&[(-0.6, 2.0), (8.0, 2.0)]),
                line(&[(-8.0, 6.0), (8.0, 6.0)]),
                chevron((-4.0, 0.0), (1.0, 0.0), 2.4, 0.8),
            ],
        ),
        icon("quote", EDIT2, {
            let mut parts = Vec::new();
            for cx in [-4.6, 4.4] {
                parts.push(dot(cx, 3.0, 2.7));
                parts.push(bend(
                    &[(cx - 1.95, 3.0), (cx - 1.95, -1.8), (cx + 1.4, -6.2)],
                    2.4,
                ));
            }
            parts
        }),
        icon("flip-h", EDIT2, mirror()),
        icon(
            "flip-v",
            EDIT2,
            mirror().into_iter().map(|part| spin(part, 90.0)).collect(),
        ),
        icon("select", EDIT2, {
            let mut parts: Vec<Part> = Vec::from(
                [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(sx, sy): (f32, f32)| {
                    bend(
                        &[
                            (8.4 * sx, 4.8 * sy),
                            (8.4 * sx, 8.4 * sy),
                            (4.8 * sx, 8.4 * sy),
                        ],
                        2.2,
                    )
                }),
            );
            parts.extend([
                line(&[(-1.4, -8.4), (1.4, -8.4)]),
                line(&[(-1.4, 8.4), (1.4, 8.4)]),
                line(&[(-8.4, -1.4), (-8.4, 1.4)]),
                line(&[(8.4, -1.4), (8.4, 1.4)]),
            ]);
            parts
        }),
        icon(
            "resize",
            EDIT2,
            vec![
                line(&[(-7.4, 7.4), (7.4, -7.4)]),
                bend(&[(2.2, -8.0), (8.0, -8.0), (8.0, -2.2)], 1.3),
                bend(&[(-8.0, 2.2), (-8.0, 8.0), (-2.2, 8.0)], 1.3),
            ],
        ),
        icon(
            "eraser",
            EDIT2,
            [
                body(rrect(-8.8, -4.2, 17.6, 8.4, 2.4)),
                cut(line(&[(-1.6, -4.2), (-1.6, 4.2)])),
            ]
            .into_iter()
            .map(|part| spin(part, -40.0))
            .collect(),
        ),
        icon(
            "eyedropper",
            EDIT2,
            [
                body(rrect(-2.7, -9.4, 5.4, 6.0, 2.2)),
                line(&[(-4.2, -3.0), (4.2, -3.0)]),
                body(soft(
                    &[
                        (-2.2, -3.0),
                        (2.2, -3.0),
                        (2.2, 4.4),
                        (0.0, 8.6),
                        (-2.2, 4.4),
                    ],
                    1.0,
                    true,
                )),
            ]
            .into_iter()
            .map(|part| spin(part, 45.0))
            .collect(),
        ),
        icon("ruler", EDIT2, {
            let mut parts = vec![body(rrect(-9.4, -3.6, 18.8, 7.2, 2.0))];
            for (i, x) in [-5.6, -1.9, 1.9, 5.6].into_iter().enumerate() {
                parts.push(cut(line(&[
                    (x, -3.6),
                    (x, if i % 2 == 0 { -0.4 } else { -1.6 }),
                ])));
            }
            parts.into_iter().map(|part| spin(part, -45.0)).collect()
        }),
        icon(
            "magnet",
            EDIT2,
            vec![
                body(soft(
                    &{
                        let mut m = vec![(-7.6, -8.0), (-2.6, -8.0), (-2.6, 0.4)];
                        m.extend(arc(0.0, 0.4, 2.6, 180.0, 0.0).into_iter().skip(1));
                        m.extend([(2.6, -8.0), (7.6, -8.0), (7.6, 0.4)]);
                        m.extend(arc(0.0, 0.4, 7.6, 0.0, 180.0).into_iter().skip(1));
                        m
                    },
                    1.2,
                    true,
                )),
                cut(line(&[(-7.6, -4.2), (-2.6, -4.2)])),
                cut(line(&[(2.6, -4.2), (7.6, -4.2)])),
            ],
        ),
        icon(
            "history",
            EDIT2,
            vec![
                bend(
                    &{
                        let mut h = arc(0.0, 0.0, 8.4, 180.0, -135.0);
                        h.push((-8.8, -4.4));
                        h
                    },
                    1.0,
                ),
                bend(&[(-8.8, -8.8), (-8.8, -4.4), (-4.4, -4.4)], 1.2),
                bend(&[(0.0, -4.4), (0.0, 0.2), (3.4, 2.0)], 0.8),
            ],
        ),
        icon(
            "check-all",
            EDIT2,
            vec![
                bend(&[(-9.0, 0.8), (-5.2, 4.6), (2.6, -4.4)], 1.2),
                bend(&[(-0.8, 2.9), (0.9, 4.6), (9.0, -4.4)], 1.2),
            ],
        ),
        icon(
            "print",
            EDIT2,
            vec![
                bend(&[(-5.4, -3.4), (-5.4, -8.6), (5.4, -8.6), (5.4, -3.4)], 1.8),
                body(rrect(-9.0, -3.4, 18.0, 9.2, 2.6)),
                Part {
                    points: rrect(-5.4, 2.0, 10.8, 7.0, 1.6),
                    closed: true,
                    kind: Kind::Cover,
                },
                Part {
                    points: ring(5.8, -0.5, 0.95),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon("align-top", EDIT2, stood(1.0)),
        icon("align-bottom", EDIT2, stood(-1.0)),
        icon(
            "distribute-h",
            EDIT2,
            vec![
                line(&[(-8.4, -8.0), (-8.4, 8.0)]),
                line(&[(8.4, -8.0), (8.4, 8.0)]),
                body(rrect(-2.7, -6.0, 5.4, 12.0, 2.0)),
            ],
        ),
        icon("bezier", EDIT2, {
            let (a, c, b) = (
                (-7.2_f32, 4.6_f32),
                (0.0_f32, -11.4_f32),
                (7.2_f32, 4.6_f32),
            );
            let curve: Vec<(f32, f32)> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    let u = 1.0 - t;
                    (
                        u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                        u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
                    )
                })
                .collect();
            let square = |cx: f32, cy: f32| Part {
                points: rrect(cx - 1.7, cy - 1.7, 3.4, 3.4, 0.9),
                closed: true,
                kind: Kind::Dot,
            };
            vec![
                line(&[(-6.6, -3.4), (6.6, -3.4)]),
                Part {
                    points: curve,
                    closed: false,
                    kind: Kind::Line,
                },
                dot(-7.2, -3.4, 1.2),
                dot(7.2, -3.4, 1.2),
                square(0.0, -3.4),
                square(-7.2, 4.6),
                square(7.2, 4.6),
            ]
        }),
        icon(
            "shapes",
            EDIT2,
            vec![
                body(soft(&[(0.0, -9.0), (5.2, -1.2), (-5.2, -1.2)], 1.3, true)),
                body(ring(-4.6, 5.2, 3.6)),
                body(rrect(1.6, 1.8, 7.2, 7.2, 2.0)),
            ],
        ),
        icon(
            "cursor",
            EDIT2,
            vec![body(soft(
                &[(-6.6, -8.4), (7.6, -2.6), (1.4, 0.2), (-1.2, 7.6)],
                1.6,
                true,
            ))],
        ),
        icon("sort-down", EDIT2, sorted(true)),
        icon("sort-up", EDIT2, sorted(false)),
    ]);

    // Block D: things and places.
    let glass = |pts: &[(f32, f32)], r: f32| body(soft(pts, r, true));
    more.extend([
        icon(
            "cart",
            PLACES,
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
            ],
        ),
        icon(
            "bag",
            PLACES,
            vec![
                Part {
                    points: arc(0.0, -4.2, 3.6, 180.0, 360.0),
                    closed: false,
                    kind: Kind::Line,
                },
                glass(&[(-7.2, -4.2), (7.2, -4.2), (8.2, 8.4), (-8.2, 8.4)], 2.2),
            ],
        ),
        icon(
            "card",
            PLACES,
            vec![
                body(rrect(-9.2, -6.4, 18.4, 12.8, 2.8)),
                cut(line(&[(-9.2, -2.2), (9.2, -2.2)])),
                cut(line(&[(-5.6, 2.6), (-2.2, 2.6)])),
            ],
        ),
        icon(
            "wallet",
            PLACES,
            vec![
                body(rrect(-9.0, -6.6, 18.0, 13.6, 2.8)),
                Part {
                    points: rrect(2.8, -2.4, 6.2, 5.2, 1.9),
                    closed: true,
                    kind: Kind::Cover,
                },
            ],
        ),
        icon(
            "ticket",
            PLACES,
            vec![
                glass(
                    &{
                        let mut k = vec![(-9.2, -5.8), (9.2, -5.8), (9.2, -2.2)];
                        k.extend(arc(9.2, 0.0, 2.2, 270.0, 90.0).into_iter().skip(1));
                        k.extend([(9.2, 5.8), (-9.2, 5.8), (-9.2, 2.2)]);
                        k.extend(arc(-9.2, 0.0, 2.2, 90.0, -90.0).into_iter().skip(1));
                        k
                    },
                    1.6,
                ),
                cut(line(&[(3.2, -3.6), (3.2, -1.4)])),
                cut(line(&[(3.2, 1.4), (3.2, 3.6)])),
            ],
        ),
        icon(
            "map",
            PLACES,
            vec![
                glass(
                    &[
                        (-9.0, -5.6),
                        (-3.0, -8.0),
                        (3.0, -5.6),
                        (9.0, -8.0),
                        (9.0, 5.6),
                        (3.0, 8.0),
                        (-3.0, 5.6),
                        (-9.0, 8.0),
                    ],
                    1.4,
                ),
                cut(line(&[(-3.0, -8.0), (-3.0, 5.6)])),
                cut(line(&[(3.0, -5.6), (3.0, 8.0)])),
            ],
        ),
        icon(
            "compass",
            PLACES,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                Part {
                    points: soft(
                        &[(3.8, -3.8), (1.3, 1.3), (-3.8, 3.8), (-1.3, -1.3)],
                        0.7,
                        true,
                    ),
                    closed: true,
                    kind: Kind::CutBody,
                },
            ],
        ),
        icon(
            "smartphone",
            PLACES,
            vec![
                body(rrect(-5.6, -9.2, 11.2, 18.4, 2.8)),
                cut(line(&[(-1.6, 6.2), (1.6, 6.2)])),
            ],
        ),
        icon(
            "laptop",
            PLACES,
            vec![
                body(rrect(-7.4, -7.0, 14.8, 10.6, 2.0)),
                line(&[(-9.4, 6.8), (9.4, 6.8)]),
            ],
        ),
        icon(
            "monitor",
            PLACES,
            vec![
                body(rrect(-9.2, -8.0, 18.4, 12.4, 2.6)),
                line(&[(0.0, 4.4), (0.0, 8.2)]),
                line(&[(-4.0, 8.2), (4.0, 8.2)]),
            ],
        ),
        icon(
            "book",
            PLACES,
            vec![
                body(rrect(-7.0, -9.0, 14.0, 18.0, 2.6)),
                cut(line(&[(-3.4, -9.0), (-3.4, 9.0)])),
                cut(line(&[(-0.4, -4.6), (3.6, -4.6)])),
            ],
        ),
        icon(
            "trophy",
            PLACES,
            vec![
                Part {
                    points: arc(-5.4, -5.2, 2.8, 90.0, 270.0),
                    closed: false,
                    kind: Kind::Line,
                },
                Part {
                    points: arc(5.4, -5.2, 2.8, -90.0, 90.0),
                    closed: false,
                    kind: Kind::Line,
                },
                glass(
                    &{
                        let mut c = vec![(-5.4, -8.4), (5.4, -8.4), (5.4, -3.0)];
                        c.extend(arc(0.0, -3.0, 5.4, 0.0, 180.0).into_iter().skip(1));
                        c
                    },
                    1.4,
                ),
                line(&[(0.0, 2.4), (0.0, 8.4)]),
                line(&[(-4.0, 8.4), (4.0, 8.4)]),
            ],
        ),
        icon(
            "umbrella",
            PLACES,
            vec![
                glass(&arc(0.0, 0.4, 8.8, 180.0, 360.0), 1.2),
                Part {
                    points: {
                        let mut h = vec![(0.0, 0.4)];
                        h.extend(arc(-2.0, 6.6, 2.0, 0.0, 160.0));
                        h
                    },
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon("building", PLACES, {
            let mut parts = vec![
                body(rrect(-6.4, -8.8, 12.8, 17.6, 2.2)),
                cut(bend(
                    &[(-1.8, 8.8), (-1.8, 4.6), (1.8, 4.6), (1.8, 8.8)],
                    0.8,
                )),
            ];
            for (x, y) in [(-2.6, -4.8), (2.6, -4.8), (-2.6, -0.6), (2.6, -0.6)] {
                parts.push(Part {
                    points: ring(x, y, 1.05),
                    closed: true,
                    kind: Kind::CutDot,
                });
            }
            parts
        }),
        icon(
            "target",
            PLACES,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                Part {
                    points: ring(0.0, 0.0, 4.8),
                    closed: true,
                    kind: Kind::Cut,
                },
                Part {
                    points: ring(0.0, 0.0, 1.6),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "hourglass",
            PLACES,
            vec![
                line(&[(-7.2, -8.6), (7.2, -8.6)]),
                line(&[(-7.2, 8.6), (7.2, 8.6)]),
                glass(
                    &[
                        (-5.4, -8.6),
                        (5.4, -8.6),
                        (5.4, -5.0),
                        (1.2, 0.0),
                        (5.4, 5.0),
                        (5.4, 8.6),
                        (-5.4, 8.6),
                        (-5.4, 5.0),
                        (-1.2, 0.0),
                        (-5.4, -5.0),
                    ],
                    1.4,
                ),
            ],
        ),
        icon(
            "alarm",
            PLACES,
            vec![
                line(&[(-8.4, -5.4), (-5.2, -8.4)]),
                line(&[(8.4, -5.4), (5.2, -8.4)]),
                body(ring(0.0, 1.0, 7.2)),
                cut(bend(&[(0.0, -3.0), (0.0, 1.2), (2.8, 2.8)], 0.8)),
            ],
        ),
        icon(
            "anchor",
            PLACES,
            vec![
                outline(ring(0.0, -6.6, 2.2)),
                line(&[(0.0, -4.4), (0.0, 8.6)]),
                line(&[(-3.4, -1.4), (3.4, -1.4)]),
                Part {
                    points: arc(0.0, 1.4, 7.4, 20.0, 160.0),
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon(
            "infinity",
            PLACES,
            vec![outline(
                (0..48)
                    .map(|i| {
                        let (sin, cos) = (i as f32 * 7.5).to_radians().sin_cos();
                        (
                            8.8 * cos / (1.0 + sin * sin),
                            8.8 * 1.35 * sin * cos / (1.0 + sin * sin),
                        )
                    })
                    .collect(),
            )],
        ),
        icon(
            "smile",
            PLACES,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                Part {
                    points: ring(-3.0, -2.2, 1.1),
                    closed: true,
                    kind: Kind::CutDot,
                },
                Part {
                    points: ring(3.0, -2.2, 1.1),
                    closed: true,
                    kind: Kind::CutDot,
                },
                cut(Part {
                    points: arc(0.0, 0.6, 4.4, 25.0, 155.0),
                    closed: false,
                    kind: Kind::Line,
                }),
            ],
        ),
        icon(
            "thermometer",
            PLACES,
            vec![
                glass(
                    &{
                        let mut th = arc(0.0, -6.8, 2.2, 180.0, 360.0);
                        th.extend(arc(0.0, 5.2, 3.8, -54.6, 234.6));
                        th
                    },
                    0.8,
                ),
                cut(line(&[(0.0, 3.4), (0.0, -3.0)])),
                Part {
                    points: ring(0.0, 5.2, 1.7),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
        icon(
            "rain",
            PLACES,
            with(
                placed(of(&icons, "cloud"), 0.82, 0.0, -2.8),
                vec![
                    line(&[(-4.0, 6.2), (-4.8, 9.0)]),
                    line(&[(0.2, 6.2), (-0.6, 9.0)]),
                    line(&[(4.4, 6.2), (3.6, 9.0)]),
                ],
            ),
        ),
    ]);

    // Three of block D that he found inexact, redrawn; these are the ones he chose.
    more.extend([
        icon(
            "coffee",
            PLACES,
            vec![
                line(&[(-4.2, -8.8), (-4.2, -6.2)]),
                line(&[(-1.2, -8.8), (-1.2, -6.2)]),
                line(&[(1.8, -8.8), (1.8, -6.2)]),
                Part {
                    points: arc(5.0, 1.4, 2.9, -90.0, 90.0),
                    closed: false,
                    kind: Kind::Line,
                },
                body(ease(
                    &[(-7.4, -3.2), (5.0, -3.2), (5.0, 8.4), (-7.4, 8.4)],
                    true,
                    |q| if q.1 < 0.0 { 1.0 } else { 4.2 },
                )),
            ],
        ),
        icon(
            "leaf",
            PLACES,
            [
                line(&[(-10.2, 0.0), (-6.4, 0.0)]),
                body(ease(
                    &{
                        let mut f = arc(0.0, 5.7, 10.9, -148.5, -31.5);
                        f.extend(arc(0.0, -5.7, 10.9, 31.5, 148.5).into_iter().skip(1));
                        f.pop();
                        f
                    },
                    true,
                    |q| if 0.0 < q.0 { 0.9 } else { 3.0 },
                )),
                cut(line(&[(-6.4, 0.0), (3.4, 0.0)])),
            ]
            .into_iter()
            .map(|part| spin(part, -45.0))
            .collect(),
        ),
        icon(
            "gift",
            PLACES,
            vec![
                outline(ring(-2.6, -8.0, 1.9)),
                outline(ring(2.6, -8.0, 1.9)),
                body(rrect(-8.2, -2.4, 16.4, 10.8, 2.2)),
                body(rrect(-9.2, -6.2, 18.4, 4.2, 1.4)),
                cut(line(&[(0.0, -6.2), (0.0, 8.4)])),
            ],
        ),
    ]);

    // Block F: making things, and data.
    let ellipse = |cy: f32, from: f32, to: f32| -> Vec<(f32, f32)> {
        arc(0.0, 0.0, 1.0, from, to)
            .into_iter()
            .map(|(x, y)| (7.4 * x, cy + 2.8 * y))
            .collect()
    };
    let brace = |s: f32| {
        bend(
            &[
                (-3.0 * s, -8.4),
                (-5.4 * s, -8.4),
                (-5.4 * s, -2.0),
                (-8.0 * s, 0.0),
                (-5.4 * s, 2.0),
                (-5.4 * s, 8.4),
                (-3.0 * s, 8.4),
            ],
            1.6,
        )
    };
    let hole = |x: f32, y: f32, r: f32| Part {
        points: ring(x, y, r),
        closed: true,
        kind: Kind::CutDot,
    };
    more.extend([
        icon(
            "sparkles",
            MAKE,
            with(
                vec![body(soft(
                    &(0..8)
                        .map(|i| {
                            let (sin, cos) = (i as f32 * 45.0 - 90.0).to_radians().sin_cos();
                            let r = if i % 2 == 0 { 7.6 } else { 3.0 };
                            (-1.4 + r * cos, 1.2 + r * sin)
                        })
                        .collect::<Vec<_>>(),
                    1.0,
                    true,
                ))],
                plus_at(6.6, -6.4, 2.4, false),
            ),
        ),
        icon(
            "wand",
            MAKE,
            with(
                with(
                    with(
                        vec![line(&[(-8.4, 8.4), (1.8, -1.8)])],
                        plus_at(6.0, -6.0, 2.6, false),
                    ),
                    plus_at(-3.8, -6.6, 1.4, false),
                ),
                plus_at(6.8, 2.8, 1.4, false),
            ),
        ),
        icon("bug", MAKE, {
            let mut parts = vec![
                Part {
                    points: arc(0.0, -4.2, 3.2, 180.0, 360.0),
                    closed: false,
                    kind: Kind::Line,
                },
                line(&[(-2.0, -7.0), (-3.8, -9.2)]),
                line(&[(2.0, -7.0), (3.8, -9.2)]),
            ];
            for s in [-1.0, 1.0] {
                parts.extend([
                    line(&[(4.6 * s, -0.6), (8.6 * s, -2.4)]),
                    line(&[(4.6 * s, 2.6), (9.0 * s, 2.6)]),
                    line(&[(4.6 * s, 5.6), (8.6 * s, 7.6)]),
                ]);
            }
            parts.extend([
                body(rrect(-4.6, -4.2, 9.2, 12.6, 4.6)),
                cut(line(&[(0.0, -0.8), (0.0, 8.4)])),
            ]);
            parts
        }),
        icon(
            "branch",
            MAKE,
            vec![
                line(&[(-5.6, -8.8), (-5.6, 3.3)]),
                bend(&[(5.6, -3.3), (5.6, 6.0), (-2.9, 6.0)], 7.5),
                outline(ring(-5.6, 6.0, 2.7)),
                outline(ring(5.6, -6.0, 2.7)),
            ],
        ),
        icon("braces", MAKE, vec![brace(1.0), brace(-1.0)]),
        icon(
            "database",
            MAKE,
            vec![
                body({
                    let mut c = ellipse(-5.8, 180.0, 360.0);
                    c.extend(ellipse(5.8, 0.0, 180.0));
                    c
                }),
                cut(Part {
                    points: ellipse(-5.8, 0.0, 180.0),
                    closed: false,
                    kind: Kind::Line,
                }),
                cut(Part {
                    points: ellipse(0.0, 0.0, 180.0),
                    closed: false,
                    kind: Kind::Line,
                }),
            ],
        ),
        icon(
            "server",
            MAKE,
            vec![
                body(rrect(-8.6, -8.2, 17.2, 7.2, 2.2)),
                body(rrect(-8.6, 1.0, 17.2, 7.2, 2.2)),
                hole(-5.2, -4.6, 1.05),
                hole(-5.2, 4.6, 1.05),
                cut(line(&[(0.8, -4.6), (5.2, -4.6)])),
                cut(line(&[(0.8, 4.6), (5.2, 4.6)])),
            ],
        ),
        icon("chip", MAKE, {
            let mut parts = Vec::new();
            for x in [-2.6, 2.6] {
                parts.extend([
                    line(&[(x, -9.0), (x, -5.8)]),
                    line(&[(x, 5.8), (x, 9.0)]),
                    line(&[(-9.0, x), (-5.8, x)]),
                    line(&[(5.8, x), (9.0, x)]),
                ]);
            }
            parts.extend([
                body(rrect(-5.8, -5.8, 11.6, 11.6, 2.2)),
                Part {
                    points: rrect(-2.4, -2.4, 4.8, 4.8, 1.0),
                    closed: true,
                    kind: Kind::Cut,
                },
            ]);
            parts
        }),
        icon(
            "table",
            MAKE,
            vec![
                body(rrect(-8.6, -7.4, 17.2, 14.8, 2.6)),
                cut(line(&[(-8.6, -2.4), (8.6, -2.4)])),
                cut(line(&[(-8.6, 2.6), (8.6, 2.6)])),
                cut(line(&[(-2.8, -7.4), (-2.8, 7.4)])),
            ],
        ),
        icon(
            "kanban",
            MAKE,
            vec![
                body(rrect(-8.6, -7.6, 4.6, 15.2, 1.8)),
                body(rrect(-2.3, -7.6, 4.6, 9.6, 1.8)),
                body(rrect(4.0, -7.6, 4.6, 12.4, 1.8)),
            ],
        ),
        icon(
            "pie",
            MAKE,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                cut(line(&[(0.0, 0.0), (0.0, -8.6)])),
                cut(line(&[(0.0, 0.0), (7.45, 4.3)])),
            ],
        ),
        icon(
            "trend",
            MAKE,
            vec![
                bend(&[(-8.6, 5.6), (-2.8, -0.4), (1.0, 3.2), (8.2, -5.2)], 1.0),
                bend(&[(3.6, -5.6), (8.6, -5.6), (8.6, -0.6)], 1.2),
            ],
        ),
        icon(
            "hash",
            MAKE,
            vec![
                line(&[(-2.4, -8.2), (-4.4, 8.2)]),
                line(&[(4.4, -8.2), (2.4, 8.2)]),
                line(&[(-8.0, -3.2), (8.4, -3.2)]),
                line(&[(-8.4, 3.2), (8.0, 3.2)]),
            ],
        ),
        icon(
            "at",
            MAKE,
            vec![
                outline(ring(0.0, 0.0, 3.5)),
                Part {
                    points: {
                        let mut a = vec![(3.5, -3.5), (3.5, 1.2)];
                        a.extend(arc(5.95, 1.2, 2.45, 180.0, 0.0).into_iter().skip(1));
                        a.extend(arc(0.0, 0.0, 8.5, 8.1, -300.0).into_iter().skip(1));
                        a
                    },
                    closed: false,
                    kind: Kind::Line,
                },
            ],
        ),
        icon("command", MAKE, {
            let mut parts = Vec::new();
            for v in [-2.8, 2.8] {
                parts.extend([line(&[(v, -5.6), (v, 5.6)]), line(&[(-5.6, v), (5.6, v)])]);
            }
            for (cx, cy, from, to) in [
                (-5.6, -5.6, 0.0, -270.0),
                (5.6, -5.6, 180.0, 450.0),
                (-5.6, 5.6, 0.0, 270.0),
                (5.6, 5.6, 180.0, -90.0),
            ] {
                parts.push(Part {
                    points: arc(cx, cy, 2.8, from, to),
                    closed: false,
                    kind: Kind::Line,
                });
            }
            parts
        }),
        icon(
            "colours",
            MAKE,
            vec![
                body(ring(0.0, -3.4, 5.0)),
                Part {
                    points: ring(-3.7, 3.0, 5.0),
                    closed: true,
                    kind: Kind::Cover,
                },
                Part {
                    points: ring(3.7, 3.0, 5.0),
                    closed: true,
                    kind: Kind::Cover,
                },
            ],
        ),
        icon(
            "flow",
            MAKE,
            vec![
                bend(&[(-2.6, -5.0), (0.0, -5.0), (0.0, 5.0), (2.6, 5.0)], 2.4),
                body(rrect(-9.0, -7.6, 6.4, 5.2, 1.7)),
                body(rrect(2.6, 2.4, 6.4, 5.2, 1.7)),
            ],
        ),
        icon(
            "keyframe",
            MAKE,
            vec![body(soft(
                &[(0.0, -7.6), (7.6, 0.0), (0.0, 7.6), (-7.6, 0.0)],
                1.8,
                true,
            ))],
        ),
        icon(
            "qr",
            MAKE,
            vec![
                body(rrect(-8.6, -8.6, 6.6, 6.6, 1.9)),
                hole(-5.3, -5.3, 1.05),
                body(rrect(2.0, -8.6, 6.6, 6.6, 1.9)),
                hole(5.3, -5.3, 1.05),
                body(rrect(-8.6, 2.0, 6.6, 6.6, 1.9)),
                hole(-5.3, 5.3, 1.05),
                dot(3.4, 3.4, 1.3),
                dot(7.2, 3.4, 1.3),
                dot(3.4, 7.2, 1.3),
                dot(7.2, 7.2, 1.3),
            ],
        ),
        icon(
            "robot",
            MAKE,
            vec![
                line(&[(0.0, -4.6), (0.0, -7.6)]),
                dot(0.0, -8.4, 1.5),
                line(&[(-9.4, 0.2), (-9.4, 3.0)]),
                line(&[(9.4, 0.2), (9.4, 3.0)]),
                body(rrect(-7.2, -4.6, 14.4, 12.4, 3.2)),
                hole(-3.0, 0.4, 1.35),
                hole(3.0, 0.4, 1.35),
                cut(line(&[(-2.0, 4.4), (2.0, 4.4)])),
            ],
        ),
        icon(
            "flask",
            MAKE,
            vec![
                line(&[(-4.0, -8.6), (4.0, -8.6)]),
                body(ease(
                    &[
                        (-2.4, -8.6),
                        (2.4, -8.6),
                        (2.4, -2.2),
                        (8.0, 8.4),
                        (-8.0, 8.4),
                        (-2.4, -2.2),
                    ],
                    true,
                    |q| if q.1 < -5.0 { 0.5 } else { 1.8 },
                )),
                cut(line(&[(-4.9, 3.4), (4.9, 3.4)])),
            ],
        ),
    ]);

    // The timeline he chose from three: clips on three tracks, and a playhead that passes behind them.
    let clip = |x: f32, y: f32, w: f32| Part {
        points: rrect(x, y, w, 4.0, 1.7),
        closed: true,
        kind: Kind::Cover,
    };
    more.push(icon(
        "timeline",
        MAKE,
        vec![
            line(&[(3.6, -9.4), (3.6, 9.4)]),
            clip(-8.6, -7.6, 8.6),
            clip(-3.0, -2.0, 11.6),
            clip(-6.6, 3.6, 6.8),
        ],
    ));

    // Block G: the stage in depth.
    let pin = |x: f32, y: f32, r: f32| Part {
        points: ring(x, y, r),
        closed: true,
        kind: Kind::CutDot,
    };
    let curl = |y: f32, to: f32, down: bool| -> Part {
        // A line of air that ends in a curl.
        let mut w = vec![(-8.6, y), (to, y)];
        if down {
            w.extend(arc(to, y + 2.4, 2.4, -90.0, 150.0).into_iter().skip(1))
        } else {
            w.extend(arc(to, y - 2.4, 2.4, 90.0, -150.0).into_iter().skip(1))
        }
        Part {
            points: w,
            closed: false,
            kind: Kind::Line,
        }
    };
    more.extend([
        icon(
            "moving-head",
            RIG,
            vec![
                bend(&[(-6.0, -4.6), (-6.0, 3.0), (6.0, 3.0), (6.0, -4.6)], 2.4),
                line(&[(0.0, 3.0), (0.0, 5.6)]),
                body(rrect(-5.0, 5.6, 10.0, 3.2, 1.4)),
                body(ring(0.0, -3.6, 3.9)),
                pin(0.0, -3.6, 1.5),
            ],
        ),
        icon(
            "haze",
            RIG,
            vec![
                curl(-2.4, 4.2, false),
                curl(2.4, 6.4, true),
                line(&[(-8.6, 7.0), (0.6, 7.0)]),
            ],
        ),
        icon(
            "xlr",
            RIG,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                cut(line(&[(0.0, -8.6), (0.0, -6.0)])),
                pin(-3.4, -1.4, 1.35),
                pin(3.4, -1.4, 1.35),
                pin(0.0, 3.8, 1.35),
            ],
        ),
        icon("mixer", RIG, {
            let mut parts = vec![body(rrect(-9.0, -7.6, 18.0, 15.2, 2.6))];
            for (x, cap) in [(-4.6, 2.0), (0.0, -1.4), (4.6, 3.2)] {
                parts.push(cut(line(&[(x, -4.6), (x, 4.8)])));
                parts.push(pin(x, cap, 1.6));
            }
            parts
        }),
        icon(
            "turntable",
            RIG,
            vec![
                body(rrect(-9.0, -8.0, 18.0, 16.0, 2.8)),
                Part {
                    points: ring(-1.8, 0.4, 5.0),
                    closed: true,
                    kind: Kind::Cut,
                },
                pin(-1.8, 0.4, 1.1),
                cut(bend(&[(6.4, -5.4), (6.4, 1.8), (4.2, 4.4)], 1.0)),
            ],
        ),
        icon(
            "pulse",
            RIG,
            vec![bend(
                &[
                    (-9.0, 1.0),
                    (-4.6, 1.0),
                    (-2.2, -5.8),
                    (1.2, 6.6),
                    (3.4, 1.0),
                    (9.0, 1.0),
                ],
                0.8,
            )],
        ),
        icon("colour-wheel", RIG, {
            let mut parts = vec![
                body(ring(0.0, 0.0, 8.6)),
                Part {
                    points: ring(0.0, 0.0, 3.2),
                    closed: true,
                    kind: Kind::Cut,
                },
            ];
            for i in 0..6 {
                let (sin, cos) = (i as f32 * 60.0 + 30.0).to_radians().sin_cos();
                parts.push(cut(line(&[(3.2 * cos, 3.2 * sin), (8.6 * cos, 8.6 * sin)])));
            }
            parts
        }),
        icon(
            "dimmer",
            RIG,
            vec![
                outline(ring(0.6, 0.0, 5.2)),
                body(soft(&arc(0.6, 0.0, 5.2, 90.0, 270.0), 0.8, true)),
                line(&[(-9.2, 0.0), (-7.0, 0.0)]),
                line(&[(-6.6, -6.4), (-5.0, -4.8)]),
                line(&[(-6.6, 6.4), (-5.0, 4.8)]),
                line(&[(0.6, -9.0), (0.6, -7.2)]),
                line(&[(0.6, 9.0), (0.6, 7.2)]),
            ],
        ),
        icon("bulb-off", RIG, slashed(of(&more, "bulb"))),
        icon("spotlight-off", RIG, slashed(of(&more, "spotlight"))),
        icon(
            "sync",
            RIG,
            vec![
                Part {
                    points: arc(0.0, 0.0, 7.6, 200.0, 340.0),
                    closed: false,
                    kind: Kind::Line,
                },
                bend(&[(7.6, -7.4), (7.6, -2.6), (2.8, -2.6)], 1.2),
                Part {
                    points: arc(0.0, 0.0, 7.6, 20.0, 160.0),
                    closed: false,
                    kind: Kind::Line,
                },
                bend(&[(-7.6, 7.4), (-7.6, 2.6), (-2.8, 2.6)], 1.2),
            ],
        ),
        icon(
            "sine",
            RIG,
            vec![Part {
                points: (0..=36)
                    .map(|i| {
                        let x = -9.0 + 0.5 * i as f32;
                        (x, -5.2 * (x * std::f32::consts::PI / 9.0).sin())
                    })
                    .collect(),
                closed: false,
                kind: Kind::Line,
            }],
        ),
        icon(
            "knob",
            RIG,
            vec![
                Part {
                    points: arc(0.0, 0.6, 9.2, 135.0, 405.0),
                    closed: false,
                    kind: Kind::Line,
                },
                body(ring(0.0, 0.6, 5.8)),
                cut(line(&[(0.9, -0.5), (3.0, -3.0)])),
            ],
        ),
        icon(
            "keys",
            RIG,
            vec![
                body(rrect(-9.0, -6.4, 18.0, 12.8, 2.4)),
                Part {
                    points: rrect(-4.4, -6.4, 2.8, 6.8, 0.8),
                    closed: true,
                    kind: Kind::CutDot,
                },
                Part {
                    points: rrect(1.6, -6.4, 2.8, 6.8, 0.8),
                    closed: true,
                    kind: Kind::CutDot,
                },
                cut(line(&[(-3.0, 0.4), (-3.0, 6.4)])),
                cut(line(&[(3.0, 0.4), (3.0, 6.4)])),
            ],
        ),
    ]);

    // Four of block G that were redrawn two ways each; these are the ones he chose.
    more.extend([
        icon("laser", RIG, {
            let mut parts = vec![body(rrect(-3.4, 5.6, 6.8, 3.6, 1.5))];
            for deg in [-52.0_f32, -26.0, 0.0, 26.0, 52.0] {
                let (sin, cos) = deg.to_radians().sin_cos();
                // Each beam runs to the edge of the icon's box.
                let reach = if sin.abs() < 0.01 {
                    14.0
                } else {
                    (9.4 / sin.abs()).min(14.0)
                };
                parts.push(line(&[
                    (2.6 * sin, 5.0 - 2.6 * cos),
                    (reach * sin, 5.0 - reach * cos),
                ]));
            }
            parts
        }),
        icon("truss", RIG, {
            // Two rails, end plates, and a zigzag of braces between them.
            let pts: Vec<(f32, f32)> = (0..=6)
                .map(|i| {
                    (
                        -9.2 + 18.4 * i as f32 / 6.0,
                        if i % 2 == 0 { 3.8 } else { -3.8 },
                    )
                })
                .collect();
            vec![
                line(&[(-9.2, -3.8), (9.2, -3.8)]),
                line(&[(-9.2, 3.8), (9.2, 3.8)]),
                bend(&pts, 0.5),
                line(&[(-9.2, -3.8), (-9.2, 3.8)]),
                line(&[(9.2, -3.8), (9.2, 3.8)]),
            ]
        }),
        icon("strobe", RIG, {
            let mut parts = vec![
                body(rrect(-6.4, -3.6, 12.8, 7.2, 2.4)),
                cut(line(&[(-3.4, 0.0), (3.4, 0.0)])),
            ];
            for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                parts.push(line(&[(7.6 * sx, 5.2 * sy), (9.4 * sx, 7.0 * sy)]));
            }
            parts.extend([
                line(&[(0.0, -6.4), (0.0, -9.0)]),
                line(&[(0.0, 6.4), (0.0, 9.0)]),
            ]);
            parts
        }),
        icon(
            "crossfader",
            RIG,
            vec![
                outline(rrect(-9.2, -2.2, 18.4, 4.4, 2.2)),
                Part {
                    points: rrect(0.4, -5.4, 5.0, 10.8, 1.9),
                    closed: true,
                    kind: Kind::Cover,
                },
            ],
        ),
    ]);

    // Block H: weather, people and a few more (approved 2026-12-06).
    let face = |mouth: Part| -> Vec<Part> {
        vec![
            body(ring(0.0, 0.0, 8.6)),
            Part {
                points: ring(-3.0, -2.2, 1.1),
                closed: true,
                kind: Kind::CutDot,
            },
            Part {
                points: ring(3.0, -2.2, 1.1),
                closed: true,
                kind: Kind::CutDot,
            },
            cut(mouth),
        ]
    };
    more.extend([
        icon("snow", WORLD, {
            let mut parts = Vec::new();
            for i in 0..3 {
                let (sin, cos) = (i as f32 * 60.0 + 90.0).to_radians().sin_cos();
                parts.push(line(&[(-8.8 * cos, -8.8 * sin), (8.8 * cos, 8.8 * sin)]));
                // A small arrowhead near each end of the arm, pointing outward.
                for s in [-1.0, 1.0] {
                    let (ex, ey) = (5.2 * cos * s, 5.2 * sin * s);
                    let tip = |deg: f32| {
                        let (a, b) = deg.to_radians().sin_cos();
                        ((cos * b - sin * a) * 2.6 * s, (sin * b + cos * a) * 2.6 * s)
                    };
                    let (l, r) = (tip(52.0), tip(-52.0));
                    parts.push(bend(
                        &[(ex + l.0, ey + l.1), (ex, ey), (ex + r.0, ey + r.1)],
                        0.6,
                    ));
                }
            }
            parts
        }),
        icon(
            "flame",
            WORLD,
            vec![body(soft(
                &[
                    (0.8, -9.0),
                    (5.6, -2.0),
                    (6.6, 2.8),
                    (4.2, 7.2),
                    (0.0, 8.8),
                    (-4.2, 7.2),
                    (-6.6, 2.8),
                    (-4.8, -1.4),
                    (-2.4, 0.6),
                    (-1.6, -4.6),
                ],
                2.2,
                true,
            ))],
        ),
        icon(
            "sunrise",
            WORLD,
            vec![
                line(&[(0.0, -8.8), (0.0, -6.4)]),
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
            ],
        ),
        icon("cloud-sun", WORLD, {
            // A small sun with four clear rays, so that it does not read as a gear.
            let mut parts = vec![
                body(ring(3.8, -3.4, 2.9)),
                line(&[(3.8, -8.0), (3.8, -9.8)]),
                line(&[(8.4, -3.4), (10.2, -3.4)]),
                line(&[(7.05, -6.65), (8.3, -7.9)]),
                line(&[(0.55, -6.65), (-0.7, -7.9)]),
            ];
            parts.extend(
                placed(of(&icons, "cloud"), 0.8, -1.2, 2.2)
                    .into_iter()
                    .map(|part| Part {
                        kind: Kind::Cover,
                        ..part
                    }),
            );
            parts
        }),
        icon(
            "tree",
            WORLD,
            vec![
                body(soft(&[(0.0, -9.0), (7.2, 4.4), (-7.2, 4.4)], 2.2, true)),
                line(&[(0.0, 4.4), (0.0, 9.0)]),
            ],
        ),
        icon(
            "mountain",
            WORLD,
            vec![body(soft(
                &[
                    (-9.4, 7.6),
                    (-3.4, -4.8),
                    (0.4, 1.6),
                    (3.2, -2.8),
                    (9.4, 7.6),
                ],
                1.4,
                true,
            ))],
        ),
        icon(
            "waves",
            WORLD,
            [-3.4_f32, 3.4]
                .iter()
                .map(|&y| Part {
                    points: (0..=36)
                        .map(|i| {
                            let x = -9.0 + 0.5 * i as f32;
                            (x, y - 2.3 * (x * std::f32::consts::PI / 4.5).sin())
                        })
                        .collect(),
                    closed: false,
                    kind: Kind::Line,
                })
                .collect(),
        ),
        icon(
            "crown",
            WORLD,
            vec![body(soft(
                &[
                    (-8.4, 5.8),
                    (-8.4, -5.0),
                    (-3.6, -0.4),
                    (0.0, -7.0),
                    (3.6, -0.4),
                    (8.4, -5.0),
                    (8.4, 5.8),
                ],
                1.3,
                true,
            ))],
        ),
        icon("dice", WORLD, {
            let mut parts = vec![body(rrect(-8.2, -8.2, 16.4, 16.4, 3.6))];
            for (x, y) in [
                (-3.8, -3.8),
                (3.8, -3.8),
                (0.0, 0.0),
                (-3.8, 3.8),
                (3.8, 3.8),
            ] {
                parts.push(Part {
                    points: ring(x, y, 1.35),
                    closed: true,
                    kind: Kind::CutDot,
                });
            }
            parts
        }),
        icon(
            "frown",
            WORLD,
            face(Part {
                points: arc(0.0, 6.6, 4.4, 205.0, 335.0),
                closed: false,
                kind: Kind::Line,
            }),
        ),
        icon("meh", WORLD, face(line(&[(-3.4, 3.4), (3.4, 3.4)]))),
        icon(
            "accessibility",
            WORLD,
            vec![
                body(ring(0.0, 0.0, 8.6)),
                Part {
                    points: ring(0.0, -4.6, 1.4),
                    closed: true,
                    kind: Kind::CutDot,
                },
                cut(line(&[(-4.4, -1.6), (4.4, -1.6)])),
                cut(line(&[(0.0, -1.6), (0.0, 1.8)])),
                cut(bend(&[(-2.8, 5.8), (0.0, 1.8), (2.8, 5.8)], 0.6)),
            ],
        ),
        icon(
            "id-card",
            WORLD,
            vec![
                body(rrect(-9.0, -6.6, 18.0, 13.2, 2.8)),
                Part {
                    points: ring(-4.4, -1.6, 1.9),
                    closed: true,
                    kind: Kind::CutDot,
                },
                cut(Part {
                    points: arc(-4.4, 5.4, 3.4, 205.0, 335.0),
                    closed: false,
                    kind: Kind::Line,
                }),
                cut(line(&[(1.2, -2.0), (5.6, -2.0)])),
                cut(line(&[(1.2, 2.0), (4.0, 2.0)])),
            ],
        ),
        icon("user-circle", WORLD, contained(of(&icons, "user"), false)),
        icon(
            "medal",
            WORLD,
            vec![
                bend(
                    &[(-3.2, 2.0), (-4.8, 9.0), (0.0, 6.2), (4.8, 9.0), (3.2, 2.0)],
                    0.8,
                ),
                body(ring(0.0, -3.0, 5.6)),
                Part {
                    points: ring(0.0, -3.0, 1.7),
                    closed: true,
                    kind: Kind::CutDot,
                },
            ],
        ),
    ]);

    more.extend(icons);
    more
}

/// How heavy a stroke of the solid style may be in this icon: 2.3, or less where two strokes
/// run side by side so closely that at 2.3 they would close the gap between them.
pub fn solid_stroke(parts: &[Part]) -> f32 {
    // Every stroke as points half a unit apart, each with the direction it runs in.
    let mut runs: Vec<Vec<((f32, f32), (f32, f32))>> = Vec::new();
    for part in parts.iter().filter(|part| part.kind == Kind::Line) {
        let n = part.points.len();
        let mut run = Vec::new();
        for i in 0..if part.closed { n } else { n - 1 } {
            let (a, b) = (part.points[i], part.points[(i + 1) % n]);
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            if len < 1e-4 {
                continue;
            }
            let steps = (len / 0.5).ceil() as usize;
            for k in 0..steps {
                let t = k as f32 / steps as f32;
                run.push((
                    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t),
                    ((b.0 - a.0) / len, (b.1 - a.1) / len),
                ));
            }
        }
        runs.push(run);
    }
    let mut gap = f32::MAX;
    for (i, a) in runs.iter().enumerate() {
        for (j, b) in runs.iter().enumerate().skip(i) {
            // For each point of one stroke, how near the other stroke runs beside it.
            let mut beside: Vec<f32> = Vec::new();
            for (m, (at, dir)) in a.iter().enumerate() {
                let mut near = f32::MAX;
                for (n, (other, its)) in b.iter().enumerate() {
                    // Near neighbours along one stroke, strokes that cross or meet, and one line
                    // carried on after a break are not two strokes side by side.
                    if i == j && (m.abs_diff(n) < 12 || a.len() - m.abs_diff(n) < 12) {
                        continue;
                    }
                    let (dx, dy) = (other.0 - at.0, other.1 - at.1);
                    if (dir.0 * its.0 + dir.1 * its.1).abs() < 0.8
                        || (dx * dir.1 - dy * dir.0).abs() < 0.8
                        || dx.hypot(dy) <= 1.3
                    {
                        continue;
                    }
                    near = near.min(dx.hypot(dy));
                }
                if near < 3.4 {
                    beside.push(near);
                }
            }
            // Side by side for a real stretch, five units or more; a brush past a join does not count.
            if 10 <= beside.len() {
                beside.sort_by(f32::total_cmp);
                gap = gap.min(beside[4]);
            }
        }
    }
    (gap - 1.1).clamp(1.6, 2.3)
}
