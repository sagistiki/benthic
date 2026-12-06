//! The loading wheel: four bars, one wave through them.

mod common;

use egui::accesskit::Role;
use egui::{Color32, Context, Pos2, RawInput, Rect, Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::feedback::{Loader, paint_loader};
use photophore::theme::{Mode, Theme};
use photophore::widgets::Button;

fn frame(
    ctx: &Context,
    time: f64,
    mut add: impl FnMut(&mut Ui),
) -> Vec<egui::epaint::ClippedShape> {
    let input = RawInput {
        time: Some(time),
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| add(ui));
    out.textures_delta.clear();
    out.shapes
}

/// The heights of the filled bars painted.
fn bars(shapes: &[egui::epaint::ClippedShape]) -> Vec<f32> {
    shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Path(p) if p.fill != Color32::TRANSPARENT => {
                let (lo, hi) = p.points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| {
                    (lo.min(q.y), hi.max(q.y))
                });
                Some(hi - lo)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn four_bars_in_a_wave() {
    let ctx = Context::default();
    let draw = |time: f64| {
        frame(&ctx, time, |ui| {
            paint_loader(
                ui.painter(),
                Pos2::new(100.0, 100.0),
                40.0,
                Color32::WHITE,
                time,
                false,
            )
        })
    };
    let a = bars(&draw(0.0));
    let b = bars(&draw(0.125));
    assert_eq!(a.len(), 4);
    assert_ne!(a, b, "they move");
    for h in a.iter().chain(&b) {
        assert!(*h >= 40.0 * 0.14 - 0.5 && *h <= 40.0 + 0.5, "{h}");
    }
}

#[test]
fn odd_time_does_not_fall_over() {
    let ctx = Context::default();
    for time in [f64::NAN, -5.0, 1e12, f64::INFINITY] {
        let shapes = frame(&ctx, 0.0, |ui| {
            paint_loader(
                ui.painter(),
                Pos2::new(50.0, 50.0),
                20.0,
                Color32::WHITE,
                time,
                false,
            )
        });
        assert!(common::bad_points(&shapes).is_empty(), "{time}");
    }
}

#[test]
fn it_says_what_it_is() {
    let harness = Harness::new_ui(|ui| {
        ui.add(Loader::new().label("Loading cues"));
    });
    harness.get_by_role_and_label(Role::ProgressIndicator, "Loading cues");
}

#[test]
fn a_busy_button_shows_the_bars() {
    let ctx = Context::default();
    let shapes = frame(&ctx, 0.3, |ui| {
        ui.add(Button::secondary("Saving").busy(true));
    });
    // four small bars beside the label
    let small: Vec<f32> = bars(&shapes).into_iter().filter(|h| *h < 20.0).collect();
    assert!(small.len() >= 4, "{small:?}");
}

#[test]
fn loaders_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [(Mode::Dark, "loaders_night"), (Mode::Light, "loaders_day")] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 160.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    ui.add_space(24.0);
                    for size in [16.0, 20.0, 56.0] {
                        ui.add(Loader::new().size(size));
                        ui.add_space(24.0);
                    }
                    ui.add(Button::new("Saving").busy(true));
                });
            });
        harness.run_steps(2);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
