//! Progress bars and the Soft sheen.

mod common;

use egui::{Context, RawInput, Rect, Ui, ViewportId, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::feedback::{Progress, sheen};
use photophore::text::install_fonts;
use photophore::theme::{Direction, Mode, Theme};

/// One frame at `time`; returns the shapes and whether a repaint was asked for.
fn frame(
    ctx: &Context,
    time: f64,
    add: impl FnMut(&mut Ui),
) -> (Vec<egui::epaint::ClippedShape>, bool) {
    let mut add = add;
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 300.0))),
        time: Some(time),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| add(ui));
    out.textures_delta.clear();
    let repaint = out
        .viewport_output
        .get(&ViewportId::ROOT)
        .is_some_and(|v| v.repaint_delay < std::time::Duration::from_secs(1));
    (out.shapes, repaint)
}

fn context(theme: Theme) -> Context {
    let ctx = Context::default();
    install_fonts(&ctx);
    photophore::install(&ctx, theme);
    ctx
}

#[test]
fn the_six_heights() {
    let ctx = context(Theme::default());
    let mut heights = Vec::new();
    frame(&ctx, 0.0, |ui| {
        heights.clear();
        heights.push(ui.add(Progress::fill(0.5)).rect.height());
        heights.push(ui.add(Progress::fill(0.5).label("Uploading")).rect.height());
        heights.push(ui.add(Progress::tall(0.5)).rect.height());
        heights.push(ui.add(Progress::tall(0.5).label("Exporting")).rect.height());
        heights.push(ui.add(Progress::ring(0.5).label("Syncing")).rect.height());
    });
    assert_eq!(heights, [8.0, 38.0, 22.0, 46.0, 46.0]);
}

#[test]
fn values_are_held_in_range() {
    let ctx = context(Theme::default());
    for (shapes, _) in [frame(&ctx, 0.0, |ui| {
        for v in [-1.0, 2.0, f32::NAN, f32::INFINITY] {
            ui.add(Progress::fill(v).label("Odd"));
            ui.add(Progress::tall(v));
            ui.add(Progress::shimmer(v));
            ui.add(Progress::ring(v));
        }
        ui.add(Progress::steps(3, 0));
        ui.add(Progress::steps(9999, 10000).width(200.0));
    })] {
        let bad = common::bad_points(&shapes);
        assert!(bad.is_empty(), "{bad:?}");
    }
    let harness = Harness::new_ui(|ui| {
        ui.add(Progress::fill(2.0).label("Too far"));
    });
    let n = harness.get_by_label("Too far");
    assert_eq!(n.accesskit_node().numeric_value(), Some(1.0));
}

#[test]
fn from_the_right_it_fills_from_the_right() {
    let accent = photophore::palette::Scheme::BLUE.tokens(true).accent;
    for (direction, from_right) in [(Direction::Ltr, false), (Direction::Rtl, true)] {
        let ctx = context(Theme::default().direction(direction).mode(Mode::Dark));
        let mut bar = Rect::NOTHING;
        let (shapes, _) = frame(&ctx, 0.0, |ui| {
            bar = ui.add(Progress::fill(0.25).width(200.0)).rect
        });
        let fill = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Path(p) if p.fill == accent => Some(
                    p.points
                        .iter()
                        .fold(Rect::NOTHING, |r, q| r.union(Rect::from_min_max(*q, *q))),
                ),
                _ => None,
            })
            .expect("a fill");
        if from_right {
            assert!(
                (fill.right() - bar.right()).abs() < 1.0,
                "{fill:?} in {bar:?}"
            );
        } else {
            assert!(
                (fill.left() - bar.left()).abs() < 1.0,
                "{fill:?} in {bar:?}"
            );
        }
    }
}

#[test]
fn the_sheen_rests_and_crosses() {
    let ctx = context(Theme::default());
    let over = Rect::from_min_size(pos2(10.0, 10.0), vec2(200.0, 16.0));
    let meshes = |time: f64| {
        let (shapes, _) = frame(&ctx, time, |ui| sheen(ui.painter(), over, time, false));
        shapes
            .into_iter()
            .filter(|s| matches!(&s.shape, egui::Shape::Mesh(m) if !m.vertices.is_empty()))
            .collect::<Vec<_>>()
    };
    let crossing = meshes(0.3);
    assert!(!crossing.is_empty(), "a band at 0.3 s");
    for s in &crossing {
        assert!(
            over.expand(0.5)
                .contains_rect(s.clip_rect.intersect(s.shape.visual_bounding_rect()))
        );
    }
    assert!(meshes(1.5).is_empty(), "at rest at 1.5 s");
}

#[test]
fn nothing_moves_nothing_repaints() {
    let ctx = context(Theme::default());
    // (The first frames settle fonts and the look; after them a still bar asks for nothing.)
    let mut asked = true;
    for i in 0..10 {
        asked = frame(&ctx, i as f64 * 0.1, |ui| {
            ui.add(Progress::fill(0.4));
        })
        .1;
    }
    assert!(!asked, "a still bar asks for no repaint");
    let (_, asked) = frame(&ctx, 0.2, |ui| {
        ui.add(Progress::sweep());
    });
    assert!(asked, "a sweep moves");
}

#[test]
fn progress_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [
        (Mode::Dark, "progress_night"),
        (Mode::Light, "progress_day"),
    ] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 420.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width(400.0);
                        ui.add(Progress::fill(0.62).label("Uploading").detail("62%"));
                        ui.add_space(12.0);
                        ui.add(Progress::tall(0.62).label("Exporting show").detail("62%"));
                        ui.add_space(12.0);
                        ui.add(Progress::sweep().label("Connecting"));
                        ui.add_space(12.0);
                        ui.add(Progress::shimmer(0.62).label("Rendering").detail("62%"));
                        ui.add_space(12.0);
                        ui.add(
                            Progress::steps(2, 5)
                                .label("Setting up")
                                .detail("Step 3 of 5"),
                        );
                        ui.add_space(12.0);
                        ui.add(
                            Progress::ring(0.62)
                                .label("Syncing 12 files")
                                .detail("About a minute left"),
                        );
                    });
                });
            });
        harness.run_steps(2);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
