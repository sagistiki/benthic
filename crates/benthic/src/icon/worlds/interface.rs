//! Interface and window (world 1), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! The window icons share `sidebar`'s frame: a body 17.2 wide and 14.8 tall, its
//! panels marked by lines cut into it.

use super::{clear, dashed, head, icon};
use crate::icon::Group::Interface;
use crate::icon::geometry::{bend, body, cut, dot, fill, line, outline, ring, rrect, soft};
use crate::icon::{IconDef, Kind, Part};

/// `sidebar`'s frame.
fn frame() -> Part {
    body(rrect(-8.6, -7.4, 17.2, 14.8, 2.8))
}

/// The frame with panel lines cut into it.
fn panes(lines: &[[(f32, f32); 2]]) -> Vec<Part> {
    let mut parts = vec![frame()];
    parts.extend(lines.iter().map(|l| cut(line(l))));
    parts
}

/// A dot inside a body: filled in the fine style, cut out when solid.
fn cut_dot(cx: f32, cy: f32, r: f32) -> Part {
    Part {
        points: ring(cx, cy, r),
        closed: true,
        kind: Kind::CutDot,
    }
}

/// A closed shape inside a body: an outline in the fine style, cut out when solid.
fn cut_body(points: Vec<(f32, f32)>) -> Part {
    Part {
        points,
        closed: true,
        kind: Kind::CutBody,
    }
}

/// A shape that hides what is under it, as `copy`'s front sheet.
fn cover(points: Vec<(f32, f32)>) -> Part {
    Part {
        points,
        closed: true,
        kind: Kind::Cover,
    }
}

/// The window: the frame, a band across its top, three dots in the band.
fn window() -> Vec<Part> {
    let mut parts = panes(&[[(-8.6, -3.4), (8.6, -3.4)]]);
    for x in [-5.8, -3.4, -1.0] {
        parts.push(cut_dot(x, -5.4, 0.8));
    }
    parts
}

/// A square with a solid band along its top: a title-bar window button. The square is
/// filled and its inside cleared below the band, so the band meets the outline exactly.
fn banded(x: f32, y: f32, side: f32) -> Vec<Part> {
    vec![
        fill(rrect(x, y, side, side, 2.4)),
        clear(rrect(x + 0.75, y + 3.6, side - 1.5, side - 4.35, 1.65)),
    ]
}

/// A switch: off is an outlined track with an outlined knob on the left; on is a
/// filled track with the knob cut out of it on the right.
fn toggle(on: bool) -> Vec<Part> {
    let track = rrect(-9.0, -5.0, 18.0, 10.0, 5.0);
    if on {
        vec![fill(track), clear(ring(4.0, 0.0, 2.8))]
    } else {
        vec![outline(track), outline(ring(-4.0, 0.0, 2.6))]
    }
}

/// The kit's `expand`: four corner brackets.
fn brackets() -> Vec<Part> {
    [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
        .map(|(sx, sy): (f32, f32)| {
            bend(
                &[
                    (8.2 * sx, 3.0 * sy),
                    (8.2 * sx, 8.2 * sy),
                    (3.0 * sx, 8.2 * sy),
                ],
                2.4,
            )
        })
        .to_vec()
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- panels and layouts
        icon(
            "sidebar-right",
            Interface,
            &["inspector", "properties", "panel", "right"],
            panes(&[[(2.8, -7.4), (2.8, 7.4)]]),
        ),
        icon(
            "sidebar-collapse",
            Interface,
            &["hide sidebar", "close panel", "fold"],
            {
                let mut parts = panes(&[[(-2.8, -7.4), (-2.8, 7.4)]]);
                parts.push(cut(head((1.6, 0.0), (-1.0, 0.0), 2.6)));
                parts
            },
        ),
        icon(
            "sidebar-expand",
            Interface,
            &["show sidebar", "open panel", "unfold"],
            {
                let mut parts = panes(&[[(-2.8, -7.4), (-2.8, 7.4)]]);
                parts.push(cut(head((4.2, 0.0), (1.0, 0.0), 2.6)));
                parts
            },
        ),
        icon(
            "sidebars",
            Interface,
            &["panels", "hide ui", "both sides"],
            panes(&[[(-4.2, -7.4), (-4.2, 7.4)], [(4.2, -7.4), (4.2, 7.4)]]),
        ),
        icon(
            "panel-bottom",
            Interface,
            &["dock", "console", "bottom panel", "status"],
            panes(&[[(-8.6, 2.8), (8.6, 2.8)]]),
        ),
        icon(
            "panel-top",
            Interface,
            &["toolbar", "header", "ribbon"],
            panes(&[[(-8.6, -2.8), (8.6, -2.8)]]),
        ),
        icon(
            "panel-float",
            Interface,
            &["undock", "detach", "float", "pop out"],
            vec![
                body(rrect(-8.8, -4.4, 12.6, 13.0, 2.6)),
                clear(rrect(-0.9, -10.3, 11.2, 10.0, 3.6)),
                body(rrect(0.6, -8.8, 8.2, 7.0, 2.2)),
            ],
        ),
        icon(
            "columns-2",
            Interface,
            &["split right", "side by side", "two panes"],
            panes(&[[(0.0, -7.4), (0.0, 7.4)]]),
        ),
        icon(
            "columns-3",
            Interface,
            &["column view", "three panes"],
            panes(&[[(-2.87, -7.4), (-2.87, 7.4)], [(2.87, -7.4), (2.87, 7.4)]]),
        ),
        icon(
            "rows-2",
            Interface,
            &["split down", "stacked", "two rows"],
            panes(&[[(-8.6, 0.0), (8.6, 0.0)]]),
        ),
        icon(
            "dashboard",
            Interface,
            &["overview", "tiles", "widgets", "home"],
            vec![
                body(rrect(-8.6, -8.6, 7.6, 10.4, 2.0)),
                body(rrect(-8.6, 3.8, 7.6, 4.8, 2.0)),
                body(rrect(1.0, -8.6, 7.6, 4.8, 2.0)),
                body(rrect(1.0, -1.8, 7.6, 10.4, 2.0)),
            ],
        ),
        icon(
            "workspace",
            Interface,
            &["layout", "workspace", "arrangement", "preset"],
            panes(&[
                [(-8.6, -3.4), (8.6, -3.4)],
                [(-8.6, 3.4), (8.6, 3.4)],
                [(-3.4, -3.4), (-3.4, 3.4)],
            ]),
        ),
        icon(
            "grid-dense",
            Interface,
            &["thumbnails small", "dense grid", "3x3"],
            {
                let mut parts = Vec::new();
                for y in [-8.2, -2.0, 4.2] {
                    for x in [-8.2, -2.0, 4.2] {
                        parts.push(body(rrect(x, y, 4.0, 4.0, 1.3)));
                    }
                }
                parts
            },
        ),
        icon(
            "gallery",
            Interface,
            &["filmstrip", "loupe", "carousel", "preview"],
            vec![
                body(rrect(-8.6, -8.6, 17.2, 10.8, 2.4)),
                body(rrect(-8.6, 4.0, 4.6, 4.6, 1.4)),
                body(rrect(-2.3, 4.0, 4.6, 4.6, 1.4)),
                body(rrect(4.0, 4.0, 4.6, 4.6, 1.4)),
            ],
        ),
        icon(
            "list-tree",
            Interface,
            &["outliner", "hierarchy", "tree", "nested"],
            vec![
                // A parent row, and an elbow line from its start down to two indented rows.
                line(&[(-3.4, -6.4), (8.4, -6.4)]),
                bend(&[(-8.0, -6.4), (-8.0, 0.0), (-4.4, 0.0)], 2.0),
                bend(&[(-8.0, 0.0), (-8.0, 6.0), (-4.4, 6.0)], 2.0),
                line(&[(-0.6, 0.0), (8.4, 0.0)]),
                line(&[(-0.6, 6.0), (8.4, 6.0)]),
            ],
        ),
        // ---- windows
        icon(
            "window",
            Interface,
            &["app window", "window menu"],
            window(),
        ),
        icon("window-plus", Interface, &["new window", "open window"], {
            let mut parts = window();
            parts.push(cut(line(&[(-2.6, 2.2), (2.6, 2.2)])));
            parts.push(cut(line(&[(0.0, -0.4), (0.0, 4.8)])));
            parts
        }),
        icon(
            "window-maximize",
            Interface,
            &["maximize", "zoom window", "title bar"],
            banded(-7.6, -7.6, 15.2),
        ),
        icon(
            "window-restore",
            Interface,
            &["restore", "unmaximize", "title bar"],
            {
                // The back window, a clear gap around the front one, then the front window.
                let mut parts = banded(-3.0, -8.6, 11.6);
                parts.push(clear(rrect(-10.1, -4.1, 14.5, 14.5, 3.8)));
                parts.extend(banded(-8.6, -2.6, 11.6));
                parts
            },
        ),
        icon(
            "tabs",
            Interface,
            &["tab bar", "documents", "tabbed"],
            vec![
                // A window whose top band is split into tabs; the first, open one has no line under it.
                frame(),
                cut(line(&[(-1.8, -7.4), (-1.8, -3.4)])),
                cut(line(&[(3.6, -7.4), (3.6, -3.4)])),
                cut(line(&[(-1.8, -3.4), (8.6, -3.4)])),
            ],
        ),
        // ---- handles and controls
        icon(
            "more-vertical",
            Interface,
            &["kebab", "overflow", "options", "ellipsis vertical"],
            vec![dot(0.0, -7.0, 1.7), dot(0.0, 0.0, 1.7), dot(0.0, 7.0, 1.7)],
        ),
        icon(
            "grip-horizontal",
            Interface,
            &["drag handle", "reorder", "horizontal"],
            {
                let mut parts = Vec::new();
                for x in [-6.2, 0.0, 6.2] {
                    parts.push(dot(x, -3.3, 1.6));
                    parts.push(dot(x, 3.3, 1.6));
                }
                parts
            },
        ),
        icon(
            "resize-corner",
            Interface,
            &["resize handle", "corner", "drag size"],
            vec![
                line(&[(8.4, -6.0), (-6.0, 8.4)]),
                line(&[(8.4, -0.6), (-0.6, 8.4)]),
                line(&[(8.4, 4.8), (4.8, 8.4)]),
            ],
        ),
        icon(
            "toggle-left",
            Interface,
            &["switch", "off", "boolean"],
            toggle(false),
        ),
        icon(
            "toggle-right",
            Interface,
            &["switch", "on", "enabled"],
            toggle(true),
        ),
        icon("apps", Interface, &["launcher", "waffle", "all apps"], {
            let mut parts = Vec::new();
            for y in [-6.6, 0.0, 6.6] {
                for x in [-6.6, 0.0, 6.6] {
                    parts.push(dot(x, y, 2.0));
                }
            }
            parts
        }),
        // ---- zoom and view
        icon(
            "minimap",
            Interface,
            &["navigator", "overview", "minimap"],
            vec![
                outline(rrect(-8.6, -7.4, 17.2, 14.8, 2.8)),
                fill(rrect(-0.6, -0.4, 6.6, 5.2, 1.2)),
                clear(rrect(1.0, 1.0, 3.2, 2.4, 0.6)),
            ],
        ),
        icon(
            "zoom-fit",
            Interface,
            &["fit screen", "zoom to fit", "fit all"],
            {
                let mut parts = brackets();
                parts.push(outline(rrect(-3.6, -2.8, 7.2, 5.6, 1.4)));
                parts
            },
        ),
        icon(
            "zoom-actual",
            Interface,
            &["100%", "actual pixels", "1:1"],
            vec![
                frame(),
                cut(bend(&[(-6.4, -1.6), (-4.4, -3.4), (-4.4, 3.6)], 0.6)),
                cut(bend(&[(2.4, -1.6), (4.4, -3.4), (4.4, 3.6)], 0.6)),
                cut_dot(-1.0, -1.4, 0.9),
                cut_dot(-1.0, 2.0, 0.9),
            ],
        ),
        icon(
            "zoom-selection",
            Interface,
            &["frame selected", "zoom to selection"],
            {
                // The lens, with four small selection corners in it.
                let mut parts = vec![
                    outline(ring(-1.6, -1.6, 6.4)),
                    line(&[(3.2, 3.2), (8.4, 8.4)]),
                ];
                for (sx, sy) in [(1.0_f32, 1.0_f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    parts.push(bend(
                        &[
                            (-1.6 + 3.0 * sx, -1.6 + 1.2 * sy),
                            (-1.6 + 3.0 * sx, -1.6 + 3.0 * sy),
                            (-1.6 + 1.2 * sx, -1.6 + 3.0 * sy),
                        ],
                        0.9,
                    ));
                }
                parts
            },
        ),
        icon(
            "drop-zone",
            Interface,
            &["drag and drop", "drop files", "import area"],
            {
                let mut parts = dashed(&rrect(-8.6, -4.0, 17.2, 12.6, 2.6), 10, 0.5);
                parts.push(clear(rrect(-4.0, -6.2, 8.0, 4.2, 0.8)));
                parts.push(line(&[(0.0, -9.4), (0.0, 3.4)]));
                parts.push(head((0.0, 3.6), (0.0, 1.0), 3.0));
                parts
            },
        ),
        icon(
            "paste",
            Interface,
            &["paste", "clipboard"],
            vec![
                body(rrect(-8.4, -7.2, 13.6, 16.0, 2.6)),
                cover(rrect(-5.0, -9.2, 6.8, 4.0, 1.6)),
                clear(rrect(-0.4, -1.0, 10.4, 11.2, 3.2)),
                body(rrect(1.0, 0.4, 7.6, 8.4, 1.8)),
            ],
        ),
        icon(
            "present",
            Interface,
            &["present", "presentation", "projector", "play"],
            vec![
                body(rrect(-9.0, -8.8, 18.0, 11.6, 2.0)),
                cut_body(soft(&[(-1.8, -5.8), (3.0, -3.0), (-1.8, -0.2)], 0.8, true)),
                line(&[(0.0, 2.8), (0.0, 5.4)]),
                line(&[(0.0, 5.4), (-4.2, 9.0)]),
                line(&[(0.0, 5.4), (4.2, 9.0)]),
            ],
        ),
        // ---- key glyphs
        icon(
            "option",
            Interface,
            &["alt", "option key", "modifier"],
            vec![
                bend(&[(-8.6, -5.6), (-3.8, -5.6), (3.8, 5.6), (8.6, 5.6)], 0.9),
                line(&[(2.6, -5.6), (8.6, -5.6)]),
            ],
        ),
        icon(
            "shift",
            Interface,
            &["shift key", "modifier"],
            vec![body(soft(
                &[
                    (0.0, -9.0),
                    (8.8, 0.4),
                    (4.0, 0.4),
                    (4.0, 8.6),
                    (-4.0, 8.6),
                    (-4.0, 0.4),
                    (-8.8, 0.4),
                ],
                1.4,
                true,
            ))],
        ),
        icon(
            "backspace",
            Interface,
            &["delete key", "erase left"],
            vec![
                body(soft(
                    &[
                        (-9.2, 0.0),
                        (-3.4, -7.0),
                        (8.8, -7.0),
                        (8.8, 7.0),
                        (-3.4, 7.0),
                    ],
                    1.6,
                    true,
                )),
                cut(line(&[(0.0, -2.6), (5.2, 2.6)])),
                cut(line(&[(0.0, 2.6), (5.2, -2.6)])),
            ],
        ),
    ]
}
