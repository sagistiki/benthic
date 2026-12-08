//! 3D (world 9), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Cubes are the kit's `cube` seen from above a corner: a hexagon with its three near
//! edges meeting at the middle. Primitives show their back edges dashed; sculpt
//! brushes are a ring above a surface line.

use super::{all_turned, arrow_head, arrow_to, clear, dashed, dashed_open, dotted, icon};
use crate::icon::Group::ThreeD;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, line, outline, placed, ring, rrect, soft,
};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

const HEX: [Pt; 6] = [
    (0.0, -8.8),
    (7.8, -4.4),
    (7.8, 4.4),
    (0.0, 8.8),
    (-7.8, 4.4),
    (-7.8, -4.4),
];

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

fn path(points: Vec<Pt>) -> Part {
    of_kind(points, false, Kind::Line)
}

/// The kit's `cube` as an outline: the hexagon and its three near edges.
fn cube_outline() -> Vec<Part> {
    vec![
        outline(soft(&HEX, 1.8, true)),
        bend(&[(-7.4, -4.1), (0.0, 0.1), (7.4, -4.1)], 1.0),
        line(&[(0.0, 0.1), (0.0, 8.4)]),
    ]
}

/// The kit's `cube`, solid in the solid style.
fn cube_body() -> Vec<Part> {
    vec![
        body(soft(&HEX, 1.8, true)),
        cut(bend(&[(-7.4, -4.1), (0.0, 0.1), (7.4, -4.1)], 1.0)),
        cut(line(&[(0.0, 0.1), (0.0, 8.4)])),
    ]
}

/// Points on an ellipse between two angles (degrees, y down).
fn ell(cx: f32, cy: f32, rx: f32, ry: f32, from: f32, to: f32) -> Vec<Pt> {
    let n = ((to - from).abs() / 6.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / n as f32).to_radians();
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// The near (lower) half of an ellipse: the edge you see of a round base.
fn ground_ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Part> {
    vec![path(ell(cx, cy, rx, ry, 0.0, 180.0))]
}

/// A surface line given by `f`, and the brush ring sitting on it at `ring_y`.
fn sculpt(f: impl Fn(f32) -> f32, ring_y: f32) -> Vec<Part> {
    vec![
        path(
            (0..=36)
                .map(|i| {
                    let x = -9.0 + 0.5 * i as f32;
                    (x, f(x))
                })
                .collect(),
        ),
        outline(ring(0.0, ring_y, 4.6)),
    ]
}

/// A small square cap at the end of a gizmo line.
fn cap(x: f32, y: f32) -> Part {
    fill(rrect(x - 1.5, y - 1.5, 3.0, 3.0, 0.7))
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- primitives
        icon("sphere", ThreeD, &["sphere", "ball", "primitive"], {
            let mut parts = vec![outline(ring(0.0, 0.0, 8.6))];
            parts.extend(ground_ellipse(0.0, 0.0, 8.6, 3.0));
            parts
        }),
        icon("cylinder", ThreeD, &["cylinder", "tube", "primitive"], {
            let mut parts = vec![
                outline(ell(0.0, -6.0, 7.4, 2.6, 0.0, 360.0)),
                line(&[(-7.4, -6.0), (-7.4, 6.0)]),
                line(&[(7.4, -6.0), (7.4, 6.0)]),
            ];
            parts.extend(ground_ellipse(0.0, 6.0, 7.4, 2.6));
            parts
        }),
        icon("cone", ThreeD, &["cone", "primitive"], {
            let mut parts = vec![bend(&[(-7.6, 5.6), (0.0, -9.0), (7.6, 5.6)], 1.2)];
            parts.extend(ground_ellipse(0.0, 5.6, 7.6, 2.8));
            parts
        }),
        icon(
            "torus",
            ThreeD,
            &["torus", "donut", "ring", "primitive"],
            vec![
                body(ell(0.0, 0.0, 9.0, 5.6, 0.0, 360.0)),
                of_kind(ell(0.0, -0.6, 3.8, 1.7, 0.0, 360.0), true, Kind::CutBody),
            ],
        ),
        icon(
            "plane",
            ThreeD,
            &["plane", "quad", "ground", "primitive"],
            vec![
                outline(soft(
                    &[(-4.6, -4.6), (9.0, -4.6), (4.6, 4.6), (-9.0, 4.6)],
                    1.2,
                    true,
                )),
                dot(0.0, 0.0, 1.4),
            ],
        ),
        // ---- mesh and select modes
        icon(
            "mesh",
            ThreeD,
            &["mesh", "polygon", "geometry", "triangles"],
            {
                let v = [
                    (0.0, -8.0),
                    (8.4, 7.0),
                    (-8.4, 7.0),
                    (4.2, -0.5),
                    (-4.2, -0.5),
                    (0.0, 7.0),
                ];
                let mut parts = vec![
                    outline(soft(&v[..3], 0.8, true)),
                    outline(soft(&v[3..], 0.6, true)),
                ];
                for (x, y) in v {
                    parts.push(clear(ring(x, y, 2.0)));
                    parts.push(dot(x, y, 1.4));
                }
                parts
            },
        ),
        icon(
            "mesh-vertex",
            ThreeD,
            &["vertex", "point", "select mode"],
            {
                let mut parts = cube_outline();
                parts.push(clear(ring(0.0, 0.1, 3.2)));
                parts.push(dot(0.0, 0.1, 2.4));
                parts
            },
        ),
        icon("mesh-edge", ThreeD, &["edge", "select mode"], {
            let mut parts = cube_outline();
            parts.push(fill(rrect(-1.3, 0.1, 2.6, 8.6, 1.3)));
            parts
        }),
        icon("mesh-face", ThreeD, &["face", "polygon", "select mode"], {
            let mut parts = cube_outline();
            parts.push(fill(soft(
                &[(0.0, 0.1), (7.8, -4.4), (7.8, 4.4), (0.0, 8.8)],
                1.2,
                true,
            )));
            parts
        }),
        // ---- modelling
        icon("extrude", ThreeD, &["extrude", "pull", "push out"], {
            let mut parts = vec![
                outline(soft(
                    &[(-8.6, 8.6), (3.4, 8.6), (8.6, 4.8), (-3.4, 4.8)],
                    0.8,
                    true,
                )),
                line(&[(-8.6, 3.8), (-8.6, 8.6)]),
                line(&[(3.4, 3.8), (3.4, 8.6)]),
                line(&[(8.6, 0.0), (8.6, 4.8)]),
                body(soft(
                    &[(-8.6, 3.8), (3.4, 3.8), (8.6, 0.0), (-3.4, 0.0)],
                    0.8,
                    true,
                )),
            ];
            parts.extend(arrow_to((0.0, -1.6), (0.0, -9.0), 2.6));
            parts
        }),
        icon(
            "inset",
            ThreeD,
            &["inset", "inner face"],
            vec![
                outline(rrect(-8.6, -8.6, 17.2, 17.2, 2.0)),
                outline(rrect(-4.0, -4.0, 8.0, 8.0, 1.0)),
                line(&[(-7.8, -7.8), (-4.2, -4.2)]),
                line(&[(7.8, -7.8), (4.2, -4.2)]),
                line(&[(-7.8, 7.8), (-4.2, 4.2)]),
                line(&[(7.8, 7.8), (4.2, 4.2)]),
            ],
        ),
        icon("bevel", ThreeD, &["bevel", "chamfer", "round edge"], {
            let mut parts = cube_outline();
            parts.push(fill(soft(
                &[(0.0, 0.1), (7.6, -4.2), (5.6, -5.5), (-2.0, -1.2)],
                0.5,
                true,
            )));
            parts
        }),
        icon("loop-cut", ThreeD, &["loop cut", "edge loop", "ring"], {
            // A cube with a new edge loop running round its two near faces.
            let mut parts = cube_outline();
            parts.push(line(&[(-7.8, 0.0), (0.0, 4.4), (7.8, 0.0)]));
            parts
        }),
        icon("knife", ThreeD, &["knife", "cut", "slice"], {
            let k = vec![
                body(rrect(-2.0, -10.0, 4.0, 8.0, 1.8)),
                body(soft(
                    &[(-2.0, -1.0), (2.2, -1.0), (2.2, 3.6), (-1.6, 9.6)],
                    0.9,
                    true,
                )),
            ];
            placed(all_turned(k, 40.0), 1.0, 1.0, -0.6)
        }),
        icon(
            "subdivision",
            ThreeD,
            &["subdivide", "subsurf", "smooth"],
            {
                let mut parts = vec![outline(rrect(-8.0, -8.0, 16.0, 16.0, 1.0))];
                parts.push(body(ring(0.0, 0.0, 6.4)));
                for (x, y) in [(-8.0, -8.0), (8.0, -8.0), (8.0, 8.0), (-8.0, 8.0)] {
                    parts.push(dot(x, y, 1.5));
                }
                parts
            },
        ),
        icon("array", ThreeD, &["array", "repeat", "instances"], {
            let hex = |dx: f32, dy: f32, kind: Kind| {
                let pts: Vec<Pt> = soft(&HEX, 1.8, true)
                    .into_iter()
                    .map(|(x, y)| (x * 0.48 + dx, y * 0.48 + dy))
                    .collect();
                of_kind(pts, true, kind)
            };
            vec![
                hex(4.8, -3.0, Kind::Body),
                hex(0.0, 0.0, Kind::Cover),
                hex(-4.8, 3.0, Kind::Cover),
            ]
        }),
        icon(
            "bone",
            ThreeD,
            &["bone", "armature", "rig", "skeleton"],
            all_turned(
                vec![
                    outline(soft(
                        &[(-5.4, 0.0), (-3.0, -2.6), (5.2, 0.0), (-3.0, 2.6)],
                        0.8,
                        true,
                    )),
                    outline(ring(-7.4, 0.0, 1.7)),
                    outline(ring(7.4, 0.0, 1.7)),
                ],
                -45.0,
            ),
        ),
        // ---- gizmos
        icon(
            "move-3d",
            ThreeD,
            &["move", "translate", "gizmo", "axes"],
            {
                let mut parts = vec![dot(0.0, 1.6, 1.8)];
                parts.extend(arrow_to((0.0, -0.6), (0.0, -9.0), 2.6));
                parts.extend(arrow_to((-1.8, 2.8), (-7.6, 6.6), 2.6));
                parts.extend(arrow_to((1.8, 2.8), (7.6, 6.6), 2.6));
                parts
            },
        ),
        icon("rotate-3d", ThreeD, &["rotate", "gizmo", "orbit axes"], {
            // Three rotation rings: a circle and two tilted ellipses, the gizmo of every 3D app.
            let tilt = |deg: f32| -> Vec<Pt> {
                let (s, c) = deg.to_radians().sin_cos();
                ell(0.0, 0.0, 8.4, 3.2, 0.0, 360.0)
                    .into_iter()
                    .map(|(x, y)| (x * c - y * s, x * s + y * c))
                    .collect()
            };
            vec![
                outline(ring(0.0, 0.0, 8.4)),
                outline(tilt(35.0)),
                outline(tilt(-35.0)),
                dot(0.0, 0.0, 1.5),
            ]
        }),
        icon(
            "scale-3d",
            ThreeD,
            &["scale", "gizmo"],
            vec![
                dot(0.0, 1.6, 1.8),
                line(&[(0.0, 0.0), (0.0, -6.6)]),
                cap(0.0, -7.6),
                line(&[(-1.4, 2.6), (-6.2, 5.8)]),
                cap(-7.0, 6.4),
                line(&[(1.4, 2.6), (6.2, 5.8)]),
                cap(7.0, 6.4),
            ],
        ),
        icon(
            "pivot",
            ThreeD,
            &["pivot", "origin", "median point"],
            vec![
                line(&[(-5.0, -4.0), (-2.4, 0.4)]),
                line(&[(5.0, -4.0), (2.4, 0.4)]),
                outline(ring(0.0, 2.6, 3.4)),
                dot(0.0, 2.6, 1.5),
                outline(ring(-6.4, -6.2, 1.8)),
                outline(ring(6.4, -6.2, 1.8)),
            ],
        ),
        icon("cursor-3d", ThreeD, &["3d cursor", "place point"], {
            let mut parts = dashed(&ell(0.0, 0.0, 5.6, 5.6, 0.0, 360.0), 8, 0.5);
            parts.push(line(&[(-9.4, 0.0), (-6.6, 0.0)]));
            parts.push(line(&[(9.4, 0.0), (6.6, 0.0)]));
            parts.push(line(&[(0.0, -9.4), (0.0, -6.6)]));
            parts.push(line(&[(0.0, 9.4), (0.0, 6.6)]));
            parts
        }),
        icon("orbit", ThreeD, &["orbit", "rotate view", "tumble"], {
            // A ball, and an arrow sweeping round it.
            let r = 8.2;
            let (s, c) = 32.0_f32.to_radians().sin_cos();
            vec![
                outline(ring(0.0, 0.0, 3.6)),
                of_kind(arc(0.0, 0.0, r, 125.0, 390.0), false, Kind::Line),
                arrow_head((r * c, r * s), (-s, c), 2.4),
            ]
        }),
        // ---- views
        icon(
            "view-persp",
            ThreeD,
            &["perspective view", "projection"],
            vec![
                outline(soft(
                    &[(-9.0, 5.8), (9.0, 5.8), (4.4, -5.8), (-4.4, -5.8)],
                    0.9,
                    true,
                )),
                line(&[(-3.0, 5.8), (-1.5, -5.8)]),
                line(&[(3.0, 5.8), (1.5, -5.8)]),
                line(&[(-6.7, 0.0), (6.7, 0.0)]),
            ],
        ),
        icon(
            "view-ortho",
            ThreeD,
            &["orthographic", "ortho", "parallel projection"],
            vec![
                outline(soft(
                    &[(-9.0, 4.8), (4.6, 4.8), (9.0, -4.8), (-4.6, -4.8)],
                    0.9,
                    true,
                )),
                line(&[(-4.5, 4.8), (-0.1, -4.8)]),
                line(&[(0.0, 4.8), (4.4, -4.8)]),
                line(&[(-6.8, 0.0), (6.8, 0.0)]),
            ],
        ),
        icon(
            "frame-selected",
            ThreeD,
            &["frame selected", "focus", "zoom to"],
            {
                let mut parts: Vec<Part> =
                    [(1.0_f32, 1.0_f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
                        .iter()
                        .map(|&(sx, sy)| {
                            bend(
                                &[
                                    (8.4 * sx, 3.0 * sy),
                                    (8.4 * sx, 8.4 * sy),
                                    (3.0 * sx, 8.4 * sy),
                                ],
                                2.2,
                            )
                        })
                        .collect();
                parts.extend(placed(cube_body(), 0.48, 0.0, 0.0));
                parts
            },
        ),
        icon("x-ray", ThreeD, &["x-ray", "transparent", "see-through"], {
            let mut parts = vec![outline(rrect(-3.0, -8.6, 11.6, 11.6, 2.4))];
            parts.extend(dashed(&rrect(-8.6, -3.0, 11.6, 11.6, 2.4), 12, 0.5));
            parts
        }),
        // ---- shading
        icon(
            "shading-wireframe",
            ThreeD,
            &["wireframe", "wire", "shading"],
            {
                let f = [(-8.6, -3.0), (3.0, -3.0), (3.0, 8.6), (-8.6, 8.6)];
                let b = [(-3.0, -8.6), (8.6, -8.6), (8.6, 3.0), (-3.0, 3.0)];
                let mut parts = vec![outline(soft(&f, 0.8, true)), outline(soft(&b, 0.8, true))];
                for i in 0..4 {
                    parts.push(line(&[f[i], b[i]]));
                }
                parts
            },
        ),
        icon(
            "shading-solid",
            ThreeD,
            &["solid", "shading", "flat"],
            vec![
                // A shaded crescent along the lower right: a filled disc with an offset disc cleared.
                fill(ring(0.0, 0.0, 8.6)),
                clear(ring(-2.2, -2.2, 7.6)),
                outline(ring(0.0, 0.0, 8.6)),
            ],
        ),
        icon(
            "shading-rendered",
            ThreeD,
            &["rendered", "shaded", "preview"],
            vec![fill(ring(0.0, 0.0, 8.6)), clear(ring(-3.4, -3.4, 2.2))],
        ),
        icon("material", ThreeD, &["material", "shader", "surface"], {
            // A ball checkered in quarters: two opposite quarters filled.
            let r = 8.6;
            let mut a = vec![(0.0, 0.0)];
            a.extend(arc(0.0, 0.0, r, 180.0, 270.0));
            let mut b = vec![(0.0, 0.0)];
            b.extend(arc(0.0, 0.0, r, 0.0, 90.0));
            vec![
                outline(ring(0.0, 0.0, r)),
                fill(soft(&a, 0.4, true)),
                fill(soft(&b, 0.4, true)),
            ]
        }),
        icon("uv-unwrap", ThreeD, &["uv", "unwrap", "texture map"], {
            let s = 4.2;
            let mut parts = Vec::new();
            for i in 0..4 {
                parts.push(outline(rrect(-8.4 + s * i as f32, -2.1, s, s, 0.6)));
            }
            parts.push(outline(rrect(-4.2, -6.3, s, s, 0.6)));
            parts.push(outline(rrect(-4.2, 2.1, s, s, 0.6)));
            parts
        }),
        // ---- lights and camera
        icon("light-point", ThreeD, &["point light", "omni", "lamp"], {
            let mut parts = vec![dot(0.0, 0.0, 2.6)];
            for i in 0..8 {
                let (s, c) = (i as f32 * 45.0).to_radians().sin_cos();
                parts.push(line(&[(5.2 * c, 5.2 * s), (8.4 * c, 8.4 * s)]));
            }
            parts
        }),
        icon(
            "light-area",
            ThreeD,
            &["area light", "softbox", "rect light"],
            {
                // A flat panel, its light falling straight down in dotted rays.
                let mut parts = vec![fill(rrect(-7.6, -9.0, 15.2, 3.4, 1.2))];
                for x in [-5.0, 0.0, 5.0] {
                    parts.extend(dotted(&[(x, -2.0), (x, 8.4)], 4, 0.85, false));
                }
                parts
            },
        ),
        icon(
            "camera-3d",
            ThreeD,
            &["scene camera", "camera object", "view"],
            vec![
                // A movie camera: body, lens hood, and two film reels on top.
                body(rrect(-9.0, -1.6, 11.6, 9.4, 2.2)),
                body(soft(
                    &[(3.4, 1.4), (9.0, -1.4), (9.0, 7.8), (3.4, 5.0)],
                    1.0,
                    true,
                )),
                outline(ring(-5.6, -5.4, 3.0)),
                outline(ring(0.6, -5.8, 2.6)),
            ],
        ),
        // ---- sculpt and edit
        icon(
            "sculpt",
            ThreeD,
            &["sculpt", "clay", "draw sculpt"],
            sculpt(|x| 4.8 - 5.2 * (-(x / 3.2) * (x / 3.2)).exp(), -0.4),
        ),
        icon(
            "proportional-edit",
            ThreeD,
            &["proportional", "falloff", "soft select"],
            {
                // The selected point, its ring, and the wider dashed ring its pull falls off to.
                let mut parts = vec![dot(0.0, 0.0, 1.8), outline(ring(0.0, 0.0, 4.0))];
                parts.extend(dashed(&ell(0.0, 0.0, 8.4, 8.4, 0.0, 360.0), 12, 0.5));
                parts
            },
        ),
        icon(
            "wrench",
            ThreeD,
            &["modifier", "wrench", "tool", "properties"],
            {
                let w = vec![
                    body(rrect(-1.6, -2.0, 3.2, 12.6, 1.6)),
                    body(ring(0.0, -5.4, 4.2)),
                    clear(rrect(-1.5, -11.0, 3.0, 6.4, 0.8)),
                ];
                placed(all_turned(w, 45.0), 1.0, 0.6, -0.6)
            },
        ),
        icon(
            "mirror-3d",
            ThreeD,
            &["mirror", "symmetrize", "mirror modifier"],
            {
                let left = [(-1.4, -8.8), (-9.0, -4.4), (-9.0, 4.4), (-1.4, 8.8)];
                let mut parts = vec![
                    path(soft(&left, 1.4, false)),
                    line(&[(-8.6, -4.1), (-1.4, 0.1)]),
                ];
                let right: Vec<Pt> = left.iter().map(|&(x, y)| (-x, y)).collect();
                parts.extend(dashed_open(&soft(&right, 1.4, false), 5, 0.5));
                parts.extend(dashed_open(&[(8.6, -4.1), (1.4, 0.1)], 2, 0.5));
                parts.extend(dashed_open(&[(0.0, -9.6), (0.0, 9.6)], 4, 0.5));
                parts
            },
        ),
        icon("solidify", ThreeD, &["solidify", "thickness", "shell"], {
            let top: Vec<Pt> = (0..=24)
                .map(|i| {
                    let x = -8.6 + 17.2 * i as f32 / 24.0;
                    (x, -2.4 - 2.6 * (x * std::f32::consts::PI / 8.6).sin())
                })
                .collect();
            let mut shape = top.clone();
            shape.extend(top.iter().rev().map(|&(x, y)| (x, y + 4.6)));
            vec![body(soft(&shape, 0.8, true))]
        }),
        icon(
            "remesh",
            ThreeD,
            &["remesh", "voxel", "retopology", "even mesh"],
            {
                let mut parts = vec![body(rrect(-8.6, -8.0, 17.2, 16.0, 6.0))];
                for v in [-3.0, 3.0] {
                    parts.push(cut(line(&[(v, -8.0), (v, 8.0)])));
                    parts.push(cut(line(&[(-8.6, v), (8.6, v)])));
                }
                parts
            },
        ),
        icon(
            "normals",
            ThreeD,
            &["normals", "face direction", "flip normals"],
            {
                let mut parts = vec![body(soft(
                    &[(-4.4, 1.6), (9.0, 1.6), (4.4, 7.8), (-9.0, 7.8)],
                    1.0,
                    true,
                ))];
                parts.extend(arrow_to((0.0, 3.0), (0.0, -9.0), 2.6));
                parts.insert(1, clear(rrect(-1.4, 0.2, 2.8, 4.0, 1.0)));
                parts
            },
        ),
        icon(
            "particles",
            ThreeD,
            &["particles", "emitter", "hair", "scatter"],
            {
                let mut parts = vec![body(ell(0.0, 7.0, 5.6, 2.0, 0.0, 360.0))];
                for (x, y) in [
                    (-5.4, -0.8),
                    (-2.4, -4.8),
                    (0.8, -8.4),
                    (3.2, -3.0),
                    (6.4, -6.4),
                ] {
                    parts.push(dot(x, y, 1.3));
                }
                parts
            },
        ),
        icon(
            "physics",
            ThreeD,
            &["physics", "rigid body", "simulation", "collision"],
            {
                let arc_pts: Vec<Pt> = (0..=20)
                    .map(|i| {
                        let t = i as f32 / 20.0;
                        (-3.6 + 8.0 * t, -4.4 + 11.6 * t * t)
                    })
                    .collect();
                let mut parts = vec![dot(-6.0, -6.0, 2.6), line(&[(-9.0, 8.6), (9.0, 8.6)])];
                parts.extend(dashed_open(&arc_pts, 4, 0.5));
                parts.extend(dashed_open(&[(4.4, 7.2), (6.6, 2.6), (8.6, 7.2)], 3, 0.5));
                parts
            },
        ),
        icon(
            "sculpt-grab",
            ThreeD,
            &["grab", "pull", "move brush"],
            sculpt(|x| 7.6 - 11.6 * (-(x / 2.6) * (x / 2.6)).exp(), -2.6),
        ),
        icon(
            "sculpt-smooth",
            ThreeD,
            &["smooth", "relax", "soften"],
            vec![
                bend(
                    &[
                        (-9.0, 1.4),
                        (-7.2, -1.0),
                        (-5.4, 1.4),
                        (-3.6, -1.0),
                        (-1.8, 0.2),
                        (9.0, 0.2),
                    ],
                    0.6,
                ),
                outline(ring(0.0, 0.2, 4.6)),
            ],
        ),
        icon(
            "sculpt-crease",
            ThreeD,
            &["crease", "groove", "cut line"],
            vec![
                bend(
                    &[
                        (-9.0, -0.4),
                        (-2.4, -0.4),
                        (0.0, 4.6),
                        (2.4, -0.4),
                        (9.0, -0.4),
                    ],
                    0.8,
                ),
                outline(ring(0.0, -0.4, 4.6)),
            ],
        ),
    ]
}
