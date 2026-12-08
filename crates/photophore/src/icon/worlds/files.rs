//! Files and documents (world 3), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! The pages are the kit's `file` (a page with its top-right corner folded), the folders
//! its `folder`. What a page holds is cut into it, so the solid style keeps it; a badge
//! over a page's bottom-right corner sits in a cleared ring of its own.

use super::{all_turned, clear, icon};
use crate::icon::Group::Files;
use crate::icon::geometry::{arc, bend, body, cut, dot, line, outline, placed, ring, rrect, soft};
use crate::icon::{IconDef, Kind, Part};

const PAGE: [(f32, f32); 5] = [
    (-6.4, -8.6),
    (1.8, -8.6),
    (6.4, -4.0),
    (6.4, 8.6),
    (-6.4, 8.6),
];

/// The kit's `file`: a page with its top-right corner folded.
fn page() -> Vec<Part> {
    vec![
        body(soft(&PAGE, 2.0, true)),
        cut(bend(&[(1.8, -8.6), (1.8, -4.0), (6.4, -4.0)], 1.3)),
    ]
}

/// The page holding `inside` (parts cut into it).
fn page_with(inside: Vec<Part>) -> Vec<Part> {
    let mut parts = page();
    parts.extend(inside);
    parts
}

/// The page moved up and left, a cleared ring at its bottom-right corner, and `badge`
/// drawn in the ring (centred on 5.0, 5.0).
fn page_badged(badge: Vec<Part>) -> Vec<Part> {
    let mut parts = placed(page(), 0.92, -1.6, -1.0);
    parts.push(clear(ring(5.0, 5.0, 5.4)));
    parts.extend(badge);
    parts
}

/// The kit's `folder`.
fn folder() -> Part {
    body(soft(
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
    ))
}

/// A floppy disk: its top-right corner cut, a shutter at the top, a label below.
fn floppy() -> Vec<Part> {
    vec![
        body(soft(
            &[
                (-8.6, -8.6),
                (4.6, -8.6),
                (8.6, -4.6),
                (8.6, 8.6),
                (-8.6, 8.6),
            ],
            2.4,
            true,
        )),
        cut(bend(
            &[(-4.6, -8.6), (-4.6, -4.4), (3.0, -4.4), (3.0, -8.6)],
            1.0,
        )),
        cut(bend(
            &[(-5.0, 8.6), (-5.0, 2.0), (5.0, 2.0), (5.0, 8.6)],
            1.2,
        )),
    ]
}

/// A part of the given kind.
fn of_kind(points: Vec<(f32, f32)>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

/// A dot cut into a body.
fn cut_dot(cx: f32, cy: f32, r: f32) -> Part {
    of_kind(ring(cx, cy, r), true, Kind::CutDot)
}

/// A closed outline cut into a body.
fn cut_body(points: Vec<(f32, f32)>) -> Part {
    of_kind(points, true, Kind::CutBody)
}

/// A line drawn over a body with a cleared path around it.
fn gapped(points: &[(f32, f32)]) -> Vec<Part> {
    vec![of_kind(points.to_vec(), false, Kind::Gap), line(points)]
}

/// A small chevron head cut into a body.
fn cut_head(tip: (f32, f32), dir: (f32, f32), size: f32) -> Part {
    let (bx, by) = (-dir.0 * size, -dir.1 * size);
    let (px, py) = (-dir.1 * size, dir.0 * size);
    cut(bend(
        &[
            (tip.0 + bx + px, tip.1 + by + py),
            tip,
            (tip.0 + bx - px, tip.1 + by - py),
        ],
        1.0,
    ))
}

/// The kit's `edit` pencil, scaled and placed, with a cleared outline around it.
fn pencil(k: f32, dx: f32, dy: f32) -> Vec<Part> {
    let pts = [
        (-8.4, 8.4),
        (-7.2, 3.4),
        (3.4, -7.2),
        (7.2, -3.4),
        (-3.4, 7.2),
    ];
    let at = |s: f32| -> Vec<(f32, f32)> {
        soft(&pts, 1.5, true)
            .into_iter()
            .map(|(x, y)| (x * s + dx, y * s + dy))
            .collect()
    };
    // The cleared margin is a wide stroke of the background along the pencil's outline.
    vec![
        clear(at(k)),
        of_kind(at(k), true, Kind::Gap),
        body(at(k)),
        cut(line(&[
            (0.6 * k + dx, -4.4 * k + dy),
            (4.4 * k + dx, -0.6 * k + dy),
        ])),
    ]
}

/// The kit's `settings` cog, as points.
fn gear(k: f32, dx: f32, dy: f32) -> Vec<(f32, f32)> {
    let mut pts = Vec::new();
    for i in 0..8 {
        for (r, off) in [(6.5_f32, -13.0_f32), (8.9, -8.0), (8.9, 8.0), (6.5, 13.0)] {
            let t = (i as f32 * 45.0 + off).to_radians();
            pts.push((r * t.cos() * k + dx, r * t.sin() * k + dy));
        }
    }
    soft(&pts, 0.9 * k, true)
}

/// The kit's `undo` arrow, scaled and placed.
fn undo_arrow(k: f32, dx: f32, dy: f32) -> Vec<Part> {
    let m = |p: (f32, f32)| (p.0 * k + dx, p.1 * k + dy);
    let mut path = vec![m((-8.0, -3.0)), m((2.5, -3.0))];
    path.extend(arc(2.5, 2.5, 5.5, -90.0, 90.0).into_iter().skip(1).map(m));
    path.push(m((-1.5, 8.0)));
    vec![
        bend(&[m((-3.4, -7.6)), m((-8.0, -3.0)), m((-3.4, 1.6))], 1.4 * k),
        of_kind(path, false, Kind::Line),
    ]
}

/// Capital letters as strokes in a box `w` wide and `h` tall at `x`, `y` (top left),
/// cut into whatever is under them.
fn letters(text: &str, x: f32, y: f32, w: f32, h: f32, gap: f32) -> Vec<Part> {
    let mut parts = Vec::new();
    for (i, ch) in text.chars().enumerate() {
        let x0 = x + i as f32 * (w + gap);
        let m = |pts: &[(f32, f32)]| -> Vec<(f32, f32)> {
            pts.iter().map(|&(u, v)| (x0 + u * w, y + v * h)).collect()
        };
        let r = 0.18 * w;
        match ch {
            'P' => parts.push(cut(bend(
                &m(&[(0.0, 1.0), (0.0, 0.0), (1.0, 0.0), (1.0, 0.55), (0.0, 0.55)]),
                r,
            ))),
            'D' => parts.push(of_kind(
                soft(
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
                true,
                Kind::Cut,
            )),
            'F' => {
                parts.push(cut(bend(&m(&[(1.0, 0.0), (0.0, 0.0), (0.0, 1.0)]), r)));
                parts.push(cut(line(&m(&[(0.0, 0.5), (0.8, 0.5)]))));
            }
            'Z' => parts.push(cut(bend(
                &m(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]),
                r * 0.6,
            ))),
            'I' => {
                parts.push(cut(line(&m(&[(0.5, 0.0), (0.5, 1.0)]))));
                parts.push(cut(line(&m(&[(0.15, 0.0), (0.85, 0.0)]))));
                parts.push(cut(line(&m(&[(0.15, 1.0), (0.85, 1.0)]))));
            }
            'C' => parts.push(cut(bend(
                &m(&[(1.0, 0.0), (0.0, 0.0), (0.0, 1.0), (1.0, 1.0)]),
                0.45 * w,
            ))),
            'S' => parts.push(cut(bend(
                &m(&[
                    (1.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.5),
                    (1.0, 0.5),
                    (1.0, 1.0),
                    (0.0, 1.0),
                ]),
                0.28 * w,
            ))),
            'V' => parts.push(cut(bend(
                &m(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]),
                0.25 * w,
            ))),
            'G' => parts.push(cut(bend(
                &m(&[
                    (1.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 1.0),
                    (1.0, 1.0),
                    (1.0, 0.55),
                    (0.5, 0.55),
                ]),
                0.4 * w,
            ))),
            _ => {}
        }
    }
    parts
}

/// A label band the full width of the icon across the page's lower half,
/// with `text` in letters as large as the band allows.
fn page_tagged(text: &str) -> Vec<Part> {
    let mut parts = page();
    let band = rrect(-9.6, -0.4, 19.2, 9.0, 2.2);
    parts.push(clear(band.clone()));
    parts.push(of_kind(band.clone(), true, Kind::Gap));
    parts.push(body(band));
    let (w, gap) = (4.0, 1.3);
    let n = text.chars().count() as f32;
    let total = n * w + (n - 1.0) * gap;
    parts.extend(letters(text, -total / 2.0, 1.4, w, 5.4, gap));
    parts
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- saving
        icon("save", Files, &["save", "floppy", "disk"], floppy()),
        icon("save-all", Files, &["save all", "floppies"], {
            // The back disk shows only its top and right edges past the front one.
            let mut parts = vec![of_kind(
                soft(
                    &[(-5.6, -9.0), (5.0, -9.0), (8.6, -5.4), (8.6, 5.6)],
                    2.0,
                    false,
                ),
                false,
                Kind::Line,
            )];
            parts.push(clear(rrect(-10.2, -6.6, 16.8, 16.8, 3.6)));
            parts.extend(placed(floppy(), 0.78, -1.9, 1.9));
            parts
        }),
        icon("save-as", Files, &["save as", "save copy", "new name"], {
            let mut parts = placed(floppy(), 0.88, -1.0, -1.0);
            parts.extend(pencil(0.5, 5.2, 5.2));
            parts
        }),
        // ---- several files
        icon("files", Files, &["multiple", "documents", "batch"], {
            // The back page shows only its top and right edges past the front one.
            let mut parts = vec![of_kind(
                soft(
                    &[
                        (-3.6, -7.4),
                        (-3.6, -9.0),
                        (3.4, -9.0),
                        (8.4, -4.0),
                        (8.4, 6.8),
                        (6.8, 6.8),
                    ],
                    1.6,
                    false,
                ),
                false,
                Kind::Line,
            )];
            parts.extend(placed(page(), 0.86, -2.4, 1.6));
            parts
        }),
        icon(
            "duplicate",
            Files,
            &["duplicate", "clone", "copy plus"],
            vec![
                outline(rrect(-8.6, -8.6, 11.6, 11.6, 2.7)),
                of_kind(rrect(-3.0, -3.0, 11.6, 11.6, 2.7), true, Kind::Cover),
                cut(line(&[(0.4, 2.8), (5.2, 2.8)])),
                cut(line(&[(2.8, 0.4), (2.8, 5.2)])),
            ],
        ),
        icon(
            "rename",
            Files,
            &["rename", "edit name", "label"],
            vec![
                body(rrect(-9.0, -4.6, 18.0, 9.2, 2.4)),
                clear(rrect(3.8, -5.8, 4.8, 11.6, 1.0)),
                line(&[(6.2, -6.8), (6.2, 6.8)]),
                line(&[(4.2, -7.2), (8.2, -7.2)]),
                line(&[(4.2, 7.2), (8.2, 7.2)]),
                cut(line(&[(-5.8, 0.0), (0.4, 0.0)])),
            ],
        ),
        // ---- pages by kind
        icon(
            "file-image",
            Files,
            &["picture file", "png", "jpg"],
            page_with(vec![
                cut(bend(
                    &[(-6.4, 6.4), (-2.2, 2.4), (0.8, 5.0), (2.4, 3.6), (6.4, 6.6)],
                    1.0,
                )),
                cut_dot(-2.0, -1.2, 1.2),
            ]),
        ),
        icon(
            "file-video",
            Files,
            &["movie file", "clip", "mp4"],
            page_with(vec![cut_body(soft(
                &[(-2.0, -0.4), (3.4, 2.8), (-2.0, 6.0)],
                1.0,
                true,
            ))]),
        ),
        icon(
            "file-audio",
            Files,
            &["sound file", "wav", "sample"],
            page_with(vec![
                cut(line(&[(-2.8, 1.6), (-2.8, 4.8)])),
                cut(line(&[(0.0, -0.6), (0.0, 7.0)])),
                cut(line(&[(2.8, 1.0), (2.8, 5.4)])),
            ]),
        ),
        icon(
            "file-code",
            Files,
            &["source", "script", "code file"],
            page_with(vec![
                cut(bend(&[(-1.2, 0.2), (-3.8, 3.0), (-1.2, 5.8)], 0.8)),
                cut(bend(&[(1.2, 0.2), (3.8, 3.0), (1.2, 5.8)], 0.8)),
            ]),
        ),
        icon(
            "file-archive",
            Files,
            &["zip", "compressed", "bundle"],
            page_tagged("ZIP"),
        ),
        icon(
            "file-pdf",
            Files,
            &["pdf", "export pdf", "print file"],
            page_tagged("PDF"),
        ),
        icon(
            "file-font",
            Files,
            &["font file", "ttf", "otf"],
            page_with(vec![
                cut(bend(&[(-3.6, 6.4), (0.0, -1.0), (3.6, 6.4)], 0.8)),
                cut(line(&[(-2.0, 3.6), (2.0, 3.6)])),
            ]),
        ),
        icon(
            "file-3d",
            Files,
            &["model file", "mesh", "glb"],
            page_with(vec![
                // The cube's edges cut as lines, as large as the page allows.
                of_kind(
                    soft(
                        &[
                            (0.0, -2.6),
                            (4.4, -0.2),
                            (4.4, 4.8),
                            (0.0, 7.2),
                            (-4.4, 4.8),
                            (-4.4, -0.2),
                        ],
                        0.9,
                        true,
                    ),
                    true,
                    Kind::Cut,
                ),
                cut(bend(&[(-4.2, -0.1), (0.0, 2.3), (4.2, -0.1)], 0.6)),
                cut(line(&[(0.0, 2.3), (0.0, 7.0)])),
            ]),
        ),
        icon(
            "file-spreadsheet",
            Files,
            &["csv", "sheet file", "table"],
            page_tagged("CSV"),
        ),
        icon(
            "file-vector",
            Files,
            &["svg", "vector file", "eps"],
            page_with(vec![
                of_kind(
                    (0..=14)
                        .map(|i| {
                            let t = i as f32 / 14.0;
                            let (a, c, b) = ((-3.8, 6.0), (-3.8, -1.0), (3.6, -1.0));
                            let u = 1.0 - t;
                            (
                                u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                                u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
                            )
                        })
                        .collect(),
                    false,
                    Kind::Cut,
                ),
                of_kind(rrect(-5.3, 4.5, 3.0, 3.0, 0.8), true, Kind::CutDot),
                of_kind(rrect(2.1, -2.5, 3.0, 3.0, 0.8), true, Kind::CutDot),
            ]),
        ),
        icon(
            "file-settings",
            Files,
            &["preset", "config", "preferences file"],
            page_with(vec![cut_body(gear(0.56, 0.0, 2.4)), dot(0.0, 2.4, 1.5)]),
        ),
        icon(
            "file-missing",
            Files,
            &["offline", "missing", "not found"],
            page_with(vec![
                cut(bend(
                    &{
                        let mut q = arc(0.0, 1.0, 2.2, 190.0, 395.0);
                        q.extend([(0.0, 3.6), (0.0, 4.4)]);
                        q
                    },
                    1.0,
                )),
                cut_dot(0.0, 6.6, 0.95),
            ]),
        ),
        icon(
            "file-minus",
            Files,
            &["remove", "exclude"],
            page_with(vec![cut(line(&[(-2.6, 2.6), (2.6, 2.6)]))]),
        ),
        icon(
            "file-info",
            Files,
            &["metadata", "properties", "exif"],
            page_with(vec![
                cut(line(&[(0.0, 2.2), (0.0, 6.4)])),
                cut_dot(0.0, -0.6, 1.1),
            ]),
        ),
        icon(
            "file-template",
            Files,
            &["template", "starter", "preset document"],
            page_with(vec![
                // A layout to fill: a header block, a picture block, two lines of text.
                of_kind(rrect(-3.8, -2.6, 7.6, 2.6, 0.8), true, Kind::Cut),
                of_kind(rrect(-3.8, 1.8, 3.6, 4.6, 0.8), true, Kind::Cut),
                cut(line(&[(1.6, 2.6), (3.8, 2.6)])),
                cut(line(&[(1.6, 5.6), (3.8, 5.6)])),
            ]),
        ),
        // ---- pages with a badge
        icon(
            "file-search",
            Files,
            &["find file", "search files"],
            page_badged(vec![
                outline(ring(4.2, 4.2, 3.0)),
                line(&[(6.4, 6.4), (8.6, 8.6)]),
            ]),
        ),
        icon(
            "file-lock",
            Files,
            &["read-only", "locked", "protected"],
            page_badged(vec![
                of_kind(
                    {
                        let mut s = vec![(3.2, 4.4), (3.2, 3.0)];
                        s.extend(arc(5.0, 3.0, 1.8, 190.0, 350.0));
                        s.extend([(6.8, 3.0), (6.8, 4.4)]);
                        s
                    },
                    false,
                    Kind::Line,
                ),
                body(rrect(1.8, 4.4, 6.4, 4.6, 1.3)),
            ]),
        ),
        icon(
            "file-link",
            Files,
            &["linked", "reference", "alias"],
            page_badged(
                all_turned(
                    vec![
                        outline(rrect(-4.8, -1.8, 6.0, 3.6, 1.8)),
                        outline(rrect(-1.2, -1.8, 6.0, 3.6, 1.8)),
                    ],
                    -45.0,
                )
                .into_iter()
                .map(|p| Part {
                    points: p.points.iter().map(|&(x, y)| (x + 5.0, y + 5.0)).collect(),
                    ..p
                })
                .collect(),
            ),
        ),
        icon(
            "file-clock",
            Files,
            &["recent", "versions", "autosave"],
            page_badged(vec![
                outline(ring(5.0, 5.0, 3.6)),
                bend(&[(5.0, 3.0), (5.0, 5.0), (6.4, 5.8)], 0.5),
            ]),
        ),
        icon(
            "file-revert",
            Files,
            &["revert", "discard changes"],
            page_badged(undo_arrow(0.42, 5.2, 4.6)),
        ),
        // ---- in and out
        icon("file-import", Files, &["import", "bring in", "place"], {
            let mut parts = placed(page(), 1.0, 2.4, 0.0);
            parts.extend(gapped(&[(-9.0, 2.4), (1.4, 2.4)]));
            parts.push(of_kind(
                vec![(-1.6, -0.8), (1.8, 2.4), (-1.6, 5.6)],
                false,
                Kind::Gap,
            ));
            parts.push(bend(&[(-1.6, -0.8), (1.8, 2.4), (-1.6, 5.6)], 0.9));
            parts
        }),
        icon("file-export", Files, &["export", "output", "save out"], {
            let mut parts = placed(page(), 1.0, -2.4, 0.0);
            parts.extend(gapped(&[(-1.0, 2.4), (8.8, 2.4)]));
            parts.push(of_kind(
                vec![(5.6, -0.8), (9.0, 2.4), (5.6, 5.6)],
                false,
                Kind::Gap,
            ));
            parts.push(bend(&[(5.6, -0.8), (9.0, 2.4), (5.6, 5.6)], 0.9));
            parts
        }),
        // ---- folders
        icon(
            "folder-up",
            Files,
            &["parent folder", "up", "enclosing"],
            vec![
                folder(),
                cut(line(&[(0.0, 5.0), (0.0, -0.6)])),
                cut_head((0.0, -1.0), (0.0, -1.0), 3.0),
            ],
        ),
        icon(
            "folder-move",
            Files,
            &["move to", "relocate"],
            vec![
                folder(),
                cut(line(&[(-4.2, 1.6), (3.6, 1.6)])),
                cut_head((4.0, 1.6), (1.0, 0.0), 3.0),
            ],
        ),
        icon(
            "folder-minus",
            Files,
            &["remove folder", "unwatch"],
            vec![folder(), cut(line(&[(-2.8, 1.6), (2.8, 1.6)]))],
        ),
        // ---- books and bin
        icon("library", Files, &["library", "assets", "collection"], {
            let (sn, cs) = 18.0_f32.to_radians().sin_cos();
            let lean: Vec<(f32, f32)> = rrect(0.0, -13.0, 3.6, 13.0, 1.3)
                .into_iter()
                .map(|(x, y)| (x * cs - y * sn + 2.4, x * sn + y * cs + 8.6))
                .collect();
            vec![
                body(rrect(-8.6, -6.4, 4.2, 15.0, 1.3)),
                cut(line(&[(-8.6, -2.6), (-4.4, -2.6)])),
                body(rrect(-3.0, -8.6, 4.2, 17.2, 1.3)),
                cut(line(&[(-3.0, -4.6), (1.2, -4.6)])),
                body(lean),
            ]
        }),
        icon(
            "book-open",
            Files,
            &["manual", "docs", "read", "guide"],
            vec![
                body(soft(
                    &[
                        (0.0, -4.4),
                        (-3.0, -7.6),
                        (-9.0, -7.6),
                        (-9.0, 6.0),
                        (-3.4, 6.0),
                        (0.0, 8.6),
                        (3.4, 6.0),
                        (9.0, 6.0),
                        (9.0, -7.6),
                        (3.0, -7.6),
                    ],
                    1.6,
                    true,
                )),
                cut(line(&[(0.0, -4.4), (0.0, 8.0)])),
            ],
        ),
        icon(
            "trash-restore",
            Files,
            &["restore", "undelete", "put back"],
            vec![
                line(&[(-8.2, -5.0), (8.2, -5.0)]),
                bend(&[(-3.2, -5.0), (-3.2, -8.4), (3.2, -8.4), (3.2, -5.0)], 1.5),
                body(soft(
                    &[(-6.2, -5.0), (6.2, -5.0), (5.2, 8.4), (-5.2, 8.4)],
                    2.2,
                    true,
                )),
                cut(line(&[(0.0, 5.4), (0.0, -0.6)])),
                cut_head((0.0, -1.0), (0.0, -1.0), 2.8),
            ],
        ),
    ]
}
