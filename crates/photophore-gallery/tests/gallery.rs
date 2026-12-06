//! The gallery draws in every combination, reports the colour rules, and looks as it did.

use eframe::egui::{self, Context, RawInput, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::motion::Character;
use photophore::palette::Scheme;
use photophore::shape::Softness;
use photophore::theme::{Direction, Finish, Mode, Theme};
use photophore_gallery::{Gallery, Page};

#[test]
fn every_combination_draws() {
    let softnesses = [
        Softness::Crisp,
        Softness::Soft,
        Softness::Softer,
        Softness::Round,
    ];
    let pages = [
        Page::Colour,
        Page::Shape,
        Page::Surface,
        Page::Motion,
        Page::Text,
    ];
    for (name, scheme) in Scheme::ALL {
        for finish in [Finish::Soft, Finish::Satin, Finish::Clay] {
            for softness in softnesses {
                for mode in [Mode::Dark, Mode::Light] {
                    for (page, direction) in pages
                        .into_iter()
                        .flat_map(|p| [(p, Direction::Ltr), (p, Direction::Rtl)])
                    {
                        let ctx = Context::default();
                        let mut gallery = Gallery {
                            theme: Theme::new(scheme)
                                .finish(finish)
                                .softness(softness)
                                .mode(mode)
                                .character(Character::Bouncy)
                                .direction(direction),
                            page,
                        };
                        for frame in 0..3 {
                            let input = RawInput {
                                screen_rect: Some(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    vec2(900.0, 640.0),
                                )),
                                predicted_dt: 1.0 / 60.0,
                                time: Some(frame as f64 / 60.0),
                                ..Default::default()
                            };
                            let mut out = ctx.run_ui(input, |ui| gallery.ui(ui));
                            out.textures_delta.clear();
                            for shape in &out.shapes {
                                let r = shape.shape.visual_bounding_rect();
                                // An empty shape has no extent at all; it is not a broken coordinate.
                                if r == egui::Rect::NOTHING {
                                    continue;
                                }
                                let ok = [r.min.x, r.min.y, r.max.x, r.max.y]
                                    .iter()
                                    .all(|v| v.is_finite());
                                assert!(
                                    ok,
                                    "{name} {finish:?} {softness:?} {mode:?} {page:?} {direction:?}: {r:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn the_colour_page_reports_the_rules_as_kept() {
    let mut gallery = Gallery {
        theme: Theme::new(Scheme::BLUE).mode(Mode::Dark),
        page: Page::Colour,
    };
    let mut harness = Harness::builder()
        .with_size(vec2(900.0, 640.0))
        .build_ui(move |ui| gallery.ui(ui));
    harness.run_steps(3);
    harness.get_by_label_contains("(needs 7.0)");
    assert!(harness.query_by_label_contains("FAILS").is_none());
}

#[test]
fn the_text_page_has_both_fields() {
    let mut gallery = Gallery {
        theme: Theme::new(Scheme::BLUE).mode(Mode::Dark),
        page: Page::Text,
    };
    let mut harness = Harness::builder()
        .with_size(vec2(900.0, 640.0))
        .build_ui(move |ui| gallery.ui(ui));
    harness.run_steps(3);
    // (Each label is shown above its field too; the field is the one that takes text.)
    let field = |label| harness.get_by_role_and_label(egui::accesskit::Role::TextInput, label);
    assert_eq!(field("Show name").value().as_deref(), Some("Friday night"));
    assert_eq!(field("שם המופע").value().as_deref(), Some("ליל שישי"));
    harness.get_by_label_contains("Title  24 · 700");
}

#[test]
fn the_default_gallery_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (page, name) in [
        (Page::Colour, "gallery_colour_blue_soft_night"),
        (Page::Text, "gallery_text_blue_soft_night"),
    ] {
        let mut gallery = Gallery {
            page,
            ..Gallery::default()
        };
        let mut harness = Harness::builder()
            .with_size(vec2(900.0, 640.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| gallery.ui(ui));
        harness.run_steps(3);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
