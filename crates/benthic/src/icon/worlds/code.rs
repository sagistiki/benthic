//! Code, development and git (world 10), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Git drawings use the kit's `branch` language: thin lines between commit rings of
//! radius 2.7. Code lines are plain strokes like the kit's `list`.

use super::{all_turned, arrow_head, arrow_to, clear, cursor_shape, dashed, dotted, icon, quad};
use crate::icon::Group::Code;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, line, outline, placed, ring, rrect, soft,
};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

const R: f32 = 2.7;

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

fn commit(x: f32, y: f32) -> Part {
    outline(ring(x, y, R))
}

fn chevron(tip: Pt, dir: Pt, size: f32) -> Part {
    let (bx, by) = (-dir.0 * size, -dir.1 * size);
    let (px, py) = (-dir.1 * size, dir.0 * size);
    bend(
        &[
            (tip.0 + bx + px, tip.1 + by + py),
            tip,
            (tip.0 + bx - px, tip.1 + by - py),
        ],
        1.2,
    )
}

/// The kit's `folder`, scaled and placed.
fn folder_pts(k: f32, dx: f32, dy: f32) -> Vec<Pt> {
    soft(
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
    )
    .into_iter()
    .map(|(x, y)| (x * k + dx, y * k + dy))
    .collect()
}

/// The kit's `bug`, scaled and placed.
fn bug(k: f32, dx: f32, dy: f32) -> Vec<Part> {
    let mut parts = vec![
        of_kind(arc(0.0, -4.2, 3.2, 180.0, 360.0), false, Kind::Line),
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
    placed(parts, k, dx, dy)
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- git
        icon(
            "git-commit",
            Code,
            &["commit", "revision", "sha"],
            vec![
                line(&[(-9.0, 0.0), (-3.4, 0.0)]),
                outline(ring(0.0, 0.0, 3.4)),
                line(&[(3.4, 0.0), (9.0, 0.0)]),
            ],
        ),
        icon(
            "git-merge",
            Code,
            &["merge", "join"],
            vec![
                commit(-5.6, -6.2),
                line(&[(-5.6, -3.5), (-5.6, 9.0)]),
                quad((-5.6, -1.4), (-5.6, 5.8), (2.9, 5.8), 0.0, 1.0),
                commit(5.6, 5.8),
            ],
        ),
        icon(
            "git-pull-request",
            Code,
            &["pull request", "pr", "merge request"],
            vec![
                commit(-5.6, -6.2),
                line(&[(-5.6, -3.5), (-5.6, 9.0)]),
                commit(5.6, 6.2),
                bend(&[(5.6, 3.5), (5.6, -6.2), (0.8, -6.2)], 2.4),
                arrow_head((0.2, -6.2), (-1.0, 0.0), 2.6),
            ],
        ),
        icon(
            "git-pull-request-closed",
            Code,
            &["closed pr", "rejected"],
            vec![
                commit(-5.6, -6.2),
                line(&[(-5.6, -3.5), (-5.6, 9.0)]),
                commit(5.6, 6.2),
                line(&[(5.6, 3.5), (5.6, -1.6)]),
                line(&[(3.6, -8.4), (7.6, -4.4)]),
                line(&[(7.6, -8.4), (3.6, -4.4)]),
            ],
        ),
        icon("git-pull-request-draft", Code, &["draft pr", "wip"], {
            let mut parts = vec![
                commit(-5.6, -6.2),
                line(&[(-5.6, -3.5), (-5.6, 9.0)]),
                commit(5.6, 6.2),
            ];
            parts.extend(dotted(&[(5.6, 2.0), (5.6, -8.4)], 4, 0.9, false));
            parts
        }),
        icon(
            "git-fork",
            Code,
            &["fork", "copy repo"],
            vec![
                commit(-5.6, -6.2),
                commit(5.6, -6.2),
                commit(0.0, 6.2),
                bend(&[(-5.6, -3.5), (-5.6, 0.0), (5.6, 0.0), (5.6, -3.5)], 2.0),
                line(&[(0.0, 0.0), (0.0, 3.5)]),
            ],
        ),
        icon(
            "git-compare",
            Code,
            &["compare", "range"],
            vec![
                commit(-5.6, -6.2),
                bend(&[(-5.6, -3.5), (-5.6, 6.2), (0.4, 6.2)], 2.4),
                arrow_head((1.0, 6.2), (1.0, 0.0), 2.4),
                commit(5.6, 6.2),
                bend(&[(5.6, 3.5), (5.6, -6.2), (-0.4, -6.2)], 2.4),
                arrow_head((-1.0, -6.2), (-1.0, 0.0), 2.4),
            ],
        ),
        icon(
            "git-graph",
            Code,
            &["graph", "history", "log"],
            vec![
                line(&[(-5.6, -9.0), (-5.6, 9.0)]),
                clear(ring(-5.6, -5.4, 3.2)),
                commit(-5.6, -5.4),
                clear(ring(-5.6, 3.4, 3.2)),
                commit(-5.6, 3.4),
                quad((-5.6, 0.4), (-5.6, -4.6), (2.9, -4.6), 0.0, 1.0),
                commit(5.6, -4.6),
            ],
        ),
        icon(
            "git-push",
            Code,
            &["push", "upload"],
            vec![
                commit(0.0, 6.2),
                line(&[(0.0, 3.5), (0.0, -8.4)]),
                arrow_head((0.0, -8.8), (0.0, -1.0), 3.4),
            ],
        ),
        icon(
            "git-pull",
            Code,
            &["pull", "fetch"],
            vec![
                line(&[(0.0, -9.0), (0.0, 1.8)]),
                arrow_head((0.0, 2.2), (0.0, 1.0), 3.4),
                commit(0.0, 6.4),
            ],
        ),
        icon("git-stash", Code, &["stash", "shelve"], {
            let mut parts = vec![
                bend(&[(-8.0, 2.4), (-8.0, 8.4), (8.0, 8.4), (8.0, 2.4)], 2.4),
                commit(0.0, -6.0),
            ];
            parts.extend(arrow_to((0.0, -3.0), (0.0, 4.6), 2.2));
            parts
        }),
        icon("git-conflict", Code, &["conflict", "collision"], {
            let mut parts = arrow_to((-9.0, 0.0), (-2.0, 0.0), 2.8);
            parts.extend(arrow_to((9.0, 0.0), (2.0, 0.0), 2.8));
            parts.push(line(&[(0.0, -5.6), (0.0, 5.6)]));
            parts
        }),
        icon(
            "diff",
            Code,
            &["diff", "changes", "compare files"],
            vec![
                body(rrect(-9.0, -7.6, 8.0, 15.2, 2.0)),
                cut(line(&[(-7.2, 0.0), (-2.8, 0.0)])),
                cut(line(&[(-5.0, -2.2), (-5.0, 2.2)])),
                body(rrect(1.0, -7.6, 8.0, 15.2, 2.0)),
                cut(line(&[(2.8, 0.0), (7.2, 0.0)])),
            ],
        ),
        icon(
            "repo",
            Code,
            &["repository", "repo", "project"],
            vec![
                body(rrect(-7.0, -9.0, 14.0, 18.0, 2.6)),
                cut(line(&[(-3.4, -9.0), (-3.4, 9.0)])),
                of_kind(ring(1.6, -4.4, 1.3), true, Kind::Cut),
                of_kind(ring(1.6, 4.4, 1.3), true, Kind::Cut),
                cut(line(&[(1.6, -3.1), (1.6, 3.1)])),
            ],
        ),
        icon(
            "issue",
            Code,
            &["issue", "ticket", "open"],
            vec![outline(ring(0.0, 0.0, 8.4)), dot(0.0, 0.0, 2.2)],
        ),
        icon(
            "code-review",
            Code,
            &["review", "comment on code"],
            vec![
                body(soft(
                    &[
                        (-8.6, -8.0),
                        (8.6, -8.0),
                        (8.6, 4.2),
                        (-2.4, 4.2),
                        (-8.6, 8.8),
                    ],
                    2.6,
                    true,
                )),
                cut(bend(&[(-1.6, -5.6), (-4.4, -2.0), (-1.6, 1.6)], 0.8)),
                cut(bend(&[(1.6, -5.6), (4.4, -2.0), (1.6, 1.6)], 0.8)),
            ],
        ),
        icon(
            "pipeline",
            Code,
            &["ci", "pipeline", "actions", "workflow run"],
            vec![
                dot(-6.6, 0.0, 2.6),
                line(&[(-3.6, 0.0), (-2.6, 0.0)]),
                dot(0.0, 0.0, 2.6),
                line(&[(2.6, 0.0), (4.0, 0.0)]),
                outline(ring(6.6, 0.0, 2.2)),
            ],
        ),
        icon("rocket", Code, &["deploy", "launch", "ship", "release"], {
            let r = vec![
                body(soft(
                    &[
                        (0.0, -10.0),
                        (3.0, -5.2),
                        (3.0, 3.2),
                        (-3.0, 3.2),
                        (-3.0, -5.2),
                    ],
                    1.4,
                    true,
                )),
                of_kind(ring(0.0, -3.2, 1.3), true, Kind::CutBody),
                body(soft(
                    &[(-3.0, -0.4), (-6.0, 3.6), (-6.0, 5.2), (-3.0, 3.2)],
                    0.8,
                    true,
                )),
                body(soft(
                    &[(3.0, -0.4), (6.0, 3.6), (6.0, 5.2), (3.0, 3.2)],
                    0.8,
                    true,
                )),
                of_kind(
                    soft(&[(-1.6, 4.6), (1.6, 4.6), (0.0, 8.8)], 0.8, true),
                    true,
                    Kind::Dot,
                ),
            ];
            placed(all_turned(r, 45.0), 0.95, 0.6, -0.6)
        }),
        icon(
            "package",
            Code,
            &["package", "dependency", "crate", "npm"],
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
                cut(line(&[(-3.9, -6.6), (3.9, -2.2)])),
                cut(line(&[(3.9, -2.2), (3.9, 6.2)])),
            ],
        ),
        icon(
            "container",
            Code,
            &["container", "docker", "image"],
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
                cut(line(&[(-5.2, -2.6), (-5.2, 5.6)])),
                cut(line(&[(-2.6, -1.2), (-2.6, 7.0)])),
                cut(line(&[(2.6, -1.2), (2.6, 7.0)])),
                cut(line(&[(5.2, -2.6), (5.2, 5.6)])),
            ],
        ),
        icon("api", Code, &["api", "endpoint", "request"], {
            let mut parts = vec![
                body(rrect(-9.0, -4.6, 4.6, 9.2, 1.6)),
                body(rrect(4.4, -4.6, 4.6, 9.2, 1.6)),
            ];
            parts.extend(arrow_to((-2.8, -2.2), (2.8, -2.2), 1.8));
            parts.extend(arrow_to((2.8, 2.2), (-2.8, 2.2), 1.8));
            parts
        }),
        icon(
            "webhook",
            Code,
            &["webhook", "callback", "hook"],
            vec![
                outline(ring(0.0, -5.8, 2.4)),
                outline(ring(-6.4, 5.2, 2.4)),
                outline(ring(6.4, 5.2, 2.4)),
                quad((-1.8, -3.8), (-5.4, -1.4), (-5.6, 2.8), 0.0, 1.0),
                quad((1.8, -3.8), (5.4, -1.4), (5.6, 2.8), 0.0, 1.0),
                quad((-3.8, 6.8), (0.0, 8.8), (3.8, 6.8), 0.0, 1.0),
            ],
        ),
        icon(
            "remote",
            Code,
            &["remote", "ssh", "connect"],
            vec![
                chevron((-1.8, 0.0), (1.0, 0.0), 5.4),
                chevron((1.8, 0.0), (-1.0, 0.0), 5.4),
            ],
        ),
        icon(
            "variable",
            Code,
            &["variable", "x", "value"],
            vec![
                quad((-4.4, -8.4), (-9.6, 0.0), (-4.4, 8.4), 0.0, 1.0),
                quad((4.4, -8.4), (9.6, 0.0), (4.4, 8.4), 0.0, 1.0),
                line(&[(-2.2, -3.6), (2.6, 3.6)]),
                line(&[(2.2, -3.6), (-2.6, 3.6)]),
            ],
        ),
        icon(
            "function",
            Code,
            &["function", "method", "lambda"],
            vec![
                quad((4.0, -7.6), (0.6, -9.8), (-0.4, -4.0), 0.0, 1.0),
                line(&[(-0.4, -4.0), (-1.8, 5.2)]),
                quad((-1.8, 5.2), (-2.6, 9.6), (-6.0, 7.8), 0.0, 1.0),
                line(&[(-4.4, -2.2), (3.0, -2.2)]),
            ],
        ),
        icon(
            "brackets",
            Code,
            &["array", "brackets", "list"],
            vec![
                bend(&[(-3.4, -8.0), (-7.0, -8.0), (-7.0, 8.0), (-3.4, 8.0)], 1.4),
                bend(&[(3.4, -8.0), (7.0, -8.0), (7.0, 8.0), (3.4, 8.0)], 1.4),
            ],
        ),
        // ---- debugging
        icon("debug", Code, &["debug", "run debug"], {
            let mut parts = bug(0.78, -1.8, -1.6);
            parts.push(clear(ring(5.8, 5.8, 4.6)));
            parts.push(fill(soft(&[(3.6, 2.6), (9.0, 5.8), (3.6, 9.0)], 1.0, true)));
            parts
        }),
        icon(
            "breakpoint",
            Code,
            &["breakpoint", "stop point"],
            vec![
                dot(-6.4, -2.6, 2.6),
                line(&[(-1.6, -2.6), (8.6, -2.6)]),
                line(&[(-1.6, 3.4), (5.6, 3.4)]),
            ],
        ),
        icon("step-over", Code, &["step over", "next"], {
            let (s, c) = 345.0_f32.to_radians().sin_cos();
            vec![
                of_kind(arc(0.0, 2.6, 7.4, 195.0, 342.0), false, Kind::Line),
                arrow_head((7.4 * c, 2.6 + 7.4 * s), (-s, c), 2.6),
                dot(0.0, 6.4, 2.0),
            ]
        }),
        icon("step-into", Code, &["step into"], {
            let mut parts = arrow_to((0.0, -9.0), (0.0, 1.6), 3.0);
            parts.push(dot(0.0, 6.6, 2.0));
            parts
        }),
        icon("step-out", Code, &["step out"], {
            let mut parts = arrow_to((0.0, 2.6), (0.0, -9.0), 3.0);
            parts.push(dot(0.0, 6.6, 2.0));
            parts
        }),
        icon(
            "debug-continue",
            Code,
            &["continue", "resume"],
            vec![
                line(&[(-6.4, -7.0), (-6.4, 7.0)]),
                body(soft(&[(-2.0, -7.0), (8.6, 0.0), (-2.0, 7.0)], 2.0, true)),
            ],
        ),
        // ---- extensions and structure
        icon("puzzle", Code, &["extension", "add-on", "plugin"], {
            let mut pts = vec![(-8.0, -4.4), (-4.4, -4.4)];
            pts.extend(arc(-1.7, -5.8, 2.8, 150.0, 390.0));
            pts.extend([(1.0, -4.4), (4.6, -4.4), (4.6, -0.8)]);
            pts.extend(arc(6.0, 1.9, 2.8, 240.0, 480.0));
            pts.extend([(4.6, 4.6), (4.6, 8.4), (-8.0, 8.4)]);
            vec![body(soft(&pts, 0.8, true))]
        }),
        icon(
            "schema",
            Code,
            &["schema", "erd", "relations"],
            vec![
                body(rrect(-9.0, -8.6, 8.4, 7.4, 1.6)),
                cut(line(&[(-9.0, -5.6), (-0.6, -5.6)])),
                body(rrect(0.6, 1.2, 8.4, 7.4, 1.6)),
                cut(line(&[(0.6, 4.2), (9.0, 4.2)])),
                bend(&[(-4.8, -1.2), (-4.8, 4.9), (0.6, 4.9)], 1.8),
            ],
        ),
        icon(
            "symbol-class",
            Code,
            &["class", "struct", "type"],
            vec![
                body(rrect(-3.0, -9.0, 6.0, 4.8, 1.4)),
                bend(&[(0.0, -4.2), (0.0, -0.6), (-6.0, -0.6), (-6.0, 3.8)], 1.4),
                line(&[(0.0, -0.6), (6.0, -0.6)]),
                line(&[(6.0, -0.6), (6.0, 3.8)]),
                body(rrect(-9.0, 3.8, 6.0, 4.8, 1.4)),
                body(rrect(3.0, 3.8, 6.0, 4.8, 1.4)),
            ],
        ),
        icon(
            "symbol-method",
            Code,
            &["method", "fn"],
            vec![
                body(soft(
                    &[
                        (0.0, -8.6),
                        (7.5, -4.3),
                        (7.5, 4.3),
                        (0.0, 8.6),
                        (-7.5, 4.3),
                        (-7.5, -4.3),
                    ],
                    1.8,
                    true,
                )),
                of_kind(ring(0.0, 0.0, 2.0), true, Kind::CutDot),
            ],
        ),
        icon(
            "symbol-field",
            Code,
            &["field", "property", "member"],
            vec![
                body(rrect(-3.6, -8.6, 7.2, 17.2, 3.6)),
                cut(line(&[(-1.0, 0.0), (1.0, 0.0)])),
            ],
        ),
        icon(
            "symbol-interface",
            Code,
            &["interface", "trait", "protocol"],
            vec![
                // A lollipop: the interface ring at the end of a short line.
                line(&[(-9.0, 0.0), (1.6, 0.0)]),
                outline(ring(5.4, 0.0, 3.6)),
            ],
        ),
        icon(
            "symbol-enum",
            Code,
            &["enum", "variants"],
            vec![
                outline(rrect(-3.0, -8.6, 11.6, 11.6, 2.4)),
                of_kind(rrect(-8.6, -3.0, 11.6, 11.6, 2.4), true, Kind::Cover),
                cut(line(&[(-5.6, 0.2), (0.0, 0.2)])),
                cut(line(&[(-5.6, 2.8), (0.0, 2.8)])),
                cut(line(&[(-5.6, 5.4), (0.0, 5.4)])),
            ],
        ),
        icon(
            "symbol-constant",
            Code,
            &["constant", "const", "static"],
            vec![
                bend(&[(-4.6, -8.0), (-8.0, -8.0), (-8.0, 8.0), (-4.6, 8.0)], 1.4),
                bend(&[(4.6, -8.0), (8.0, -8.0), (8.0, 8.0), (4.6, 8.0)], 1.4),
                line(&[(-3.2, -3.4), (3.2, -3.4)]),
                line(&[(-3.2, 0.0), (3.2, 0.0)]),
                line(&[(-3.2, 3.4), (3.2, 3.4)]),
            ],
        ),
        // ---- tools
        icon("inspect", Code, &["inspect", "pick element", "devtools"], {
            let mut parts = dashed(&rrect(-8.8, -8.8, 13.4, 13.4, 2.2), 10, 0.5);
            let pts = cursor_shape(0.62, 5.2, 5.4);
            parts.push(clear(pts.clone()));
            parts.push(of_kind(pts, true, Kind::Gap));
            parts.push(body(cursor_shape(0.62, 5.2, 5.4)));
            parts
        }),
        icon(
            "flame-graph",
            Code,
            &["profiler", "flame graph", "performance"],
            vec![
                body(rrect(-9.0, 4.2, 18.0, 2.8, 1.2)),
                body(rrect(-9.0, -1.4, 9.0, 2.8, 1.2)),
                body(rrect(2.6, -1.4, 6.4, 2.8, 1.2)),
                body(rrect(-7.6, -7.0, 4.4, 2.8, 1.2)),
                body(rrect(3.4, -7.0, 4.0, 2.8, 1.2)),
            ],
        ),
        icon(
            "notebook",
            Code,
            &["notebook", "jupyter", "cells", "kernel"],
            vec![
                outline(rrect(-8.4, -9.0, 16.8, 18.0, 2.4)),
                fill(rrect(-5.4, -5.8, 1.6, 4.6, 0.8)),
                outline(rrect(-1.6, -5.8, 6.4, 4.6, 1.2)),
                fill(rrect(-5.4, 1.2, 1.6, 4.6, 0.8)),
                outline(rrect(-1.6, 1.2, 6.4, 4.6, 1.2)),
            ],
        ),
        icon(
            "coverage",
            Code,
            &["coverage", "test coverage", "lines covered"],
            vec![
                outline(rrect(-7.6, -8.6, 15.2, 17.2, 2.4)),
                fill(rrect(-5.2, -6.2, 2.4, 8.4, 1.2)),
                line(&[(-4.0, 3.6), (-4.0, 6.0)]),
                line(&[(-0.6, -4.6), (4.6, -4.6)]),
                line(&[(-0.6, 0.0), (3.6, 0.0)]),
                line(&[(-0.6, 4.6), (4.6, 4.6)]),
            ],
        ),
        icon(
            "lint",
            Code,
            &["lint", "linter", "squiggle", "problems"],
            vec![
                line(&[(-8.6, -5.6), (8.6, -5.6)]),
                line(&[(-8.6, 0.4), (4.6, 0.4)]),
                of_kind(
                    (0..=24)
                        .map(|i| {
                            let t = i as f32 / 24.0;
                            (
                                -8.6 + 13.2 * t,
                                5.4 + 1.3 * (t * std::f32::consts::TAU * 3.0).sin(),
                            )
                        })
                        .collect(),
                    false,
                    Kind::Line,
                ),
            ],
        ),
        // ---- more git
        icon("git-cherry-pick", Code, &["cherry pick", "apply commit"], {
            let (s, c) = 330.0_f32.to_radians().sin_cos();
            vec![
                line(&[(-5.6, -9.0), (-5.6, 9.0)]),
                clear(ring(-5.6, 3.6, 3.2)),
                commit(-5.6, 3.6),
                line(&[(5.6, -9.0), (5.6, 9.0)]),
                clear(ring(5.6, -2.0, 3.2)),
                commit(5.6, -2.0),
                of_kind(arc(0.0, 1.2, 4.6, 200.0, 328.0), false, Kind::Line),
                arrow_head((4.6 * c, 1.2 + 4.6 * s), (-s, c), 2.0),
            ]
        }),
        icon(
            "git-rebase",
            Code,
            &["rebase", "replay", "move branch"],
            vec![
                line(&[(-5.6, -9.0), (-5.6, 9.0)]),
                clear(ring(-5.6, 5.0, 3.2)),
                commit(-5.6, 5.0),
                clear(ring(-5.6, -5.8, 3.2)),
                commit(-5.6, -5.8),
                commit(5.6, 5.0),
                quad((5.6, 2.2), (5.6, -5.8), (-2.4, -5.8), 0.0, 1.0),
                arrow_head((-2.6, -5.8), (-1.0, 0.0), 2.2),
            ],
        ),
        icon(
            "git-squash",
            Code,
            &["squash", "combine commits", "fixup"],
            vec![
                outline(ring(-7.0, -5.6, 1.9)),
                outline(ring(-7.0, 0.0, 1.9)),
                outline(ring(-7.0, 5.6, 1.9)),
                line(&[(-5.2, -4.6), (2.2, -0.8)]),
                line(&[(-5.0, 0.0), (2.0, 0.0)]),
                line(&[(-5.2, 4.6), (2.2, 0.8)]),
                outline(ring(5.6, 0.0, 3.4)),
            ],
        ),
        icon(
            "git-blame",
            Code,
            &["blame", "annotate", "who changed"],
            vec![
                line(&[(-2.0, -6.4), (8.6, -6.4)]),
                outline(ring(-6.0, -1.4, 1.8)),
                of_kind(arc(-6.0, 5.4, 3.8, 200.0, 340.0), false, Kind::Line),
                line(&[(-0.4, 0.4), (8.6, 0.4)]),
                line(&[(-2.0, 7.0), (8.6, 7.0)]),
            ],
        ),
        icon(
            "references",
            Code,
            &["references", "usages", "callers"],
            vec![
                fill(rrect(-9.0, -1.8, 3.6, 3.6, 0.9)),
                line(&[(-5.0, -0.6), (-1.2, -6.0)]),
                line(&[(-5.0, 0.0), (-1.2, 0.0)]),
                line(&[(-5.0, 0.6), (-1.2, 6.0)]),
                line(&[(1.4, -6.0), (8.6, -6.0)]),
                line(&[(1.4, 0.0), (7.0, 0.0)]),
                line(&[(1.4, 6.0), (8.6, 6.0)]),
            ],
        ),
        icon(
            "hammer",
            Code,
            &["build", "compile", "make"],
            placed(
                all_turned(
                    vec![
                        body(rrect(-1.5, -3.0, 3.0, 13.6, 1.5)),
                        body(soft(
                            &[
                                (-6.6, -9.4),
                                (4.6, -9.4),
                                (6.6, -7.4),
                                (6.6, -4.4),
                                (-6.6, -4.4),
                            ],
                            1.4,
                            true,
                        )),
                    ],
                    45.0,
                ),
                1.0,
                -0.6,
                0.4,
            ),
        ),
        icon(
            "folders",
            Code,
            &["folders", "workspace", "multiple folders"],
            vec![
                outline(folder_pts(0.78, 2.0, -2.4)),
                clear(folder_pts(0.78, -1.6, 1.8)),
                of_kind(folder_pts(0.78, -1.6, 1.8), true, Kind::Gap),
                body(folder_pts(0.78, -1.6, 1.8)),
            ],
        ),
    ]
}
