//! Devices and connectivity (world 13), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Screens follow the kit's `monitor`, `laptop` and `smartphone`; small marks on a
//! device are cut into it.

use super::{all_turned, arrow_head, clear, cloud_pts, icon};
use crate::icon::Group::Devices;
use crate::icon::geometry::{
    arc, bend, body, cut, dot, fill, line, outline, placed, ring, rrect, soft,
};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

fn of_kind(points: Vec<Pt>, closed: bool, kind: Kind) -> Part {
    Part {
        points,
        closed,
        kind,
    }
}

fn cut_dot(x: f32, y: f32, r: f32) -> Part {
    of_kind(ring(x, y, r), true, Kind::CutDot)
}

/// The kit's `monitor`, scaled and placed.
fn monitor(k: f32, dx: f32, dy: f32) -> Vec<Part> {
    placed(
        vec![
            body(rrect(-9.2, -8.0, 18.4, 12.4, 2.6)),
            line(&[(0.0, 4.4), (0.0, 8.2)]),
            line(&[(-4.0, 8.2), (4.0, 8.2)]),
        ],
        k,
        dx,
        dy,
    )
}

/// The kit's `battery` body and cap.
fn battery() -> Vec<Part> {
    vec![
        body(rrect(-9.6, -5.0, 16.6, 10.0, 2.8)),
        line(&[(9.4, -1.6), (9.4, 1.6)]),
    ]
}

pub(crate) fn icons() -> Vec<IconDef> {
    vec![
        // ---- device presets
        icon(
            "tablet",
            Devices,
            &["ipad", "device", "frame size"],
            vec![
                body(rrect(-7.2, -9.2, 14.4, 18.4, 2.6)),
                cut_dot(0.0, 6.4, 1.0),
            ],
        ),
        icon(
            "watch",
            Devices,
            &["smartwatch", "wearable", "wrist"],
            vec![
                body(rrect(-3.6, -9.4, 7.2, 4.6, 1.2)),
                body(rrect(-3.6, 4.8, 7.2, 4.6, 1.2)),
                clear(rrect(-6.8, -6.8, 13.6, 13.6, 3.6)),
                body(rrect(-5.6, -5.6, 11.2, 11.2, 3.0)),
                cut(bend(&[(0.0, -2.6), (0.0, 0.0), (2.0, 1.2)], 0.5)),
            ],
        ),
        icon(
            "tv",
            Devices,
            &["television", "screen", "display", "10-foot"],
            vec![
                body(rrect(-9.4, -7.4, 18.8, 12.4, 2.4)),
                line(&[(-4.4, 5.0), (-6.4, 8.6)]),
                line(&[(4.4, 5.0), (6.4, 8.6)]),
            ],
        ),
        icon(
            "keyboard",
            Devices,
            &["shortcuts", "keys", "hotkeys", "typing"],
            {
                let mut parts = vec![body(rrect(-9.6, -6.4, 19.2, 12.8, 2.4))];
                for (y, xs) in [
                    (-3.0, vec![-6.0, -3.0, 0.0, 3.0, 6.0]),
                    (0.2, vec![-4.5, -1.5, 1.5, 4.5]),
                ] {
                    for x in xs {
                        parts.push(cut_dot(x, y, 0.85));
                    }
                }
                parts.push(cut(line(&[(-4.0, 3.4), (4.0, 3.4)])));
                parts
            },
        ),
        icon(
            "mouse",
            Devices,
            &["mouse", "click", "pointer device"],
            vec![
                body(rrect(-5.4, -8.8, 10.8, 17.6, 5.4)),
                cut(line(&[(0.0, -8.8), (0.0, -2.8)])),
            ],
        ),
        icon(
            "trackpad",
            Devices,
            &["touchpad", "gestures", "pinch"],
            vec![
                body(rrect(-9.4, -6.8, 18.8, 13.6, 2.4)),
                cut(line(&[(-9.4, 3.0), (9.4, 3.0)])),
                cut(line(&[(0.0, 3.0), (0.0, 6.8)])),
            ],
        ),
        icon(
            "pen-tablet",
            Devices,
            &["stylus", "wacom", "pressure", "graphics tablet"],
            {
                let pen = vec![
                    body(soft(
                        &[
                            (-1.8, -9.0),
                            (1.8, -9.0),
                            (1.8, 3.2),
                            (0.0, 7.4),
                            (-1.8, 3.2),
                        ],
                        1.0,
                        true,
                    )),
                    cut(line(&[(-1.8, 3.2), (1.8, 3.2)])),
                ];
                let mut parts = vec![outline(soft(
                    &[(-6.0, 4.0), (9.4, 4.0), (6.0, 9.0), (-9.4, 9.0)],
                    1.0,
                    true,
                ))];
                parts.push(clear(ring(0.4, -1.0, 4.6)));
                parts.extend(placed(all_turned(pen, 40.0), 0.86, 1.6, -3.8));
                parts
            },
        ),
        icon(
            "gamepad",
            Devices,
            &["controller", "joystick", "game"],
            vec![
                body(soft(
                    &[
                        (-9.4, 3.4),
                        (-8.4, -4.4),
                        (-5.4, -5.6),
                        (5.4, -5.6),
                        (8.4, -4.4),
                        (9.4, 3.4),
                        (7.6, 6.4),
                        (4.4, 4.2),
                        (-4.4, 4.2),
                        (-7.6, 6.4),
                    ],
                    1.8,
                    true,
                )),
                cut(line(&[(-6.8, -1.0), (-3.2, -1.0)])),
                cut(line(&[(-5.0, -2.8), (-5.0, 0.8)])),
                cut_dot(3.6, -0.2, 1.0),
                cut_dot(6.2, -2.0, 1.0),
            ],
        ),
        icon(
            "webcam",
            Devices,
            &["camera", "video source", "face cam"],
            vec![
                body(ring(0.0, -2.4, 6.4)),
                of_kind(ring(0.0, -2.4, 2.4), true, Kind::CutBody),
                line(&[(0.0, 4.0), (0.0, 7.2)]),
                line(&[(-4.4, 8.4), (4.4, 8.4)]),
            ],
        ),
        icon(
            "headset",
            Devices,
            &["headset", "voice chat", "support"],
            vec![
                of_kind(arc(0.0, 0.0, 8.2, 180.0, 360.0), false, Kind::Line),
                body(rrect(-9.4, -0.2, 4.6, 7.6, 2.0)),
                body(rrect(4.8, -0.2, 4.6, 7.6, 2.0)),
                bend(&[(-7.0, 7.4), (-7.0, 9.0), (-1.4, 9.0)], 1.4),
                dot(-0.4, 9.0, 1.2),
            ],
        ),
        icon(
            "vr-headset",
            Devices,
            &["vr", "virtual reality", "goggles", "xr"],
            vec![
                body(soft(
                    &[
                        (-9.4, -5.0),
                        (9.4, -5.0),
                        (9.4, 4.4),
                        (3.0, 4.4),
                        (1.6, 1.6),
                        (-1.6, 1.6),
                        (-3.0, 4.4),
                        (-9.4, 4.4),
                    ],
                    2.2,
                    true,
                )),
                line(&[(-5.4, -5.0), (-4.0, -8.4)]),
                line(&[(5.4, -5.0), (4.0, -8.4)]),
                line(&[(-4.0, -8.4), (4.0, -8.4)]),
            ],
        ),
        icon(
            "monitors",
            Devices,
            &["multi-monitor", "second screen", "output", "displays"],
            {
                let back: Vec<Pt> = rrect(-9.4, -9.2, 13.4, 9.0, 2.0);
                let mut parts = vec![outline(back)];
                parts.push(clear(rrect(-5.2, -6.0, 15.6, 16.0, 2.6)));
                parts.extend(monitor(0.72, 3.0, 2.4));
                parts
            },
        ),
        icon(
            "projector",
            Devices,
            &["projector", "beamer", "projection"],
            vec![
                // A box with its lens at the front, and the beam widening out of it to the right.
                body(rrect(-9.4, -2.6, 10.4, 8.0, 2.0)),
                of_kind(ring(-2.6, 1.4, 2.2), true, Kind::CutBody),
                line(&[(2.0, -0.8), (9.2, -5.6)]),
                line(&[(2.0, 3.6), (9.2, 8.4)]),
                line(&[(-7.2, 5.4), (-7.2, 7.6)]),
                line(&[(-1.2, 5.4), (-1.2, 7.6)]),
            ],
        ),
        icon(
            "devices",
            Devices,
            &["devices", "sync", "responsive", "multi-device"],
            {
                // A laptop, and a phone standing in front of its right side.
                let mut parts = placed(
                    vec![
                        body(rrect(-7.4, -7.0, 14.8, 10.6, 2.0)),
                        line(&[(-9.4, 6.8), (9.4, 6.8)]),
                    ],
                    0.84,
                    -1.6,
                    -1.2,
                );
                parts.push(clear(rrect(2.0, -2.4, 8.4, 12.4, 2.4)));
                parts.push(body(rrect(3.4, -1.0, 5.8, 10.0, 1.6)));
                parts
            },
        ),
        icon(
            "device-rotate",
            Devices,
            &["rotate", "orientation", "landscape", "portrait"],
            {
                let mut parts = all_turned(vec![body(rrect(-3.4, -6.4, 6.8, 12.8, 1.8))], -30.0)
                    .into_iter()
                    .map(|p| Part {
                        points: p.points.iter().map(|&(x, y)| (x - 1.6, y + 1.6)).collect(),
                        ..p
                    })
                    .collect::<Vec<_>>();
                let r = 8.2;
                let (s, c) = 5.0_f32.to_radians().sin_cos();
                parts.push(of_kind(arc(-0.6, 0.6, r, 280.0, 362.0), false, Kind::Line));
                parts.push(arrow_head((-0.6 + r * c, 0.6 + r * s), (-s, c), 2.2));
                parts
            },
        ),
        icon(
            "printer-3d",
            Devices,
            &["3d print", "resin", "slicer", "fabricate"],
            vec![
                bend(&[(-8.4, 8.8), (-8.4, -8.6), (8.4, -8.6), (8.4, 8.8)], 1.6),
                line(&[(-8.4, -4.6), (8.4, -4.6)]),
                fill(soft(&[(-1.6, -4.6), (1.6, -4.6), (0.0, -1.6)], 0.5, true)),
                body(rrect(-2.8, 1.2, 5.6, 5.0, 1.0)),
                line(&[(-6.4, 6.6), (6.4, 6.6)]),
            ],
        ),
        // ---- storage and ports
        icon(
            "hard-drive",
            Devices,
            &["disk", "drive", "volume", "storage", "ssd"],
            vec![
                body(rrect(-9.4, -4.4, 18.8, 8.8, 2.4)),
                cut(line(&[(0.6, 0.0), (3.6, 0.0)])),
                cut_dot(6.0, 0.0, 1.1),
            ],
        ),
        icon(
            "sd-card",
            Devices,
            &["memory card", "camera card", "import"],
            vec![
                body(soft(
                    &[
                        (-6.6, -9.0),
                        (2.6, -9.0),
                        (6.6, -5.0),
                        (6.6, 9.0),
                        (-6.6, 9.0),
                    ],
                    1.8,
                    true,
                )),
                cut(line(&[(-3.4, -9.0), (-3.4, -5.4)])),
                cut(line(&[(-0.8, -9.0), (-0.8, -5.4)])),
                cut(line(&[(1.8, -9.0), (1.8, -5.4)])),
            ],
        ),
        icon(
            "usb",
            Devices,
            &["usb", "connection", "port"],
            vec![
                // The USB trident: a stem from a round base up to a solid arrowhead, a branch
                // ending in a ring on the left and one ending in a square on the right.
                line(&[(0.0, 6.0), (0.0, -5.6)]),
                fill(soft(&[(-2.6, -5.4), (2.6, -5.4), (0.0, -9.4)], 0.6, true)),
                dot(0.0, 7.6, 1.8),
                bend(&[(0.0, 4.4), (-4.6, 1.6), (-4.6, -1.2)], 1.0),
                outline(ring(-4.6, -2.8, 1.5)),
                bend(&[(0.0, 2.4), (4.6, -0.4), (4.6, -2.6)], 1.0),
                fill(rrect(3.4, -5.2, 2.4, 2.4, 0.5)),
            ],
        ),
        icon(
            "eject",
            Devices,
            &["eject", "unmount", "safely remove"],
            vec![
                body(soft(&[(-7.6, 1.6), (0.0, -8.0), (7.6, 1.6)], 1.6, true)),
                body(rrect(-7.6, 4.4, 15.2, 3.4, 1.2)),
            ],
        ),
        icon("memory", Devices, &["ram", "memory", "usage"], {
            let mut parts = vec![body(rrect(-9.6, -5.2, 19.2, 8.4, 1.6))];
            for x in [-5.8, -1.4, 3.0] {
                parts.push(of_kind(rrect(x, -3.0, 3.0, 4.0, 0.7), true, Kind::CutDot));
            }
            for i in 0..7 {
                let x = -7.2 + 2.4 * i as f32;
                parts.push(line(&[(x, 3.2), (x, 5.8)]));
            }
            parts
        }),
        icon(
            "gpu",
            Devices,
            &["graphics card", "render device", "cuda", "metal"],
            vec![
                line(&[(-9.2, -6.8), (-9.2, 7.6)]),
                line(&[(-9.2, -6.8), (-7.4, -6.8)]),
                body(rrect(-7.4, -5.6, 16.8, 10.8, 2.0)),
                of_kind(ring(1.6, -0.2, 3.4), true, Kind::CutBody),
                cut_dot(1.6, -0.2, 1.0),
                line(&[(-4.0, 5.2), (-4.0, 7.6)]),
                line(&[(-1.6, 5.2), (-1.6, 7.6)]),
            ],
        ),
        // ---- wireless and network
        icon(
            "bluetooth",
            Devices,
            &["bluetooth", "wireless", "pair"],
            vec![bend(
                &[
                    (-4.6, -4.6),
                    (4.6, 4.6),
                    (0.0, 9.0),
                    (0.0, -9.0),
                    (4.6, -4.6),
                    (-4.6, 4.6),
                ],
                0.9,
            )],
        ),
        icon(
            "cast",
            Devices,
            &["cast", "chromecast", "airplay", "mirror"],
            vec![
                bend(
                    &[
                        (-9.0, -1.6),
                        (-9.0, -7.4),
                        (9.0, -7.4),
                        (9.0, 7.4),
                        (2.4, 7.4),
                    ],
                    2.4,
                ),
                of_kind(arc(-9.0, 7.4, 4.4, 270.0, 360.0), false, Kind::Line),
                of_kind(arc(-9.0, 7.4, 8.2, 270.0, 360.0), false, Kind::Line),
                dot(-8.2, 6.6, 1.3),
            ],
        ),
        icon(
            "signal",
            Devices,
            &["signal", "bars", "reception", "connection"],
            vec![
                line(&[(-6.6, 7.8), (-6.6, 4.4)]),
                line(&[(-2.2, 7.8), (-2.2, 0.8)]),
                line(&[(2.2, 7.8), (2.2, -2.8)]),
                line(&[(6.6, 7.8), (6.6, -6.6)]),
            ],
        ),
        icon(
            "signal-low",
            Devices,
            &["weak signal", "poor connection"],
            {
                // The first bar drawn, the others only as evenly spaced dots.
                let mut parts = vec![line(&[(-6.6, 7.8), (-6.6, 4.4)])];
                for (x, top) in [(-2.2, 0.8), (2.2, -2.8), (6.6, -6.6)] {
                    let mut y = 7.8;
                    while y >= top - 0.01 {
                        parts.push(dot(x, y, 0.75));
                        y -= 2.4;
                    }
                }
                parts
            },
        ),
        icon(
            "network",
            Devices,
            &["network", "lan", "ethernet", "nodes"],
            vec![
                body(rrect(-3.0, -9.0, 6.0, 5.0, 1.4)),
                line(&[(0.0, -4.0), (0.0, 0.0)]),
                line(&[(-6.0, 0.0), (6.0, 0.0)]),
                line(&[(-6.0, 0.0), (-6.0, 4.0)]),
                line(&[(6.0, 0.0), (6.0, 4.0)]),
                body(rrect(-9.0, 4.0, 6.0, 5.0, 1.4)),
                body(rrect(3.0, 4.0, 6.0, 5.0, 1.4)),
            ],
        ),
        icon(
            "cloud-check",
            Devices,
            &["synced", "saved", "uploaded"],
            vec![
                body(cloud_pts()),
                cut(bend(&[(-3.0, 2.6), (-0.8, 4.8), (3.4, 0.4)], 0.9)),
            ],
        ),
        icon(
            "cloud-sync",
            Devices,
            &["syncing", "uploading", "in progress"],
            {
                let r = 3.0;
                let (s1, c1) = 345.0_f32.to_radians().sin_cos();
                let (s2, c2) = 165.0_f32.to_radians().sin_cos();
                let (cx, cy) = (0.2, 2.6);
                vec![
                    body(cloud_pts()),
                    cut(of_kind(arc(cx, cy, r, 200.0, 340.0), false, Kind::Line)),
                    cut(arrow_head((cx + r * c1, cy + r * s1), (-s1, c1), 1.6)),
                    cut(of_kind(arc(cx, cy, r, 20.0, 160.0), false, Kind::Line)),
                    cut(arrow_head((cx + r * c2, cy + r * s2), (-s2, c2), 1.6)),
                ]
            },
        ),
        // ---- power
        icon("battery-low", Devices, &["battery low", "charge"], {
            let mut parts = battery();
            parts.push(of_kind(
                rrect(-6.8, -2.3, 2.6, 4.6, 1.0),
                true,
                Kind::CutDot,
            ));
            parts
        }),
        icon(
            "battery-charging",
            Devices,
            &["charging", "power", "plugged in"],
            {
                // The battery with the kit's `bolt`, small, cut into it.
                let mut parts = battery();
                let raw: Vec<Pt> = [
                    (1.6, -9.0),
                    (-6.2, 1.6),
                    (-0.4, 1.6),
                    (-1.6, 9.0),
                    (6.2, -1.6),
                    (0.4, -1.6),
                ]
                .iter()
                .map(|&(x, y)| (x * 0.46 - 1.4, y * 0.42))
                .collect();
                parts.push(of_kind(soft(&raw, 0.95, true), true, Kind::CutDot));
                parts
            },
        ),
    ]
}
