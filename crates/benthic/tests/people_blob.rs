//! The avatar engine (row 41): blob characters made from a number or a name, the face at
//! 1.6, the body large and cut by the disc's bottom, a hat never on the eyes.

use benthic::people::{Avatar, blob_rgba, blob_svg, seed_of};
use benthic::theme::{Mode, Theme};
use egui::{Ui, vec2};
use egui_kittest::{Harness, SnapshotResults};

fn px(rgba: &[u8], side: usize, x: usize, y: usize) -> [u8; 4] {
    let i = 4 * (y * side + x);
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

#[test]
fn a_seed_is_always_the_same_character() {
    assert_eq!(blob_rgba(42, 64), blob_rgba(42, 64));
    assert_eq!(blob_svg(42), blob_svg(42));
    assert_eq!(blob_svg(seed_of("Maya")), blob_svg(seed_of("Maya")));
}

#[test]
fn seeds_differ() {
    let all: Vec<String> = (0..40).map(blob_svg).collect();
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            assert_ne!(all[i], all[j], "{i} and {j}");
        }
    }
}

#[test]
fn the_svg_is_the_character() {
    let svg = blob_svg(7);
    assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    assert!(svg.contains("viewBox=\"0 0 100 100\""));
    assert!(svg.contains("<clipPath"), "cut to the disc");
    assert!(svg.contains("scale(1.6)"), "the face at 1.6");
}

#[test]
fn outside_the_disc_is_empty() {
    for seed in 0..20 {
        let rgba = blob_rgba(seed, 64);
        for (x, y) in [(0, 0), (63, 0), (0, 63), (63, 63), (4, 4)] {
            assert_eq!(px(&rgba, 64, x, y)[3], 0, "seed {seed} at {x},{y}");
        }
        assert_eq!(px(&rgba, 64, 32, 32)[3], 255, "the middle is filled");
    }
}

#[test]
fn a_small_blob_still_has_a_face() {
    for seed in 0..60 {
        let rgba = blob_rgba(seed, 24);
        let sums: Vec<u32> = (0..24 * 24)
            .filter(|i| rgba[4 * i + 3] > 200)
            .map(|i| rgba[4 * i] as u32 + rgba[4 * i + 1] as u32 + rgba[4 * i + 2] as u32)
            .collect();
        // The body and what is behind it are the two commonest colours; a face is clearly
        // darker than both, however its ink is blurred at 24.
        let mut counts = std::collections::HashMap::new();
        for s in &sums {
            *counts.entry(s / 8).or_insert(0u32) += 1;
        }
        let mut common: Vec<(u32, u32)> = counts.into_iter().collect();
        common.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        let ground = common.iter().take(2).map(|(s, _)| s * 8).min().unwrap();
        let face = sums.iter().filter(|s| **s + 120 < ground).count();
        assert!(face >= 4, "seed {seed}: {face} face pixels");
    }
}

#[test]
fn blobs_look_like_this() {
    let mut results = SnapshotResults::new();
    let mut h = Harness::builder()
        .with_size(vec2(10.0 * 56.0 + 60.0, 8.0 * 52.0 + 140.0))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui(|ui: &mut Ui| {
            benthic::install(ui.ctx(), Theme::default().mode(Mode::Light));
            let look = benthic::look(ui);
            ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
            ui.add_space(12.0);
            for row in 0..6 {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    for col in 0..10 {
                        // (From 1, as the approved sheet.)
                        ui.add(Avatar::blob(1 + row * 10 + col).size(44.0));
                        ui.add_space(8.0);
                    }
                });
                ui.add_space(8.0);
            }
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                for name in [
                    "Maya",
                    "Noam",
                    "Dana Levi",
                    "Tal",
                    "Roni",
                    "Lior",
                    "Gal",
                    "Shira",
                    "Omer",
                    "Yael",
                ] {
                    ui.add(Avatar::blob_of(name).size(44.0));
                    ui.add_space(8.0);
                }
            });
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                for size in [88.0, 40.0, 24.0] {
                    ui.add(Avatar::blob(3).size(size));
                    ui.add_space(12.0);
                }
            });
        });
    h.run();
    h.snapshot("blobs");
    results.extend_harness(&mut h);
    results.unwrap();
}

// ---- After the review of 4a ----

#[test]
fn a_character_is_pinned_across_versions() {
    // The approved engine's output for seed 1, by a hash of its SVG: a change re-faces everyone.
    let svg = blob_svg(1);
    let hash = svg.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    assert_eq!(hash, PINNED_SEED_1, "{svg}");
}

// Re-pinned at the rename to Benthic (8.12): only the clip id in the SVG changed, not the character.
const PINNED_SEED_1: u64 = 13_128_449_494_939_667_005;

#[test]
fn the_rim_is_cut_once() {
    // Cut once, a character's alpha is the disc's alone (all it draws is opaque), so every
    // character has the same; cut per mark, overlapping layers thicken the rim differently.
    let disc: Vec<u8> = blob_rgba(0, 48).chunks(4).map(|p| p[3]).collect();
    for seed in 1..20 {
        let alpha: Vec<u8> = blob_rgba(seed, 48).chunks(4).map(|p| p[3]).collect();
        let most = disc
            .iter()
            .zip(&alpha)
            .map(|(a, b)| (*a as i32 - *b as i32).abs())
            .max()
            .unwrap();
        assert!(most <= 1, "seed {seed}: the rim differs by {most}");
    }
}
