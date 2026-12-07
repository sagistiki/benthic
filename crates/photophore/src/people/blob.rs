//! The avatar engine (row 41): small blob characters made from a number, as Sagi approved
//! them in `squircle-ui/src/avatar_set.rs`. The same number always gives the same character.
//! Each is a body of one of eight shapes, a pair of eyes, a mouth, sometimes cheeks, sometimes
//! something worn, and three colours from the palette, on a 100 by 100 box cut to a disc.
//! A character is described once as marks, and drawn from them as SVG or with tiny-skia.

use std::fmt::Write as _;

use tiny_skia::{FillRule, LineCap, LineJoin, Mask, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// The palette he gave: Blue, Purple, Lilac, Pink, Rose, Red, Yellow, Banana, Green, Mint, Sky.
const PALETTE: [u32; 11] = [
    0x3e7da0, 0x8e7dbe, 0xe4c1f9, 0xf7d6e0, 0xd88c9a, 0xee6055, 0xffd97d, 0xede7b1, 0x60d394,
    0xd3f8e2, 0xa9def9,
];
const INK: u32 = 0x1c1c1e;
const WHITE: u32 = 0xffffff;
/// How large the face is drawn on the body: of 1, 1.3 and 1.6 he chose 1.6.
const FACE: f32 = 1.6;

type P = (f32, f32);

/// A small, fixed way from one number to many: every draw moves the number on.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (self.next() % 10_000) as f32 / 10_000.0
    }
    fn chance(&mut self, of_100: u64) -> bool {
        self.next() % 100 < of_100
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| -> u32 {
        let (x, y) = (((a >> shift) & 255) as f32, ((b >> shift) & 255) as f32);
        ((x + (y - x) * t).round() as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

/// How light a colour is, 0 to 1, near enough to tell pale from deep.
fn light(c: u32) -> f32 {
    (0.2126 * ((c >> 16) & 255) as f32
        + 0.7152 * ((c >> 8) & 255) as f32
        + 0.0722 * (c & 255) as f32)
        / 255.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Seg {
    Move(P),
    Line(P),
    Quad(P, P),
}

#[derive(Clone, Debug, PartialEq)]
enum Geom {
    Circle(P, f32),
    /// Its middle, its two radii, and how far it is turned (degrees).
    Ellipse(P, f32, f32, f32),
    /// x, y, width, height, corner radius.
    RRect(f32, f32, f32, f32, f32),
    /// Pieces, each closed or not.
    Path(Vec<(Vec<Seg>, bool)>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Ink {
    /// A fill: its colour and opacity.
    fill: Option<(u32, f32)>,
    /// A stroke: its colour, width and opacity.
    stroke: Option<(u32, f32, f32)>,
    /// Round ends (all strokes have round joins but the plain line ends of a band).
    round_ends: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Mark {
    geom: Geom,
    ink: Ink,
}

/// Marks moved and scaled together: a point `p` is drawn at `at + (p − pivot) × scale`.
#[derive(Clone, Debug, PartialEq)]
struct Group {
    marks: Vec<Mark>,
    pivot: P,
    at: P,
    scale: f32,
}

impl Group {
    fn plain(marks: Vec<Mark>) -> Group {
        Group {
            marks,
            pivot: (0.0, 0.0),
            at: (0.0, 0.0),
            scale: 1.0,
        }
    }
}

/// A character: what is behind it, and its groups in the order they are drawn.
#[derive(Clone, Debug, PartialEq)]
struct Character {
    behind: u32,
    groups: Vec<Group>,
}

fn fill(geom: Geom, colour: u32) -> Mark {
    Mark {
        geom,
        ink: Ink {
            fill: Some((colour, 1.0)),
            ..Ink::default()
        },
    }
}

/// The face's line: ink, 2.6 wide, round.
fn line(segs: Vec<Seg>) -> Mark {
    Mark {
        geom: Geom::Path(vec![(segs, false)]),
        ink: Ink {
            stroke: Some((INK, 2.6, 1.0)),
            round_ends: true,
            ..Ink::default()
        },
    }
}

fn character(seed: u64) -> Character {
    use Seg::{Line, Move, Quad};
    let mut d = Dice(seed);
    // Three colours: the body, what is behind it, what it wears.
    let body = PALETTE[d.pick(11)];
    let behind = loop {
        let c = PALETTE[d.pick(11)];
        if c != body && 0.12 < (light(c) - light(body)).abs() {
            break c;
        }
    };
    let worn = loop {
        let c = PALETTE[d.pick(11)];
        if c != body && c != behind {
            break c;
        }
    };
    let behind = if light(behind) < 0.6 {
        mix(behind, WHITE, 0.35)
    } else {
        mix(behind, WHITE, 0.2)
    };

    // The body: a closed curve round a centre, its radius decided by its kind. Large and
    // low: it runs out of the bottom of the disc, as a portrait does.
    let (cx, cy, r) = (50.0_f32, 76.0_f32, 42.0_f32);
    let kind = d.pick(8);
    // 6.28, not TAU: the approved characters were drawn with it.
    #[allow(clippy::approx_constant)]
    let (p1, p2) = (d.between(0.0, 6.28), d.between(0.0, 6.28));
    let n = 48;
    let pts: Vec<P> = (0..n)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            let (sin, cos) = a.sin_cos();
            let (mut rr, mut sx, mut sy) = (r, 1.0, 1.0);
            match kind {
                1 => (sx, sy) = (0.9, 1.14),
                2 => (sx, sy) = (1.16, 0.9),
                3 => rr *= 1.0 + 0.10 * (2.0 * a + p1).sin(),
                4 => rr *= 1.0 + 0.26 * (-sin).max(0.0).powi(5),
                5 => rr *= 0.95 / (cos.abs().powf(3.4) + sin.abs().powf(3.4)).powf(1.0 / 3.4),
                6 => rr *= 1.0 + 0.06 * (3.0 * a + p1).sin() + 0.035 * (5.0 * a + p2).sin(),
                7 => sx = 1.0 + 0.15 * sin,
                _ => {}
            }
            (cx + rr * cos * sx, cy + rr * sin * sy)
        })
        .collect();
    // (The SVG wrote each number to a tenth; the marks keep the same tenths.)
    let tenth = |p: P| ((p.0 * 10.0).round() / 10.0, (p.1 * 10.0).round() / 10.0);
    let mid = |a: P, b: P| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let mut outline = vec![Move(tenth(mid(pts[0], pts[1])))];
    for i in 1..=n {
        let (c, e) = (pts[i % n], mid(pts[i % n], pts[(i + 1) % n]));
        outline.push(Quad(tenth(c), tenth(e)));
    }
    let top = pts.iter().fold(f32::MAX, |m, p| m.min(p.1));

    // The face.
    let fx = cx + d.between(-2.0, 2.0);
    let ey = cy - 21.0 + d.between(-2.0, 2.0);
    let gap = d.between(7.5, 10.5);
    let (lx, rx) = (fx - gap, fx + gap);
    let side = |want_left: bool| {
        pts.iter()
            .filter(|p| (p.1 - ey).abs() < 4.0)
            .map(|p| p.0)
            .fold(if want_left { f32::MAX } else { f32::MIN }, |m, x| {
                if want_left { m.min(x) } else { m.max(x) }
            })
    };
    // 0 to 2 nothing; then sunglasses, glasses, cap, beanie, headphones, sprout, crown, bow.
    let wears = d.pick(11);
    // A body that comes to a point has nowhere for a hat to sit; it grows a sprout instead.
    let wears = if kind == 4 && matches!(wears, 5 | 6 | 9) {
        8
    } else {
        wears
    };
    let mut face = Vec::new();
    let eyes = d.pick(7);
    if wears != 3 {
        for (i, x) in [lx, rx].into_iter().enumerate() {
            match eyes {
                1 => {
                    face.push(fill(Geom::Ellipse((x, ey), 2.8, 4.2, 0.0), INK));
                    face.push(fill(Geom::Circle((x + 0.9, ey - 1.6), 1.0), WHITE));
                }
                2 => face.push(line(vec![
                    Move((x - 4.0, ey + 1.5)),
                    Quad((x, ey - 5.0), (x + 4.0, ey + 1.5)),
                ])),
                3 => face.push(line(vec![Move((x - 3.6, ey)), Line((x + 3.6, ey))])),
                4 => {
                    let lean = if i == 0 { 1.0 } else { -1.0 };
                    face.push(fill(Geom::Circle((x, ey + 1.0), 3.0), INK));
                    face.push(line(vec![
                        Move((x - 4.0, ey - 5.0 - 1.6 * lean)),
                        Line((x + 4.0, ey - 5.0 + 1.6 * lean)),
                    ]));
                }
                5 if i == 0 => face.push(line(vec![
                    Move((x - 4.0, ey + 1.5)),
                    Quad((x, ey - 5.0), (x + 4.0, ey + 1.5)),
                ])),
                6 => {
                    face.push(fill(Geom::Circle((x, ey), 5.4), WHITE));
                    face.push(fill(Geom::Circle((x + 1.2, ey + 0.6), 2.5), INK));
                }
                _ => face.push(fill(Geom::Circle((x, ey), 3.2), INK)),
            }
        }
    }
    if d.chance(35) {
        let blush = mix(body, 0xee6055, 0.55);
        for x in [lx - 4.5, rx + 4.5] {
            face.push(Mark {
                geom: Geom::Ellipse((x, ey + 7.5), 3.4, 2.2, 0.0),
                ink: Ink {
                    fill: Some((blush, 0.75)),
                    ..Ink::default()
                },
            });
        }
    }
    let my = ey + 11.0;
    match d.pick(6) {
        1 => face.push(fill(
            Geom::Path(vec![(
                vec![
                    Move((fx - 6.0, my)),
                    Line((fx + 6.0, my)),
                    Quad((fx + 6.0, my + 7.0), (fx, my + 7.0)),
                    Quad((fx - 6.0, my + 7.0), (fx - 6.0, my)),
                ],
                true,
            )]),
            INK,
        )),
        2 => face.push(line(vec![
            Move((fx - 4.0, my + 1.5)),
            Line((fx + 4.0, my + 1.5)),
        ])),
        3 => face.push(fill(Geom::Ellipse((fx, my + 2.0), 2.6, 3.2, 0.0), INK)),
        4 => face.push(line(vec![
            Move((fx - 4.0, my + 2.0)),
            Quad((fx + 2.0, my + 5.0), (fx + 6.0, my - 0.5)),
        ])),
        5 => face.push(line(vec![
            Move((fx - 3.0, my)),
            Quad((fx, my + 3.5), (fx + 3.0, my)),
        ])),
        _ => face.push(line(vec![
            Move((fx - 6.0, my)),
            Quad((fx, my + 7.0), (fx + 6.0, my)),
        ])),
    }

    // What it wears: under the face if it goes round the head, over it otherwise.
    let (worn_deep, edged) = (mix(worn, 0x000000, 0.18), |geom, colour| Mark {
        geom,
        ink: Ink {
            fill: Some((colour, 1.0)),
            stroke: Some((INK, 2.0, 1.0)),
            round_ends: true,
        },
    });
    let (mut under, mut over) = (Vec::new(), Vec::new());
    match wears {
        3 => {
            for x in [lx, rx] {
                face.push(fill(Geom::RRect(x - 7.0, ey - 4.6, 14.0, 9.5, 4.4), INK));
                face.push(Mark {
                    geom: Geom::Path(vec![(
                        vec![Move((x - 3.4, ey - 1.8)), Line((x + 0.6, ey - 1.8))],
                        false,
                    )]),
                    ink: Ink {
                        stroke: Some((WHITE, 1.4, 0.55)),
                        round_ends: true,
                        ..Ink::default()
                    },
                });
            }
            face.push(line(vec![
                Move((lx + 6.0, ey - 1.6)),
                Line((rx - 6.0, ey - 1.6)),
            ]));
        }
        4 => {
            for x in [lx, rx] {
                face.push(Mark {
                    geom: Geom::Circle((x, ey), 6.6),
                    ink: Ink {
                        fill: Some((WHITE, 0.25)),
                        stroke: Some((INK, 2.2, 1.0)),
                        round_ends: false,
                    },
                });
            }
            face.push(line(vec![Move((lx + 6.6, ey)), Line((rx - 6.6, ey))]));
        }
        5 => {
            over.push(fill(
                Geom::Path(vec![(
                    vec![
                        Move((cx - 17.0, top + 9.0)),
                        Quad((cx - 17.0, top - 9.0), (cx, top - 9.0)),
                        Quad((cx + 17.0, top - 9.0), (cx + 17.0, top + 9.0)),
                    ],
                    true,
                )]),
                worn,
            ));
            over.push(fill(
                Geom::RRect(cx + 4.0, top + 5.0, 21.0, 5.6, 2.8),
                worn_deep,
            ));
        }
        6 => {
            over.push(fill(
                Geom::Path(vec![(
                    vec![
                        Move((cx - 17.0, top + 8.0)),
                        Quad((cx - 17.0, top - 10.0), (cx, top - 10.0)),
                        Quad((cx + 17.0, top - 10.0), (cx + 17.0, top + 8.0)),
                    ],
                    true,
                )]),
                worn,
            ));
            over.push(fill(
                Geom::RRect(cx - 19.0, top + 4.0, 38.0, 6.4, 3.2),
                worn_deep,
            ));
            over.push(fill(Geom::Circle((cx, top - 11.0), 4.6), worn_deep));
        }
        7 => {
            let (xl, xr) = (side(true), side(false));
            under.push(Mark {
                geom: Geom::Path(vec![(
                    vec![
                        Move((xl - 1.0, ey)),
                        Quad((xl - 1.0, top - 7.0), (cx, top - 7.0)),
                        Quad((xr + 1.0, top - 7.0), (xr + 1.0, ey)),
                    ],
                    false,
                )]),
                ink: Ink {
                    stroke: Some((INK, 3.4, 1.0)),
                    round_ends: true,
                    ..Ink::default()
                },
            });
            for x in [xl - 5.0, xr - 3.0] {
                over.push(edged(Geom::RRect(x, ey - 7.0, 8.0, 15.0, 4.0), worn));
            }
        }
        8 => {
            over.push(Mark {
                geom: Geom::Path(vec![(
                    vec![Move((cx, top + 2.0)), Line((cx, top - 8.0))],
                    false,
                )]),
                ink: Ink {
                    stroke: Some((INK, 2.4, 1.0)),
                    round_ends: true,
                    ..Ink::default()
                },
            });
            over.push(fill(
                Geom::Ellipse((cx - 5.5, top - 10.0), 6.0, 3.4, -28.0),
                0x60d394,
            ));
            over.push(fill(
                Geom::Ellipse((cx + 5.5, top - 10.0), 6.0, 3.4, 28.0),
                0x60d394,
            ));
        }
        9 => over.push(edged(
            Geom::Path(vec![(
                vec![
                    Move((cx - 13.0, top + 5.0)),
                    Line((cx - 13.0, top - 9.0)),
                    Line((cx - 6.0, top - 3.0)),
                    Line((cx, top - 11.0)),
                    Line((cx + 6.0, top - 3.0)),
                    Line((cx + 13.0, top - 9.0)),
                    Line((cx + 13.0, top + 5.0)),
                ],
                true,
            )]),
            0xffd97d,
        )),
        10 => {
            let (bx, by) = (cx + 10.0, top + 4.0);
            over.push(edged(
                Geom::Path(vec![
                    (
                        vec![
                            Move((bx, by)),
                            Line((bx - 9.0, by - 5.5)),
                            Line((bx - 9.0, by + 5.5)),
                        ],
                        true,
                    ),
                    (
                        vec![
                            Move((bx, by)),
                            Line((bx + 9.0, by - 5.5)),
                            Line((bx + 9.0, by + 5.5)),
                        ],
                        true,
                    ),
                ]),
                worn,
            ));
            over.push(edged(Geom::Circle((bx, by), 3.0), worn_deep));
        }
        _ => {}
    }

    // What sits on the head grows with the body; headphones are already measured from it.
    let worn_size = if wears == 7 { 1.0 } else { 1.3 };
    // A hat never comes down onto the eyes: where the head is low it is worn higher.
    let brim = match wears {
        5 => 10.6,
        6 => 10.4,
        9 => 5.0,
        10 => 9.5,
        _ => f32::MIN,
    };
    let eyes_top = ey + 5.5 - 12.5 * FACE;
    let lift = (top + brim * worn_size - (eyes_top - 1.5)).max(0.0);
    let round1 = |v: f32| (v * 10.0).round() / 10.0;
    Character {
        behind,
        groups: vec![
            Group::plain(under),
            Group::plain(vec![fill(Geom::Path(vec![(outline, true)]), body)]),
            Group {
                marks: face,
                pivot: (round1(fx), round1(ey + 5.5)),
                at: (round1(fx), round1(ey + 5.5)),
                scale: FACE,
            },
            Group {
                marks: over,
                pivot: (round1(cx), round1(top)),
                at: (round1(cx), round1(top - lift)),
                scale: worn_size,
            },
        ],
    }
}

fn hex(c: u32) -> String {
    format!("#{c:06x}")
}

/// One character as an SVG document of 100 by 100, cut to a disc.
pub fn blob_svg(seed: u64) -> String {
    let ch = character(seed);
    let id = format!("photophore-blob-{seed:x}");
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\"><defs><clipPath id=\"{id}\"><circle cx=\"50\" cy=\"50\" r=\"50\"/></clipPath></defs><g clip-path=\"url(#{id})\"><rect width=\"100\" height=\"100\" fill=\"{}\"/>",
        hex(ch.behind)
    );
    for g in &ch.groups {
        if g.marks.is_empty() {
            continue;
        }
        let moved = g.scale != 1.0 || g.at != g.pivot;
        if moved {
            let _ = write!(
                out,
                "<g transform=\"translate({:.1} {:.1}) scale({}) translate({:.1} {:.1})\">",
                g.at.0, g.at.1, g.scale, -g.pivot.0, -g.pivot.1
            );
        }
        for m in &g.marks {
            out.push_str(&svg_mark(m));
        }
        if moved {
            out.push_str("</g>");
        }
    }
    out.push_str("</g></svg>");
    out
}

fn svg_mark(m: &Mark) -> String {
    let mut paint = String::new();
    match m.ink.fill {
        Some((c, o)) => {
            let _ = write!(paint, " fill=\"{}\"", hex(c));
            if o < 1.0 {
                let _ = write!(paint, " fill-opacity=\"{o}\"");
            }
        }
        None => paint.push_str(" fill=\"none\""),
    }
    if let Some((c, w, o)) = m.ink.stroke {
        let _ = write!(
            paint,
            " stroke=\"{}\" stroke-width=\"{w}\" stroke-linejoin=\"round\"",
            hex(c)
        );
        if m.ink.round_ends {
            paint.push_str(" stroke-linecap=\"round\"");
        }
        if o < 1.0 {
            let _ = write!(paint, " stroke-opacity=\"{o}\"");
        }
    }
    match &m.geom {
        Geom::Circle((x, y), r) => {
            format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r}\"{paint}/>")
        }
        Geom::Ellipse((x, y), rx, ry, turn) => {
            let turned = if *turn != 0.0 {
                format!(" transform=\"rotate({turn} {x:.1} {y:.1})\"")
            } else {
                String::new()
            };
            format!("<ellipse cx=\"{x:.1}\" cy=\"{y:.1}\" rx=\"{rx}\" ry=\"{ry}\"{turned}{paint}/>")
        }
        Geom::RRect(x, y, w, h, r) => format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w}\" height=\"{h}\" rx=\"{r}\"{paint}/>"
        ),
        Geom::Path(pieces) => {
            let mut d = String::new();
            for (segs, closed) in pieces {
                for s in segs {
                    let _ = match s {
                        Seg::Move((x, y)) => write!(d, "M{x:.1} {y:.1}"),
                        Seg::Line((x, y)) => write!(d, "L{x:.1} {y:.1}"),
                        Seg::Quad((a, b), (x, y)) => write!(d, "Q{a:.1} {b:.1} {x:.1} {y:.1}"),
                    };
                }
                if *closed {
                    d.push('Z');
                }
            }
            format!("<path d=\"{d}\"{paint}/>")
        }
    }
}

/// A rounded rectangle as a path (cubic corners).
fn rrect(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = 0.552_284_8 * r;
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
}

/// One character drawn into `side` × `side` RGBA pixels (alpha premultiplied), cut to the disc.
pub fn blob_rgba(seed: u64, side: u32) -> Vec<u8> {
    let side = side.clamp(1, 1024);
    let Some(mut pixmap) = Pixmap::new(side, side) else {
        return vec![0; (side * side * 4) as usize];
    };
    let ch = character(seed);
    let k = side as f32 / 100.0;
    let base = Transform::from_scale(k, k);
    let mut disc = Mask::new(side, side);
    if let (Some(m), Some(circle)) = (disc.as_mut(), PathBuilder::from_circle(50.0, 50.0, 50.0)) {
        m.fill_path(&circle, FillRule::Winding, true, base);
    }
    // (Cut to the disc once, at the end: cutting every mark would thicken the rim where
    // they overlap.)
    let cut = disc;
    let disc: Option<&Mask> = None;
    let colour = |c: u32, o: f32| {
        let mut p = Paint::default();
        p.set_color_rgba8(
            (c >> 16) as u8,
            (c >> 8) as u8,
            c as u8,
            (o.clamp(0.0, 1.0) * 255.0).round() as u8,
        );
        p.anti_alias = true;
        p
    };
    if let Some(all) = tiny_skia::Rect::from_xywh(0.0, 0.0, 100.0, 100.0) {
        pixmap.fill_rect(all, &colour(ch.behind, 1.0), base, disc);
    }
    for g in &ch.groups {
        let moved = base
            .pre_translate(g.at.0, g.at.1)
            .pre_scale(g.scale, g.scale)
            .pre_translate(-g.pivot.0, -g.pivot.1);
        for m in &g.marks {
            let (path, transform) = match &m.geom {
                Geom::Circle((x, y), r) => (PathBuilder::from_circle(*x, *y, *r), moved),
                Geom::Ellipse((x, y), rx, ry, turn) => (
                    tiny_skia::Rect::from_xywh(x - rx, y - ry, 2.0 * rx, 2.0 * ry)
                        .and_then(PathBuilder::from_oval),
                    moved.pre_concat(Transform::from_rotate_at(*turn, *x, *y)),
                ),
                Geom::RRect(x, y, w, h, r) => {
                    let mut pb = PathBuilder::new();
                    rrect(&mut pb, *x, *y, *w, *h, *r);
                    (pb.finish(), moved)
                }
                Geom::Path(pieces) => {
                    let mut pb = PathBuilder::new();
                    for (segs, closed) in pieces {
                        for s in segs {
                            match *s {
                                Seg::Move((x, y)) => pb.move_to(x, y),
                                Seg::Line((x, y)) => pb.line_to(x, y),
                                Seg::Quad((a, b), (x, y)) => pb.quad_to(a, b, x, y),
                            }
                        }
                        if *closed {
                            pb.close();
                        }
                    }
                    (pb.finish(), moved)
                }
            };
            let Some(path) = path else {
                continue;
            };
            if let Some((c, o)) = m.ink.fill {
                pixmap.fill_path(&path, &colour(c, o), FillRule::Winding, transform, disc);
            }
            if let Some((c, w, o)) = m.ink.stroke {
                let stroke = Stroke {
                    width: w,
                    line_cap: if m.ink.round_ends {
                        LineCap::Round
                    } else {
                        LineCap::Butt
                    },
                    line_join: LineJoin::Round,
                    ..Stroke::default()
                };
                pixmap.stroke_path(&path, &colour(c, o), &stroke, transform, disc);
            }
        }
    }
    if let Some(cut) = cut.as_ref() {
        pixmap.apply_mask(cut);
    }
    pixmap.take()
}
