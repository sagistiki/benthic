//! Audio and music production (world 8), drawn from its rows of `docs/icons/catalogue.md`.
//!
//! Waveforms are the kit's `waveform` bars; lanes and clips follow the Video world's
//! blocks; curves (EQ, envelopes) are single strokes like the kit's `sine`.

use super::text::glyph;
use super::{arrow_head, arrow_to, clear, icon};
use crate::icon::Group::Audio;
use crate::icon::geometry::{arc, bend, body, cut, dot, fill, line, outline, ring, rrect, soft};
use crate::icon::{IconDef, Kind, Part};

type Pt = (f32, f32);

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

/// A curve along x from `x0` to `x1`, its height given by `f`.
fn curve(x0: f32, x1: f32, f: impl Fn(f32) -> f32) -> Part {
    path(
        (0..=36)
            .map(|i| {
                let x = x0 + (x1 - x0) * i as f32 / 36.0;
                (x, f(x))
            })
            .collect(),
    )
}

/// The kit's `waveform`: vertical bars of the given half-heights, centred on `cy`.
fn bars(xs: &[f32], halves: &[f32], cy: f32, kind: Kind) -> Vec<Part> {
    xs.iter()
        .zip(halves)
        .map(|(&x, &h)| of_kind(vec![(x, cy - h), (x, cy + h)], false, kind))
        .collect()
}

/// A small rectangle cut into a body (a note block, a key).
fn cut_block(x: f32, y: f32, w: f32, h: f32) -> Part {
    of_kind(rrect(x, y, w, h, (h / 2.6).min(0.8)), true, Kind::CutDot)
}

/// A note: a tilted oval head and a stem rising from its right side.
fn note(cx: f32, cy: f32, stem: f32) -> Vec<Part> {
    let (s, c) = (-20.0_f32).to_radians().sin_cos();
    let head: Vec<Pt> = (0..40)
        .map(|i| {
            let t = i as f32 / 40.0 * std::f32::consts::TAU;
            let (x, y) = (2.8 * t.cos(), 2.1 * t.sin());
            (cx + x * c - y * s, cy + x * s + y * c)
        })
        .collect();
    vec![
        body(head),
        line(&[(cx + 2.4, cy - 0.6), (cx + 2.4, cy - stem)]),
    ]
}

/// A rack unit: a box with a screw at each end.
fn rack_unit(y: f32, h: f32) -> Vec<Part> {
    vec![
        body(rrect(-9.4, y, 18.8, h, 1.6)),
        of_kind(ring(-7.4, y + h / 2.0, 0.8), true, Kind::CutDot),
        of_kind(ring(7.4, y + h / 2.0, 0.8), true, Kind::CutDot),
    ]
}

pub(crate) fn icons() -> Vec<IconDef> {
    let wave_x = [-6.0, -3.0, 0.0, 3.0, 6.0];
    vec![
        // ---- tracks
        icon(
            "track-mute",
            Audio,
            &["mute", "m"],
            glyph('M', -6.4, -7.4, 12.8, 14.8),
        ),
        icon(
            "track-solo",
            Audio,
            &["solo", "s"],
            glyph('S', -5.6, -7.6, 11.2, 15.2),
        ),
        icon("track-audio", Audio, &["audio track", "lane"], {
            let mut parts = vec![body(rrect(-9.4, -4.8, 18.8, 9.6, 2.2))];
            parts.extend(bars(&wave_x, &[0.8, 2.0, 2.8, 1.6, 0.8], 0.0, Kind::Cut));
            parts
        }),
        icon(
            "track-midi",
            Audio,
            &["midi track", "instrument track"],
            vec![
                body(rrect(-9.4, -4.8, 18.8, 9.6, 2.2)),
                cut_block(-6.6, -2.4, 3.4, 1.8),
                cut_block(-2.2, 0.8, 3.4, 1.8),
                cut_block(2.6, -1.0, 4.0, 1.8),
            ],
        ),
        icon("loop-region", Audio, &["loop", "cycle", "region"], {
            let (s, c) = 200.0_f32.to_radians().sin_cos();
            vec![
                body(rrect(-8.6, 3.4, 17.2, 4.4, 1.6)),
                of_kind(arc(0.0, 3.2, 7.4, 340.0, 200.0), false, Kind::Line),
                arrow_head((7.4 * c, 3.2 + 7.4 * s), (s, -c), 2.6),
            ]
        }),
        icon("midi", Audio, &["midi", "din", "controller"], {
            let mut parts = vec![body(ring(0.0, 0.0, 8.6))];
            for deg in [0.0_f32, 45.0, 90.0, 135.0, 180.0] {
                let (s, c) = deg.to_radians().sin_cos();
                parts.push(of_kind(
                    ring(4.8 * c, 4.8 * s - 0.6, 1.05),
                    true,
                    Kind::CutDot,
                ));
            }
            parts.push(cut_block(-1.2, -8.6, 2.4, 2.8));
            parts
        }),
        // ---- editing notes
        icon(
            "piano-roll",
            Audio,
            &["piano roll", "midi editor", "notes"],
            vec![
                body(rrect(-9.0, -8.6, 5.6, 17.2, 1.6)),
                cut(line(&[(-9.0, -4.3), (-3.4, -4.3)])),
                cut(line(&[(-9.0, 0.0), (-3.4, 0.0)])),
                cut(line(&[(-9.0, 4.3), (-3.4, 4.3)])),
                body(rrect(-1.4, -7.2, 5.2, 2.8, 1.1)),
                body(rrect(2.2, -1.4, 6.8, 2.8, 1.1)),
                body(rrect(-1.4, 4.4, 4.4, 2.8, 1.1)),
            ],
        ),
        icon("quantize", Audio, &["quantize", "snap to grid"], {
            // A ruler of grid ticks below, each note block's start sitting on a tick.
            let mut parts = vec![line(&[(-9.0, 8.6), (9.0, 8.6)])];
            for (x, y) in [(-7.4, -7.6), (-1.4, -3.0), (4.6, 1.6)] {
                parts.push(line(&[(x, 8.6), (x, 5.8)]));
                parts.push(body(rrect(x, y, 4.4, 3.2, 1.2)));
            }
            parts
        }),
        icon("velocity", Audio, &["velocity", "dynamics"], {
            let mut parts = Vec::new();
            for (x, top) in [(-6.6, 0.4), (-2.2, -5.6), (2.2, -2.0), (6.6, 3.2)] {
                parts.push(line(&[(x, 8.6), (x, top + 1.8)]));
                parts.push(outline(ring(x, top, 1.8)));
            }
            parts
        }),
        icon(
            "drum-pads",
            Audio,
            &["pads", "drum rack", "sampler pads"],
            {
                let mut parts = Vec::new();
                for (j, y) in [-8.6, -1.9, 4.8].into_iter().enumerate() {
                    for (i, x) in [-8.6, -1.9, 4.8].into_iter().enumerate() {
                        let r = rrect(x, y, 3.8, 3.8, 1.2);
                        parts.push(if (i, j) == (1, 0) || (i, j) == (2, 2) {
                            fill(r)
                        } else {
                            outline(r)
                        });
                    }
                }
                parts
            },
        ),
        icon(
            "step-sequencer",
            Audio,
            &["step sequencer", "steps", "pattern"],
            {
                // Six steps in a row: on steps are raised strokes, off steps dots; a tick above the playing step.
                let mut parts = vec![fill(soft(
                    &[(-6.4, -8.6), (-2.4, -8.6), (-4.4, -6.0)],
                    0.5,
                    true,
                ))];
                let on = [0, 1, 3, 5];
                for i in 0..6 {
                    let x = -7.6 + 3.04 * i as f32;
                    if on.contains(&i) {
                        parts.push(line(&[(x, -3.0), (x, 5.4)]));
                    } else {
                        parts.push(dot(x, 5.4, 1.0));
                    }
                }
                parts
            },
        ),
        icon("arpeggiator", Audio, &["arpeggiator", "arp"], {
            let mut parts = vec![
                fill(rrect(-9.0, 4.6, 4.0, 2.4, 1.0)),
                fill(rrect(-5.6, 1.2, 4.0, 2.4, 1.0)),
                fill(rrect(-2.2, -2.2, 4.0, 2.4, 1.0)),
                fill(rrect(1.2, -5.6, 4.0, 2.4, 1.0)),
            ];
            parts.extend(arrow_to((7.6, 8.0), (7.6, -8.6), 2.6));
            parts
        }),
        // ---- devices and routing
        icon(
            "plugin",
            Audio,
            &["plugin", "device", "vst", "au", "insert"],
            {
                let mut parts = rack_unit(-4.6, 9.2);
                parts.push(of_kind(ring(-1.6, 0.0, 2.0), true, Kind::CutBody));
                parts.push(of_kind(ring(3.6, 0.0, 2.0), true, Kind::CutBody));
                parts
            },
        ),
        icon("plugin-rack", Audio, &["rack", "chain", "container"], {
            let mut parts = rack_unit(-9.0, 5.0);
            parts.extend(rack_unit(-2.5, 5.0));
            parts.extend(rack_unit(4.0, 5.0));
            parts
        }),
        icon(
            "mix-bus",
            Audio,
            &["bus", "group", "submix", "sum"],
            vec![
                bend(&[(-9.0, -6.4), (-5.4, -6.4), (-0.6, -1.0)], 2.4),
                line(&[(-9.0, 0.0), (-0.6, 0.0)]),
                bend(&[(-9.0, 6.4), (-5.4, 6.4), (-0.6, 1.0)], 2.4),
                body(rrect(0.0, -1.8, 9.0, 3.6, 1.8)),
            ],
        ),
        icon("aux-send", Audio, &["send", "aux", "return"], {
            let mut parts = vec![
                line(&[(-9.0, -4.6), (9.0, -4.6)]),
                clear(ring(-3.4, -4.6, 3.0)),
                outline(ring(-3.4, -4.6, 2.2)),
            ];
            parts.extend(arrow_to((-1.6, -2.6), (6.4, 5.4), 2.8));
            parts
        }),
        icon(
            "sidechain",
            Audio,
            &["sidechain", "key input", "ducking"],
            {
                // The signal line through a device, and a key input turning down into its top.
                let mut parts = vec![
                    line(&[(-9.0, 4.0), (-4.6, 4.0)]),
                    body(rrect(-4.6, -0.4, 9.2, 8.8, 2.2)),
                    cut(line(&[(-4.6, 4.0), (4.6, 4.0)])),
                    line(&[(4.6, 4.0), (9.0, 4.0)]),
                    bend(&[(-8.6, -7.6), (0.0, -7.6), (0.0, -3.2)], 2.2),
                ];
                parts.push(arrow_head((0.0, -2.8), (0.0, 1.0), 2.2));
                parts
            },
        ),
        // ---- time
        icon("tempo", Audio, &["tempo", "bpm"], {
            let mut parts = note(-5.0, 4.6, 12.6);
            parts.push(line(&[(2.0, -1.2), (8.6, -1.2)]));
            parts.push(line(&[(2.0, 2.6), (8.6, 2.6)]));
            parts
        }),
        icon(
            "tap-tempo",
            Audio,
            &["tap", "tap tempo"],
            vec![
                // A pad being tapped: impact lines above it.
                body(rrect(-6.4, 1.0, 12.8, 7.6, 2.6)),
                line(&[(0.0, -3.0), (0.0, -7.6)]),
                line(&[(-4.4, -2.6), (-7.2, -6.0)]),
                line(&[(4.4, -2.6), (7.2, -6.0)]),
            ],
        ),
        icon(
            "automation",
            Audio,
            &["automation", "envelope", "breakpoints"],
            {
                let pts = [(-7.6, 6.0), (-3.0, -3.6), (3.0, -3.6), (7.6, 6.0)];
                let mut parts = vec![path(pts.to_vec())];
                for (x, y) in pts {
                    parts.push(clear(ring(x, y, 2.6)));
                    parts.push(outline(ring(x, y, 1.8)));
                }
                parts
            },
        ),
        icon(
            "adsr",
            Audio,
            &["adsr", "envelope", "attack", "release"],
            vec![bend(
                &[
                    (-9.0, 7.0),
                    (-5.4, -7.0),
                    (-1.6, -0.8),
                    (4.4, -0.8),
                    (9.0, 7.0),
                ],
                1.0,
            )],
        ),
        // ---- waves and filters
        icon(
            "wave-square",
            Audio,
            &["square wave", "pulse", "oscillator"],
            vec![bend(
                &[
                    (-9.0, -4.4),
                    (-4.5, -4.4),
                    (-4.5, 4.4),
                    (0.0, 4.4),
                    (0.0, -4.4),
                    (4.5, -4.4),
                    (4.5, 4.4),
                    (9.0, 4.4),
                ],
                1.0,
            )],
        ),
        icon(
            "wave-saw",
            Audio,
            &["saw", "sawtooth", "oscillator"],
            vec![bend(
                &[
                    (-9.0, 4.4),
                    (0.0, -4.4),
                    (0.0, 4.4),
                    (9.0, -4.4),
                    (9.0, 4.4),
                ],
                0.9,
            )],
        ),
        icon(
            "wave-triangle",
            Audio,
            &["triangle wave", "oscillator"],
            vec![bend(
                &[
                    (-9.0, 4.4),
                    (-4.5, -4.4),
                    (0.0, 4.4),
                    (4.5, -4.4),
                    (9.0, 4.4),
                ],
                1.2,
            )],
        ),
        icon(
            "eq-low-cut",
            Audio,
            &["low cut", "high-pass", "hpf"],
            vec![bend(&[(-7.6, 7.6), (-3.4, -1.6), (9.0, -1.6)], 3.0)],
        ),
        icon(
            "eq-high-cut",
            Audio,
            &["high cut", "low-pass", "lpf"],
            vec![bend(&[(-9.0, -1.6), (3.4, -1.6), (7.6, 7.6)], 3.0)],
        ),
        icon(
            "eq-low-shelf",
            Audio,
            &["low shelf", "bass"],
            vec![bend(
                &[(-9.0, -3.6), (-2.6, -3.6), (2.6, 3.6), (9.0, 3.6)],
                2.8,
            )],
        ),
        icon(
            "eq-high-shelf",
            Audio,
            &["high shelf", "treble"],
            vec![bend(
                &[(-9.0, 3.6), (-2.6, 3.6), (2.6, -3.6), (9.0, -3.6)],
                2.8,
            )],
        ),
        icon(
            "eq-bell",
            Audio,
            &["bell", "peak", "parametric"],
            vec![curve(-9.0, 9.0, |x| {
                3.6 - 9.0 * (-(x / 3.0) * (x / 3.0)).exp()
            })],
        ),
        icon(
            "compressor",
            Audio,
            &["compressor", "dynamics", "ratio"],
            vec![
                bend(&[(-8.6, -8.6), (-8.6, 8.6), (8.6, 8.6)], 1.4),
                bend(&[(-8.6, 8.6), (-0.6, 0.6), (8.6, -3.0)], 1.6),
                dot(-0.6, 0.6, 1.5),
            ],
        ),
        // ---- metering and space
        icon(
            "level-meter",
            Audio,
            &["meter", "peak", "vu", "level"],
            vec![
                body(rrect(-5.0, -1.4, 4.0, 10.0, 1.2)),
                cut(line(&[(-5.0, 1.9), (-1.0, 1.9)])),
                cut(line(&[(-5.0, 5.2), (-1.0, 5.2)])),
                body(rrect(1.0, -8.6, 4.0, 17.2, 1.2)),
                cut(line(&[(1.0, -4.9), (5.0, -4.9)])),
                cut(line(&[(1.0, -1.2), (5.0, -1.2)])),
                cut(line(&[(1.0, 2.5), (5.0, 2.5)])),
                cut(line(&[(1.0, 5.2), (5.0, 5.2)])),
            ],
        ),
        icon("panner", Audio, &["pan", "balance", "left right"], {
            let (s, c) = 215.0_f32.to_radians().sin_cos();
            vec![
                of_kind(arc(0.0, 5.0, 7.8, 180.0, 360.0), false, Kind::Line),
                line(&[(0.0, -5.2), (0.0, -8.4)]),
                clear(ring(7.8 * c, 5.0 + 7.8 * s, 2.8)),
                dot(7.8 * c, 5.0 + 7.8 * s, 2.0),
            ]
        }),
        icon(
            "stereo",
            Audio,
            &["stereo", "width", "mono"],
            vec![outline(ring(-3.6, 0.0, 5.6)), outline(ring(3.6, 0.0, 5.6))],
        ),
        icon(
            "bounce",
            Audio,
            &["bounce", "render audio", "consolidate"],
            {
                let mut parts = bars(
                    &[-4.0, -1.3, 1.3, 4.0],
                    &[0.8, 1.8, 1.4, 0.6],
                    -7.4,
                    Kind::Line,
                );
                parts.extend(arrow_to((0.0, -3.8), (0.0, 1.8), 2.2));
                parts.push(body(rrect(-9.0, 3.6, 18.0, 5.2, 1.8)));
                parts
            },
        ),
        icon("time-stretch", Audio, &["warp", "flex", "time stretch"], {
            let mut parts = bars(
                &[-3.0, -1.0, 1.0, 3.0],
                &[1.6, 3.4, 2.6, 1.2],
                1.6,
                Kind::Line,
            );
            parts.push(fill(soft(
                &[(-2.2, -8.6), (2.2, -8.6), (0.0, -5.4)],
                0.6,
                true,
            )));
            parts.extend(arrow_to((-5.4, 1.6), (-9.0, 1.6), 2.2));
            parts.extend(arrow_to((5.4, 1.6), (9.0, 1.6), 2.2));
            parts
        }),
        // ---- instruments
        icon("tuner", Audio, &["tuner", "tuning", "pitch"], {
            let mut fork = vec![(-3.2, -9.0), (-3.2, -2.4)];
            fork.extend(arc(0.0, -2.4, 3.2, 180.0, 0.0).into_iter().skip(1));
            fork.push((3.2, -9.0));
            vec![path(fork), line(&[(0.0, 0.8), (0.0, 9.0)])]
        }),
        icon(
            "drum",
            Audio,
            &["drums", "kit", "percussion"],
            vec![
                body(rrect(-8.0, -1.0, 16.0, 9.4, 2.0)),
                cut(line(&[(-8.0, 2.0), (8.0, 2.0)])),
                cut(line(&[(-4.0, 2.0), (-4.0, 8.4)])),
                cut(line(&[(0.0, 2.0), (0.0, 8.4)])),
                cut(line(&[(4.0, 2.0), (4.0, 8.4)])),
                line(&[(-7.6, -9.0), (2.6, -3.6)]),
                line(&[(7.6, -9.0), (-2.6, -3.6)]),
            ],
        ),
        icon(
            "guitar",
            Audio,
            &["guitar", "amp", "strings"],
            vec![
                body(soft(
                    &[
                        (-9.0, 5.2),
                        (-7.6, 1.4),
                        (-4.8, 0.6),
                        (-2.6, -1.8),
                        (0.4, -1.2),
                        (1.0, 1.6),
                        (-0.6, 3.2),
                        (0.2, 6.4),
                        (-2.6, 8.8),
                        (-6.4, 8.8),
                    ],
                    1.6,
                    true,
                )),
                cut(line(&[(-5.6, 3.0), (-3.0, 5.6)])),
                line(&[(-0.6, 0.0), (6.6, -7.2)]),
                body(soft(
                    &[(5.4, -7.6), (7.6, -9.6), (9.6, -7.6), (7.6, -5.4)],
                    0.9,
                    true,
                )),
            ],
        ),
        // ---- clips
        icon(
            "fade-in",
            Audio,
            &["fade in"],
            vec![
                body(rrect(-9.0, -6.0, 18.0, 12.0, 2.2)),
                cut(line(&[(-9.0, 6.0), (-2.6, -6.0)])),
            ],
        ),
        icon(
            "fade-out",
            Audio,
            &["fade out"],
            vec![
                body(rrect(-9.0, -6.0, 18.0, 12.0, 2.2)),
                cut(line(&[(9.0, 6.0), (2.6, -6.0)])),
            ],
        ),
        icon(
            "crossfade",
            Audio,
            &["crossfade", "overlap"],
            vec![
                outline(rrect(-9.0, -6.6, 12.0, 8.4, 2.0)),
                outline(rrect(-3.0, -1.8, 12.0, 8.4, 2.0)),
                line(&[(-3.0, 1.8), (3.0, -1.8)]),
                line(&[(-3.0, -1.8), (3.0, 1.8)]),
            ],
        ),
        icon(
            "input-monitor",
            Audio,
            &["monitor", "input monitoring", "hear input"],
            {
                let mut parts = vec![body(soft(
                    &[
                        (-2.4, -2.8),
                        (0.6, -2.8),
                        (6.0, -7.6),
                        (6.0, 7.6),
                        (0.6, 2.8),
                        (-2.4, 2.8),
                    ],
                    1.0,
                    true,
                ))];
                parts.extend(arrow_to((-9.4, 0.0), (-4.2, 0.0), 2.4));
                parts
            },
        ),
        icon(
            "audio-to-midi",
            Audio,
            &["audio to midi", "convert", "extract notes"],
            {
                let mut parts = bars(&[-8.4, -6.6, -4.8], &[1.6, 3.4, 2.2], 0.0, Kind::Line);
                parts.extend(arrow_to((-2.6, 0.0), (1.8, 0.0), 2.2));
                parts.push(fill(rrect(4.0, -5.4, 4.6, 2.2, 1.0)));
                parts.push(fill(rrect(5.0, -1.1, 4.0, 2.2, 1.0)));
                parts.push(fill(rrect(4.0, 3.2, 4.6, 2.2, 1.0)));
                parts
            },
        ),
        icon(
            "groove",
            Audio,
            &["groove", "swing", "shuffle", "feel"],
            vec![
                line(&[(-7.4, -7.6), (-7.4, -1.6)]),
                line(&[(-4.6, -7.6), (-4.6, -1.6)]),
                line(&[(1.4, -7.6), (1.4, -1.6)]),
                line(&[(4.2, -7.6), (4.2, -1.6)]),
                curve(-9.0, 9.0, |x| {
                    4.6 + 1.4 * (x * std::f32::consts::PI / 6.0).sin()
                }),
            ],
        ),
        icon(
            "sampler",
            Audio,
            &["sampler", "simpler", "sample", "instrument"],
            {
                let mut parts = vec![body(rrect(-9.0, -8.6, 18.0, 10.6, 2.0))];
                parts.extend(bars(&wave_x, &[0.8, 2.4, 3.0, 1.6, 0.8], -3.3, Kind::Cut));
                parts.push(body(rrect(-9.0, 3.8, 18.0, 5.2, 1.4)));
                for x in [-4.5, 0.0, 4.5] {
                    parts.push(cut(line(&[(x, 3.8), (x, 9.0)])));
                }
                parts
            },
        ),
        icon("transpose", Audio, &["transpose", "pitch", "semitones"], {
            let mut parts = note(-4.2, 5.0, 13.4);
            parts.extend(arrow_to((5.6, -1.6), (5.6, -8.6), 2.4));
            parts.extend(arrow_to((5.6, 1.6), (5.6, 8.6), 2.4));
            parts
        }),
        // ---- effects
        icon("reverb", Audio, &["reverb", "room", "hall", "space"], {
            let mut pts = vec![(-8.0, 8.0), (-8.0, -6.6)];
            pts.extend((1..=8).map(|i| {
                let t = i as f32 / 8.0;
                (-8.0 + 17.0 * t, 8.0 - 14.6 * (-2.2 * t).exp())
            }));
            pts.push((9.0, 8.0));
            vec![fill(soft(&pts, 1.0, true))]
        }),
        icon(
            "delay",
            Audio,
            &["delay", "echo", "repeats"],
            vec![
                dot(-6.4, 0.0, 3.0),
                outline(ring(-0.6, 0.0, 2.4)),
                outline(ring(4.2, 0.0, 1.8)),
                outline(ring(7.9, 0.0, 1.1)),
            ],
        ),
        icon(
            "distortion",
            Audio,
            &["distortion", "drive", "saturation", "overdrive"],
            {
                // A smooth wave on the left that turns into a hard zigzag on the right.
                let mut smooth: Vec<Pt> = (0..=12)
                    .map(|i| {
                        let x = -9.0 + 0.75 * i as f32;
                        (x, 4.4 * (x * std::f32::consts::PI / 9.0).sin())
                    })
                    .collect();
                smooth.push((0.0, 0.0));
                vec![
                    path(smooth),
                    bend(
                        &[(0.0, 0.0), (2.2, -4.4), (4.6, 4.4), (7.0, -4.4), (9.0, 0.4)],
                        1.1,
                    ),
                ]
            },
        ),
        icon("lfo", Audio, &["lfo", "modulation", "modulator"], {
            let mut parts = vec![curve(-9.0, -1.4, |x| {
                -5.6 - 2.4 * ((x + 9.0) * std::f32::consts::PI / 3.8).sin()
            })];
            parts.extend(arrow_to((-3.0, -1.4), (0.6, 2.2), 2.0));
            parts.push(outline(ring(5.0, 5.0, 3.8)));
            parts.push(line(&[(5.0, 5.0), (6.8, 3.2)]));
            parts
        }),
        icon("limiter", Audio, &["limiter", "ceiling", "maximizer"], {
            let mut parts = vec![fill(rrect(-9.0, -6.4, 18.0, 2.2, 1.1))];
            parts.extend(arrow_to((0.0, -9.6), (0.0, -6.6), 1.6).into_iter().skip(1));
            parts.extend(bars(
                &[-7.2, -4.3, -1.4, 1.4, 4.3, 7.2],
                &[3.8; 6],
                3.8,
                Kind::Line,
            ));
            parts
        }),
        icon("chord", Audio, &["chord", "harmony", "triad"], {
            let mut parts = Vec::new();
            for y in [7.2, 2.4, -2.4] {
                let head: Vec<Pt> = (0..40)
                    .map(|i| {
                        let t = i as f32 / 40.0 * std::f32::consts::TAU;
                        (-2.0 + 2.8 * t.cos(), y + 1.5 * t.sin())
                    })
                    .collect();
                parts.push(body(head));
            }
            parts.push(line(&[(0.8, 7.2), (0.8, -9.0)]));
            parts
        }),
        icon(
            "takes",
            Audio,
            &["takes", "comping", "take folder", "lanes"],
            vec![
                outline(rrect(-9.0, -8.0, 18.0, 4.0, 1.6)),
                fill(rrect(-9.0, -8.0, 6.4, 4.0, 1.6)),
                outline(rrect(-9.0, -2.0, 18.0, 4.0, 1.6)),
                fill(rrect(-2.6, -2.0, 5.6, 4.0, 1.0)),
                outline(rrect(-9.0, 4.0, 18.0, 4.0, 1.6)),
                fill(rrect(3.0, 4.0, 6.0, 4.0, 1.6)),
            ],
        ),
        icon(
            "punch-in",
            Audio,
            &["punch in", "punch out", "autopunch"],
            vec![
                bend(&[(-6.2, -7.6), (-8.6, -7.6), (-8.6, 7.6), (-6.2, 7.6)], 1.2),
                bend(&[(6.2, -7.6), (8.6, -7.6), (8.6, 7.6), (6.2, 7.6)], 1.2),
                dot(0.0, 0.0, 3.6),
            ],
        ),
        icon(
            "capture-midi",
            Audio,
            &["capture", "retrospective record", "recall"],
            {
                let mut parts = vec![
                    outline(rrect(-9.0, -6.6, 11.8, 13.2, 2.2)),
                    fill(rrect(-6.6, -3.6, 4.6, 2.0, 0.9)),
                    fill(rrect(-4.2, 1.4, 4.6, 2.0, 0.9)),
                ];
                parts.extend(arrow_to((9.4, 0.0), (5.0, 0.0), 2.4));
                parts
            },
        ),
        icon(
            "clip-launcher",
            Audio,
            &["session", "clip launcher", "scenes", "slots"],
            vec![
                fill(rrect(-9.0, -7.4, 5.6, 6.2, 1.6)),
                outline(rrect(-1.8, -7.4, 5.6, 6.2, 1.6)),
                outline(rrect(-9.0, 1.2, 5.6, 6.2, 1.6)),
                outline(rrect(-1.8, 1.2, 5.6, 6.2, 1.6)),
                fill(soft(&[(5.4, -7.4), (9.4, -4.3), (5.4, -1.2)], 0.7, true)),
            ],
        ),
    ]
}
