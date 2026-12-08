//! Text and writing (world 4), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Letters are strokes in the kit's line weight, drawn in a box (`x`, `y` top left, `w`
//! wide, `h` tall); the kit's `text` "T" and `heading` "H" set their proportions.

use super::{all_turned, arrow_head as tip_head, dashed, double_arrow, icon, quad};
use crate::icon::Group::Text;
use crate::icon::geometry::{arc, bend, body, cut, dot, fill, line, outline, placed, rrect, soft};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

/// The strokes of one glyph in its box.
pub(crate) fn glyph(ch: char, x: f32, y: f32, w: f32, h: f32) -> Vec<Part> {
    let m = |pts: &[Pt]| -> Vec<Pt> { pts.iter().map(|&(u, v)| (x + u * w, y + v * h)).collect() };
    let r = 0.22 * w.min(h);
    let ring_at = |cx: f32, cy: f32, rx: f32, ry: f32| -> Vec<Pt> {
        (0..48)
            .map(|i| {
                let t = i as f32 / 48.0 * std::f32::consts::TAU;
                (x + (cx + rx * t.cos()) * w, y + (cy + ry * t.sin()) * h)
            })
            .collect()
    };
    let open = |pts: Vec<Pt>| Part {
        points: pts,
        closed: false,
        kind: Kind::Line,
    };
    match ch {
        'A' => vec![
            bend(
                &m(&[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)]),
                (r * 0.5).max(1.1),
            ),
            line(&m(&[(0.2, 0.64), (0.8, 0.64)])),
        ],
        'M' => vec![bend(
            &m(&[(0.0, 1.0), (0.0, 0.0), (0.5, 0.62), (1.0, 0.0), (1.0, 1.0)]),
            (r * 0.5).max(1.0),
        )],
        'D' => vec![Part {
            points: soft(
                &m(&[
                    (0.0, 0.0),
                    (0.55, 0.0),
                    (1.0, 0.4),
                    (1.0, 0.6),
                    (0.55, 1.0),
                    (0.0, 1.0),
                ]),
                r,
                true,
            ),
            closed: true,
            kind: Kind::Line,
        }],
        'Z' => vec![bend(
            &m(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]),
            (r * 0.5).max(0.9),
        )],
        'V' => vec![bend(
            &m(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]),
            (r * 0.5).max(1.1),
        )],
        'T' => vec![
            line(&m(&[(0.0, 0.0), (1.0, 0.0)])),
            line(&m(&[(0.5, 0.0), (0.5, 1.0)])),
        ],
        'H' => vec![
            line(&m(&[(0.0, 0.0), (0.0, 1.0)])),
            line(&m(&[(1.0, 0.0), (1.0, 1.0)])),
            line(&m(&[(0.0, 0.5), (1.0, 0.5)])),
        ],
        'X' => vec![
            line(&m(&[(0.0, 0.0), (1.0, 1.0)])),
            line(&m(&[(1.0, 0.0), (0.0, 1.0)])),
        ],
        'B' => vec![
            line(&m(&[(0.0, 0.0), (0.0, 1.0)])),
            bend(
                &m(&[
                    (0.0, 0.0),
                    (0.8, 0.0),
                    (0.92, 0.25),
                    (0.8, 0.48),
                    (0.0, 0.48),
                ]),
                r,
            ),
            bend(
                &m(&[
                    (0.0, 0.48),
                    (0.85, 0.48),
                    (1.0, 0.74),
                    (0.85, 1.0),
                    (0.0, 1.0),
                ]),
                r,
            ),
        ],
        'S' => vec![bend(
            &m(&[
                (1.0, 0.12),
                (0.85, 0.0),
                (0.15, 0.0),
                (0.0, 0.2),
                (0.1, 0.42),
                (0.9, 0.58),
                (1.0, 0.8),
                (0.85, 1.0),
                (0.15, 1.0),
                (0.0, 0.88),
            ]),
            r * 1.2,
        )],
        // Lower case: the box is the x-height; `b` rises above it.
        'a' => vec![
            outline(ring_at(0.44, 0.56, 0.44, 0.44)),
            line(&m(&[(0.95, 0.12), (0.95, 1.0)])),
        ],
        'b' => vec![
            outline(ring_at(0.56, 0.56, 0.44, 0.44)),
            line(&m(&[(0.05, -0.7), (0.05, 1.0)])),
        ],
        'c' => vec![open(
            (0..=30)
                .map(|i| {
                    let t = (40.0 + 280.0 * i as f32 / 30.0).to_radians();
                    (
                        x + (0.52 + 0.48 * t.cos()) * w,
                        y + (0.56 + 0.44 * t.sin()) * h,
                    )
                })
                .collect(),
        )],
        'C' => vec![open(
            (0..=30)
                .map(|i| {
                    let t = (45.0 + 270.0 * i as f32 / 30.0).to_radians();
                    (x + (0.5 + 0.5 * t.cos()) * w, y + (0.5 + 0.5 * t.sin()) * h)
                })
                .collect(),
        )],
        '0' => vec![outline(ring_at(0.5, 0.5, 0.5, 0.5))],
        '1' => vec![bend(&m(&[(0.15, 0.28), (0.65, 0.0), (0.65, 1.0)]), r * 0.6)],
        '2' => vec![bend(
            &m(&[
                (0.0, 0.22),
                (0.2, 0.0),
                (0.8, 0.0),
                (1.0, 0.25),
                (1.0, 0.4),
                (0.0, 1.0),
                (1.0, 1.0),
            ]),
            r,
        )],
        '3' => vec![
            bend(
                &m(&[
                    (0.0, 0.1),
                    (0.2, 0.0),
                    (0.8, 0.0),
                    (1.0, 0.22),
                    (0.8, 0.48),
                    (0.35, 0.48),
                ]),
                r,
            ),
            bend(
                &m(&[(0.8, 0.48), (1.0, 0.72), (0.8, 1.0), (0.2, 1.0), (0.0, 0.9)]),
                r,
            ),
        ],
        _ => Vec::new(),
    }
}

/// A run of glyphs, each `w` wide with `gap` between.
fn word(text: &str, x: f32, y: f32, w: f32, h: f32, gap: f32) -> Vec<Part> {
    text.chars()
        .enumerate()
        .flat_map(|(i, ch)| glyph(ch, x + i as f32 * (w + gap), y, w, h))
        .collect()
}

/// The ¶ mark in a box: a filled bowl on the left of two stems.
fn pilcrow(x: f32, y: f32, w: f32, h: f32) -> Vec<Part> {
    let s1 = x + 0.55 * w;
    let s2 = x + 0.9 * w;
    let r = 0.27 * h;
    let mut bowl = vec![(s1, y), (s1, y + 2.0 * r)];
    bowl.extend(arc(s1 - 0.1 * w, y + r, r, 90.0, 270.0).into_iter());
    vec![
        Part {
            points: soft(&bowl, 0.4, true),
            closed: true,
            kind: Kind::Dot,
        },
        line(&[(s1, y), (s1, y + h)]),
        line(&[(s2, y), (s2, y + h)]),
        line(&[(s1, y), (x + w, y)]),
    ]
}

/// The kit's `indent` chevron.
fn chevron(tip: Pt, dir: Pt, size: f32) -> Part {
    let (bx, by) = (-dir.0 * size, -dir.1 * size);
    let (px, py) = (-dir.1 * size, dir.0 * size);
    bend(
        &[
            (tip.0 + bx + px, tip.1 + by + py),
            tip,
            (tip.0 + bx - px, tip.1 + by - py),
        ],
        0.8,
    )
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- character styles
        icon(
            "strikethrough",
            Text,
            &["strike", "cross out", "deleted"],
            {
                let mut parts = glyph('S', -5.2, -8.0, 10.4, 16.0);
                parts.push(line(&[(-8.6, 0.0), (8.6, 0.0)]));
                parts
            },
        ),
        icon(
            "superscript",
            Text,
            &["superscript", "exponent", "raised"],
            {
                let mut parts = glyph('X', -8.4, -3.6, 9.4, 11.6);
                parts.extend(glyph('2', 3.4, -8.6, 5.2, 7.0));
                parts
            },
        ),
        icon("subscript", Text, &["subscript", "lowered", "index"], {
            let mut parts = glyph('X', -8.4, -8.0, 9.4, 11.6);
            parts.extend(glyph('2', 3.4, 1.6, 5.2, 7.0));
            parts
        }),
        icon("font", Text, &["typeface", "font family"], {
            let mut parts = glyph('A', -6.4, -8.4, 12.8, 16.4);
            parts.push(line(&[(-8.8, 8.0), (-4.2, 8.0)]));
            parts.push(line(&[(4.2, 8.0), (8.8, 8.0)]));
            parts
        }),
        icon("font-size", Text, &["text size", "size", "points"], {
            let mut parts = glyph('A', -9.0, -7.6, 10.4, 15.2);
            parts.extend(glyph('A', 3.0, 0.4, 6.0, 7.2));
            parts
        }),
        icon("text-case", Text, &["case", "match case", "aa"], {
            let mut parts = glyph('A', -9.0, -7.6, 10.0, 15.2);
            parts.extend(glyph('a', 2.6, 0.0, 6.4, 7.6));
            parts
        }),
        icon("all-caps", Text, &["uppercase", "caps", "tt"], {
            let mut parts = glyph('T', -9.0, -7.6, 8.0, 15.2);
            parts.extend(glyph('T', 1.0, -7.6, 8.0, 15.2));
            parts
        }),
        icon("small-caps", Text, &["small capitals", "tt"], {
            let mut parts = glyph('T', -9.0, -7.6, 9.6, 15.2);
            parts.extend(glyph('T', 2.8, -0.4, 6.2, 8.0));
            parts
        }),
        // ---- spacing
        icon("line-height", Text, &["leading", "line spacing"], {
            let mut parts = double_arrow((-6.4, -8.4), (-6.4, 8.4), 2.8);
            for y in [-6.0, 0.0, 6.0] {
                parts.push(line(&[(-1.6, y), (8.6, y)]));
            }
            parts
        }),
        icon(
            "letter-spacing",
            Text,
            &["tracking", "spacing", "character spacing"],
            {
                let mut parts = word("AB", -7.6, -8.4, 6.0, 10.4, 3.2);
                parts.extend(double_arrow((-8.6, 6.6), (8.6, 6.6), 2.8));
                parts
            },
        ),
        icon("kerning", Text, &["kerning", "pair", "av"], {
            let mut parts = glyph('A', -8.4, -2.0, 8.8, 10.4);
            parts.extend(glyph('V', -0.4, -2.0, 8.8, 10.4));
            parts.push(line(&[(-8.4, -6.8), (-2.2, -6.8)]));
            parts.push(tip_head((-1.8, -6.8), (1.0, 0.0), 2.4));
            parts.push(line(&[(8.4, -6.8), (2.2, -6.8)]));
            parts.push(tip_head((1.8, -6.8), (-1.0, 0.0), 2.4));
            parts
        }),
        icon("paragraph-spacing", Text, &["paragraph space", "gap"], {
            let mut parts = vec![
                line(&[(-1.6, -8.0), (8.6, -8.0)]),
                line(&[(-1.6, -4.4), (8.6, -4.4)]),
                line(&[(-1.6, 4.4), (8.6, 4.4)]),
                line(&[(-1.6, 8.0), (8.6, 8.0)]),
            ];
            parts.extend(double_arrow((-6.4, -4.2), (-6.4, 4.2), 2.4));
            parts
        }),
        icon(
            "baseline-shift",
            Text,
            &["baseline", "shift", "raise text"],
            {
                let mut parts = glyph('A', -8.6, -8.6, 10.0, 12.2);
                parts.push(line(&[(-9.0, 8.0), (2.4, 8.0)]));
                parts.push(line(&[(6.4, 8.6), (6.4, -3.6)]));
                parts.push(tip_head((6.4, -4.0), (0.0, -1.0), 3.0));
                parts
            },
        ),
        // ---- flow and marks
        icon("text-wrap", Text, &["wrap", "word wrap", "soft wrap"], {
            let mut path = vec![(-8.6, 0.0), (5.0, 0.0)];
            path.extend(arc(5.0, 3.2, 3.2, -90.0, 90.0).into_iter().skip(1));
            path.push((2.2, 6.4));
            vec![
                line(&[(-8.6, -6.4), (8.6, -6.4)]),
                Part {
                    points: path,
                    closed: false,
                    kind: Kind::Line,
                },
                tip_head((1.8, 6.4), (-1.0, 0.0), 2.6),
                line(&[(-8.6, 6.4), (-3.0, 6.4)]),
            ]
        }),
        icon(
            "pilcrow",
            Text,
            &["paragraph mark", "invisibles", "¶"],
            pilcrow(-7.0, -8.0, 14.0, 16.0),
        ),
        icon(
            "list-ordered",
            Text,
            &["numbered", "ordered list", "1 2 3"],
            {
                let mut parts = Vec::new();
                for (n, y) in [('1', -6.6), ('2', 0.0), ('3', 6.6)] {
                    parts.extend(glyph(n, -8.8, y - 2.0, 3.2, 4.0));
                    parts.push(line(&[(-2.2, y), (8.6, y)]));
                }
                parts
            },
        ),
        icon(
            "outdent",
            Text,
            &["outdent", "dedent", "decrease indent"],
            vec![
                line(&[(-8.0, -6.0), (8.0, -6.0)]),
                line(&[(-8.0, -2.0), (0.6, -2.0)]),
                line(&[(-8.0, 2.0), (0.6, 2.0)]),
                line(&[(-8.0, 6.0), (8.0, 6.0)]),
                chevron((4.0, 0.0), (-1.0, 0.0), 2.4),
            ],
        ),
        // ---- headings
        icon("heading-1", Text, &["h1", "title", "heading 1"], {
            let mut parts = glyph('H', -8.6, -7.4, 9.4, 14.8);
            parts.extend(glyph('1', 3.0, 0.8, 5.4, 6.6));
            parts
        }),
        icon("heading-2", Text, &["h2", "subtitle"], {
            let mut parts = glyph('H', -8.6, -7.4, 9.4, 14.8);
            parts.extend(glyph('2', 3.2, 0.8, 5.4, 6.6));
            parts
        }),
        icon("heading-3", Text, &["h3", "subheading"], {
            let mut parts = glyph('H', -8.6, -7.4, 9.4, 14.8);
            parts.extend(glyph('3', 3.2, 0.8, 5.4, 6.6));
            parts
        }),
        // ---- colour and marking
        icon(
            "text-colour",
            Text,
            &["font colour", "text colour", "fill"],
            {
                let mut parts = glyph('A', -5.6, -8.8, 11.2, 11.6);
                parts.push(fill(rrect(-8.6, 5.4, 17.2, 3.6, 1.2)));
                parts
            },
        ),
        icon("highlighter", Text, &["highlight", "marker", "mark"], {
            let marker = vec![
                body(rrect(-2.6, -10.2, 5.2, 9.4, 1.6)),
                body(soft(
                    &[(-2.6, -0.4), (2.6, -0.4), (2.6, 2.6), (-2.6, 5.0)],
                    0.9,
                    true,
                )),
            ];
            let mut parts = placed(all_turned(marker, 40.0), 0.95, 2.6, -1.6);
            parts.push(fill(rrect(-9.0, 6.4, 9.6, 2.6, 1.0)));
            parts
        }),
        // ---- find
        icon("replace", Text, &["replace", "substitute", "find"], {
            let mut path = vec![(-0.6, -5.2), (2.6, -5.2)];
            path.extend(arc(2.6, -2.6, 2.6, -90.0, 0.0).into_iter().skip(1));
            path.push((5.2, -0.6));
            vec![
                outline(rrect(-8.6, -8.6, 6.8, 6.8, 1.8)),
                Part {
                    points: path,
                    closed: false,
                    kind: Kind::Line,
                },
                tip_head((5.2, -0.2), (0.0, 1.0), 2.4),
                fill(rrect(1.8, 1.8, 6.8, 6.8, 1.8)),
            ]
        }),
        icon("whole-word", Text, &["whole word", "word match"], {
            let mut parts = glyph('a', -7.6, -3.6, 5.6, 6.4);
            parts.extend(glyph('b', 1.4, -3.6, 5.6, 6.4));
            parts.push(bend(
                &[(-8.8, 4.6), (-8.8, 7.8), (8.8, 7.8), (8.8, 4.6)],
                1.6,
            ));
            parts
        }),
        icon(
            "regex",
            Text,
            &["regex", "regular expression", "pattern"],
            {
                let mut parts = vec![dot(-6.0, 6.0, 2.0)];
                for deg in [90.0_f32, 30.0, 150.0] {
                    let (s, c) = deg.to_radians().sin_cos();
                    parts.push(line(&[
                        (3.4 - 5.0 * c, -3.4 - 5.0 * s),
                        (3.4 + 5.0 * c, -3.4 + 5.0 * s),
                    ]));
                }
                parts
            },
        ),
        icon("translate", Text, &["translate", "language", "localize"], {
            let mut parts = vec![
                line(&[(-9.0, -6.4), (0.4, -6.4)]),
                line(&[(-4.8, -9.0), (-4.8, -6.4)]),
                bend(&[(-8.4, 2.4), (-3.0, -2.6), (-1.2, -6.4)], 1.2),
                line(&[(-6.6, -3.4), (-1.6, 1.6)]),
            ];
            parts.extend(glyph('A', 0.8, 0.0, 8.0, 9.0));
            parts
        }),
        icon("spell-check", Text, &["spelling", "proofing", "abc"], {
            let mut parts = glyph('a', -9.0, -4.0, 4.8, 5.6);
            parts.extend(glyph('b', -2.4, -4.0, 4.8, 5.6));
            parts.extend(glyph('c', 4.2, -4.0, 4.8, 5.6));
            parts.push(bend(&[(-3.6, 5.6), (-1.0, 8.2), (4.4, 2.8)], 1.0));
            parts
        }),
        // ---- text objects
        icon(
            "text-cursor",
            Text,
            &["i-beam", "caret", "insert text"],
            vec![
                line(&[(0.0, -4.6), (0.0, 4.6)]),
                quad((-4.4, -8.6), (0.0, -8.6), (0.0, -4.6), 0.0, 1.0),
                quad((4.4, -8.6), (0.0, -8.6), (0.0, -4.6), 0.0, 1.0),
                quad((-4.4, 8.6), (0.0, 8.6), (0.0, 4.6), 0.0, 1.0),
                quad((4.4, 8.6), (0.0, 8.6), (0.0, 4.6), 0.0, 1.0),
            ],
        ),
        icon(
            "text-box",
            Text,
            &["text frame", "area type", "text box"],
            {
                let mut parts = dashed(&rrect(-8.8, -8.8, 17.6, 17.6, 3.0), 12, 0.5);
                parts.extend(glyph('T', -4.0, -4.2, 8.0, 8.8));
                parts
            },
        ),
        icon("text-path", Text, &["text on path", "curve text"], {
            let curve: Vec<Pt> = (0..=24)
                .map(|i| {
                    let t = i as f32 / 24.0;
                    (
                        -9.0 + 18.0 * t,
                        4.4 - 3.0 * (std::f32::consts::TAU * t).sin(),
                    )
                })
                .collect();
            let mut parts = vec![Part {
                points: curve,
                closed: false,
                kind: Kind::Line,
            }];
            parts.extend(glyph('T', -3.4, -8.8, 6.8, 9.4));
            parts
        }),
        icon("text-rtl", Text, &["rtl", "right to left", "direction"], {
            let mut parts = pilcrow(0.0, -8.6, 8.6, 10.4);
            parts.push(line(&[(8.6, 6.6), (-8.2, 6.6)]));
            parts.push(tip_head((-8.6, 6.6), (-1.0, 0.0), 2.6));
            parts
        }),
        icon("text-ltr", Text, &["ltr", "left to right", "direction"], {
            let mut parts = pilcrow(-8.6, -8.6, 8.6, 10.4);
            parts.push(line(&[(-8.6, 6.6), (8.2, 6.6)]));
            parts.push(tip_head((8.6, 6.6), (1.0, 0.0), 2.6));
            parts
        }),
        icon(
            "text-auto-width",
            Text,
            &["auto width", "hug", "fit text"],
            {
                let mut parts = glyph('T', -5.4, -8.6, 10.8, 10.8);
                parts.extend(double_arrow((-8.6, 6.6), (8.6, 6.6), 2.6));
                parts
            },
        ),
        icon("text-auto-height", Text, &["auto height", "grow down"], {
            let mut parts = glyph('T', -8.6, -7.4, 10.4, 14.8);
            parts.extend(double_arrow((6.6, -8.6), (6.6, 8.6), 2.6));
            parts
        }),
        icon(
            "sticky-note",
            Text,
            &["note", "annotation", "memo"],
            vec![
                body(soft(
                    &[
                        (-8.6, -8.6),
                        (8.6, -8.6),
                        (8.6, 3.0),
                        (3.0, 8.6),
                        (-8.6, 8.6),
                    ],
                    2.4,
                    true,
                )),
                cut(bend(&[(3.0, 8.6), (3.0, 3.0), (8.6, 3.0)], 1.3)),
            ],
        ),
        icon("glyphs", Text, &["special character", "symbol", "ω"], {
            let mut path = vec![(-8.4, 8.0), (-3.2, 8.0), (-3.4, 5.4)];
            path.extend(arc(0.0, -0.8, 7.0, 119.0, 421.0).into_iter().skip(1));
            path.extend([(3.2, 8.0), (8.4, 8.0)]);
            let _ = &path;
            vec![bend(&path, 1.0)]
        }),
    ]
}
