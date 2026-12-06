//! Surfaces in the three finishes, and the floating finish.

mod common;

use egui::{Context, RawInput, Rect, Ui, pos2, vec2};
use egui_kittest::{Harness, SnapshotResults};
use photophore::motion::Character;
use photophore::palette::{Scheme, contrast};
use photophore::shape::Softness;
use photophore::surface::{Painted, Role, fill_of, floating, satin_ends, surface};
use photophore::theme::{Finish, Look};

const ROLES: [Role; 4] = [Role::Surface, Role::Raised, Role::Well, Role::Accent];
const FINISHES: [Finish; 3] = [Finish::Soft, Finish::Satin, Finish::Clay];

fn look_of(scheme: Scheme, dark: bool, finish: Finish, floating_finish: Finish) -> Look {
    Look {
        tokens: scheme.tokens(dark),
        finish,
        floating_finish,
        softness: Softness::Soft,
        character: Character::Snappy,
        reduced_motion: false,
        night: if dark { 1.0 } else { 0.0 },
        rtl: false,
    }
}

/// Runs one frame with `draw`, and returns every NaN point it painted.
fn paint(draw: impl FnMut(&mut Ui)) -> Vec<String> {
    let ctx = Context::default();
    let mut out = ctx.run_ui(
        RawInput {
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        },
        draw,
    );
    out.textures_delta.clear();
    common::bad_points(&out.shapes)
}

fn one(draw: impl FnOnce(&Ui) -> Painted) -> Painted {
    let mut draw = Some(draw);
    let mut got = None;
    paint(|ui| got = Some((draw.take().unwrap())(ui)));
    got.unwrap()
}

#[test]
fn clay_is_made_of_the_page() {
    let clay = look_of(Scheme::BLUE, true, Finish::Clay, Finish::Clay);
    assert_eq!(fill_of(&clay, Role::Surface), clay.tokens.bg);
    let soft = look_of(Scheme::BLUE, true, Finish::Soft, Finish::Soft);
    assert_eq!(fill_of(&soft, Role::Surface), soft.tokens.surface);
}

#[test]
fn floating_surfaces_take_their_own_finish() {
    let rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(160.0, 80.0));
    let fills = |look: Look| {
        let resting = one(|ui| surface(ui, &look, rect, 14.0, Role::Surface, 0.3)).fill;
        let floats = one(|ui| floating(ui, &look, rect, 14.0, Role::Surface, 1.0)).fill;
        (resting, floats)
    };
    let both_clay = look_of(Scheme::BLUE, true, Finish::Clay, Finish::Clay);
    assert_eq!(fills(both_clay), (both_clay.tokens.bg, both_clay.tokens.bg));
    let floating_soft = look_of(Scheme::BLUE, true, Finish::Clay, Finish::Soft);
    assert_eq!(
        fills(floating_soft),
        (floating_soft.tokens.bg, floating_soft.tokens.surface)
    );
    let floating_clay = look_of(Scheme::BLUE, true, Finish::Soft, Finish::Clay);
    assert_eq!(
        fills(floating_clay),
        (floating_clay.tokens.surface, floating_clay.tokens.bg)
    );
}

#[test]
fn the_ink_reads_on_its_surface() {
    let rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(160.0, 80.0));
    for (name, scheme) in Scheme::ALL {
        for dark in [true, false] {
            for finish in FINISHES {
                let look = look_of(scheme, dark, finish, finish);
                for role in ROLES {
                    let painted = one(|ui| surface(ui, &look, rect, 14.0, role, 0.5));
                    let ratio = contrast(painted.ink, painted.fill);
                    assert!(
                        ratio >= 4.5,
                        "{name} dark={dark} {finish:?} {role:?}: {ratio:.2}"
                    );
                }
            }
        }
    }
}

#[test]
fn odd_rects_draw_nothing_and_do_not_panic() {
    let good = Rect::from_min_size(pos2(20.0, 20.0), vec2(160.0, 80.0));
    let cases = [
        (
            Rect::from_min_size(pos2(20.0, 20.0), vec2(0.0, 0.0)),
            14.0,
            0.3,
        ),
        (
            Rect::from_min_max(pos2(80.0, 80.0), pos2(10.0, 10.0)),
            14.0,
            0.3,
        ),
        (Rect::NAN, 14.0, 0.3),
        (good, 500.0, 0.3),
        (good, -3.0, 0.3),
        (good, 14.0, -1.0),
        (good, 14.0, 9.0),
    ];
    for finish in FINISHES {
        let look = look_of(Scheme::BLUE, true, finish, finish);
        for (rect, radius, lift) in cases {
            for role in ROLES {
                let bad = paint(|ui| {
                    surface(ui, &look, rect, radius, role, lift);
                    floating(ui, &look, rect, radius, role, lift);
                });
                assert!(
                    bad.is_empty(),
                    "{finish:?} {rect:?} r={radius} lift={lift} {role:?}"
                );
            }
        }
    }
}

#[test]
fn the_six_approved_looks() {
    let mut results = SnapshotResults::new();
    for finish in FINISHES {
        for (mode, dark) in [("night", true), ("day", false)] {
            let look = look_of(Scheme::BLUE, dark, finish, finish);
            let mut harness = Harness::builder()
                .with_size(vec2(440.0, 240.0))
                .with_pixels_per_point(2.0)
                .wgpu()
                .build_ui(move |ui| {
                    let full = ui.max_rect();
                    ui.painter().rect_filled(full, 0.0, look.tokens.bg);
                    let card = Rect::from_min_size(full.min + vec2(24.0, 24.0), vec2(392.0, 192.0));
                    surface(ui, &look, card, 22.0, Role::Surface, 0.3);
                    surface(
                        ui,
                        &look,
                        Rect::from_min_size(card.min + vec2(20.0, 20.0), vec2(160.0, 64.0)),
                        14.0,
                        Role::Raised,
                        0.3,
                    );
                    surface(
                        ui,
                        &look,
                        Rect::from_min_size(card.min + vec2(200.0, 20.0), vec2(172.0, 64.0)),
                        14.0,
                        Role::Well,
                        0.0,
                    );
                    surface(
                        ui,
                        &look,
                        Rect::from_min_size(card.min + vec2(20.0, 112.0), vec2(352.0, 56.0)),
                        14.0,
                        Role::Accent,
                        0.3,
                    );
                    ui.allocate_rect(full, egui::Sense::hover());
                });
            harness.run();
            harness.snapshot(format!(
                "surface_{}_{mode}",
                format!("{finish:?}").to_lowercase()
            ));
            results.extend_harness(&mut harness);
        }
    }
    results.unwrap();
}

#[test]
fn a_nan_point_is_seen() {
    let bad = paint(|ui| {
        ui.painter().line(
            vec![pos2(0.0, 0.0), pos2(f32::NAN, 1.0), pos2(5.0, 5.0)],
            egui::Stroke::new(1.0, egui::Color32::WHITE),
        );
    });
    assert_eq!(bad.len(), 1, "{bad:?}");
}

#[test]
fn white_reads_on_the_whole_of_a_satin_accent() {
    for (name, scheme) in Scheme::ALL {
        for dark in [true, false] {
            let t = scheme.tokens(dark);
            let (top, bottom) = satin_ends(t.accent, Role::Accent, t.on_accent);
            for end in [top, bottom] {
                let ratio = contrast(t.on_accent, end);
                assert!(ratio >= 4.5, "{name} dark={dark}: {ratio:.2}");
            }
        }
    }
}
