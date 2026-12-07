//! Icons that change state, as Morph (row 63): the lines themselves bend into the new icon.

use egui::{Ui, vec2};
use egui_kittest::{Harness, SnapshotResults};
use photophore::icon::{Icon, MorphIcon, Variant, morph_mask, morph_parts, textures_kept};
use photophore::theme::{Mode, Theme};

const PAIRS: [(&str, Variant, &str, Variant); 8] = [
    ("play", Variant::Plain, "pause", Variant::Plain),
    ("menu", Variant::Plain, "close", Variant::Plain),
    ("plus", Variant::Plain, "check", Variant::Plain),
    ("plus", Variant::Plain, "close", Variant::Plain),
    ("arrow-down", Variant::Plain, "arrow-up", Variant::Plain),
    ("eye", Variant::Plain, "eye", Variant::Slashed),
    ("volume", Variant::Plain, "volume-x", Variant::Plain),
    ("sun", Variant::Plain, "moon", Variant::Plain),
];

fn ink(mask: &[u8]) -> f32 {
    mask.iter().map(|a| *a as f32 / 255.0).sum()
}

/// What `MorphIcon` draws at the moment `t`, at 48 pixels.
fn mask(from: (&str, Variant), to: (&str, Variant), t: f32, solid: bool, rtl: bool) -> Vec<u8> {
    morph_mask(from, to, t, solid, rtl, 48).expect("both icons are in the set")
}

#[test]
fn no_pair_is_a_blob() {
    for (a, va, b, vb) in PAIRS {
        for solid in [false, true] {
            let ends = [
                ink(&mask((a, va), (b, vb), 0.0, solid, false)),
                ink(&mask((a, va), (b, vb), 1.0, solid, false)),
            ];
            let (most, least) = (ends[0].max(ends[1]), ends[0].min(ends[1]));
            for t in [0.25, 0.5, 0.75] {
                let mid = ink(&mask((a, va), (b, vb), t, solid, false));
                assert!(
                    mid <= 1.3 * most && mid >= 0.35 * least,
                    "{a} to {b} (solid {solid}) at {t}: ink {mid}, ends {ends:?}"
                );
            }
        }
    }
}

#[test]
fn the_pairs_go_either_way() {
    for (a, va, b, vb) in PAIRS {
        let there = mask((a, va), (b, vb), 0.5, false, false);
        let back = mask((b, vb), (a, va), 0.5, false, false);
        let differ = there
            .iter()
            .zip(&back)
            .filter(|(p, q)| (**p as i32 - **q as i32).abs() > 96)
            .count();
        assert!(
            differ < there.len() / 25,
            "{a} and {b} meet in the same middle: {differ} pixels differ"
        );
    }
}

#[test]
fn a_morph_starts_and_ends_near_its_icons() {
    for (a, va, b, vb) in PAIRS {
        for (t, end) in [(0.02, (a, va)), (0.98, (b, vb))] {
            let near = mask((a, va), (b, vb), t, false, false);
            let icon = mask(end, end, 0.0, false, false);
            let differ = near
                .iter()
                .zip(&icon)
                .filter(|(p, q)| (**p as i32 - **q as i32).abs() > 128)
                .count();
            assert!(
                differ < near.len() / 40,
                "{a} to {b} at {t} is nearly {}: {differ} pixels differ",
                end.0
            );
        }
    }
}

#[test]
fn mirrored_through_the_morph() {
    // In Hebrew "arrow-left" is drawn turned over; its morph starts so too.
    let near = mask(
        ("arrow-left", Variant::Plain),
        ("arrow-up", Variant::Plain),
        0.02,
        false,
        true,
    );
    let turned = mask(
        ("arrow-right", Variant::Plain),
        ("arrow-right", Variant::Plain),
        0.0,
        false,
        false,
    );
    let differ = near
        .iter()
        .zip(&turned)
        .filter(|(p, q)| (**p as i32 - **q as i32).abs() > 128)
        .count();
    assert!(differ < near.len() / 40, "{differ} pixels differ");
}

#[test]
fn a_morph_at_its_ends_is_the_icon() {
    let mut h = Harness::builder()
        .with_size(vec2(200.0, 100.0))
        .build_ui_state(
            |ui: &mut Ui, t: &mut f32| {
                photophore::install(ui.ctx(), Theme::default());
                ui.add(Icon::new("play").size(24.0));
                ui.add(Icon::new("pause").size(24.0));
                ui.add(MorphIcon::new("play", "pause", *t).size(24.0));
            },
            0.0_f32,
        );
    h.run();
    let ctx = h.ctx.clone();
    assert_eq!(
        textures_kept(&ctx),
        2,
        "at 0 the morph is the play icon itself"
    );
    *h.state_mut() = 1.0;
    h.run();
    assert_eq!(textures_kept(&ctx), 2, "at 1 the pause icon itself");
    *h.state_mut() = 0.5;
    h.run();
    assert_eq!(textures_kept(&ctx), 3, "between, a moment of its own");
}

#[test]
fn morphs_look_like_this() {
    let mut results = SnapshotResults::new();
    let mut h = Harness::builder()
        .with_size(vec2(5.0 * 36.0 + 24.0, 16.0 * 36.0 + 24.0))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default().mode(Mode::Dark));
            let look = photophore::look(ui);
            ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
            let origin = ui.max_rect().min + vec2(12.0, 12.0);
            for solid in [false, true] {
                for (row, (a, va, b, vb)) in PAIRS.iter().enumerate() {
                    let row = row + if solid { 8 } else { 0 };
                    for (col, t) in [0.0, 0.25, 0.5, 0.75, 1.0].iter().enumerate() {
                        let at = egui::Rect::from_min_size(
                            origin + vec2(col as f32 * 36.0 + 4.0, row as f32 * 36.0 + 4.0),
                            vec2(28.0, 28.0),
                        );
                        MorphIcon::new(a, b, *t)
                            .variants(*va, *vb)
                            .solid(solid)
                            .paint(ui, at, look.tokens.text);
                    }
                }
            }
        });
    h.run();
    h.snapshot("morph_pairs");
    results.extend_harness(&mut h);
    results.unwrap();
}

// ---- After the review of 3c ----

fn differ(a: &[u8], b: &[u8]) -> usize {
    a.iter()
        .zip(b)
        .filter(|(p, q)| (**p as i32 - **q as i32).abs() > 128)
        .count()
}

#[test]
fn nothing_pops_as_a_morph_ends() {
    for (a, va, b, vb) in PAIRS {
        for solid in [false, true] {
            for (from, to) in [((a, va), (b, vb)), ((b, vb), (a, va))] {
                let last = mask(from, to, 63.0 / 64.0, solid, false);
                let end = mask(to, to, 0.0, solid, false);
                assert!(
                    differ(&last, &end) < last.len() / 60,
                    "{} to {} (solid {solid}) pops at its end: {}",
                    from.0,
                    to.0,
                    differ(&last, &end)
                );
                let first = mask(from, to, 1.0 / 64.0, solid, false);
                let start = mask(from, from, 0.0, solid, false);
                assert!(
                    differ(&first, &start) < first.len() / 60,
                    "{} to {} (solid {solid}) pops at its start: {}",
                    from.0,
                    to.0,
                    differ(&first, &start)
                );
            }
        }
    }
}

#[test]
fn the_rays_are_gone_by_halfway() {
    let parts = morph_parts(
        ("sun", Variant::Plain),
        ("moon", Variant::Plain),
        0.5,
        false,
        false,
    )
    .unwrap();
    assert_eq!(parts.len(), 1, "only the sun's ring, bending into the moon");
}

#[test]
fn off_icons_morph_as_the_slash() {
    for (base, off) in [
        ("eye", "eye-off"),
        ("volume", "volume-off"),
        ("bell", "bell-off"),
    ] {
        let by_name = morph_parts(
            (base, Variant::Plain),
            (off, Variant::Plain),
            0.4,
            false,
            false,
        );
        let by_variant = morph_parts(
            (base, Variant::Plain),
            (base, Variant::Slashed),
            0.4,
            false,
            false,
        );
        let points = |p: Option<Vec<photophore::icon::Part>>| {
            p.unwrap().into_iter().map(|p| p.points).collect::<Vec<_>>()
        };
        assert_eq!(points(by_name), points(by_variant), "{off}");
    }
}

#[test]
fn overshoot_keeps_the_play_halves_apart() {
    let parts = morph_parts(
        ("play", Variant::Plain),
        ("pause", Variant::Plain),
        -0.16,
        true,
        false,
    )
    .unwrap();
    let most = parts
        .iter()
        .flat_map(|p| p.points.iter())
        .map(|p| p.0)
        .fold(f32::MIN, f32::max);
    assert!(most <= 7.9, "no corner past the tip: {most}");
}

#[test]
fn any_icons_morph() {
    let names: Vec<&str> = photophore::icon::names().collect();
    let n = names.len();
    let variants = [
        Variant::Plain,
        Variant::Slashed,
        Variant::Badged,
        Variant::Circle,
    ];
    for (i, from) in names.iter().enumerate() {
        for step in [5usize, 17] {
            let to = names[(i * step + 1) % n];
            for (k, t) in [-0.25, 0.5, 1.25].into_iter().enumerate() {
                let rtl = (i + k) % 2 == 0;
                let m = morph_mask(
                    (from, variants[i % 4]),
                    (to, variants[(i + k) % 4]),
                    t,
                    k == 1,
                    rtl,
                    24,
                )
                .unwrap();
                assert!(m.iter().any(|a| *a > 0), "{from} to {to} at {t}");
            }
        }
    }
    for (a, va, b, vb) in PAIRS {
        for t in [-0.25, 1.0 / 64.0, 0.5, 63.0 / 64.0, 1.25] {
            for rtl in [false, true] {
                let m = morph_mask((a, va), (b, vb), t, false, rtl, 24).unwrap();
                assert!(m.iter().any(|x| *x > 0), "{a} to {b} at {t}");
            }
        }
    }
}
