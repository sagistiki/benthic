//! Faults found by the review of phase 1e.

use egui::{Context, Pos2, RawInput, Rect, ViewportId, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photophore::feedback::{Progress, Toast, Toasts};
use photophore::text::install_fonts;

fn run(
    ctx: &Context,
    size: egui::Vec2,
    time: f64,
    mut add: impl FnMut(&mut egui::Ui),
) -> (Vec<egui::epaint::ClippedShape>, std::time::Duration) {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        time: Some(time),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| add(ui));
    out.textures_delta.clear();
    let delay = out
        .viewport_output
        .get(&ViewportId::ROOT)
        .map_or(std::time::Duration::MAX, |v| v.repaint_delay);
    (out.shapes, delay)
}

#[test]
fn steps_report_the_real_amount() {
    let harness = Harness::new_ui(|ui| {
        ui.add(Progress::steps(5, 100).label("Few of many"));
        ui.add(Progress::steps(70, 100).label("Most of many"));
    });
    let few = harness
        .get_by_label("Few of many")
        .accesskit_node()
        .numeric_value()
        .unwrap();
    let most = harness
        .get_by_label("Most of many")
        .accesskit_node()
        .numeric_value()
        .unwrap();
    assert!((few - 0.05).abs() < 1e-4, "{few}");
    assert!((most - 0.7).abs() < 1e-4, "{most}");
}

#[test]
fn many_steps_stay_inside_the_bar() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut bar = Rect::NOTHING;
    let (shapes, _) = run(&ctx, vec2(400.0, 300.0), 0.0, |ui| {
        bar = ui.add(Progress::steps(30, 100).width(200.0)).rect;
    });
    for s in &shapes {
        let seen = s.shape.visual_bounding_rect().intersect(s.clip_rect);
        if seen.is_positive() {
            assert!(seen.right() <= bar.right() + 1.0, "{seen:?} past {bar:?}");
        }
    }
}

#[test]
fn toasts_stay_inside_a_short_window() {
    let ctx = Context::default();
    install_fonts(&ctx);
    for i in 0..4 {
        Toasts::push(
            &ctx,
            Toast::info(format!("Job {i}"))
                .text("Second line")
                .done(0.3),
        );
    }
    let size = vec2(800.0, 250.0);
    let mut shapes = Vec::new();
    for f in 0..30 {
        shapes = run(&ctx, size, f as f64 / 30.0, |ui| {
            Toasts::show(ui.ctx());
        })
        .0;
    }
    let mut titles = 0;
    for s in &shapes {
        if let egui::Shape::Text(t) = &s.shape
            && t.galley.text().starts_with("Job")
        {
            titles += 1;
            assert!(t.pos.y >= 0.0, "a toast above the window: {:?}", t.pos);
        }
    }
    assert!(titles >= 1, "at least one is shown");
}

#[test]
fn an_update_that_touches_the_toasts_does_not_hang() {
    let ctx = Context::default();
    let first = Toasts::push(&ctx, Toast::info("one"));
    let second = Toasts::push(&ctx, Toast::info("two"));
    let (tx, rx) = std::sync::mpsc::channel();
    let c = ctx.clone();
    std::thread::spawn(move || {
        Toasts::update(&c, first, |t| {
            t.title = "one, again".into();
            Toasts::dismiss(&c, second);
        });
        tx.send(()).ok();
    });
    assert!(
        rx.recv_timeout(std::time::Duration::from_secs(2)).is_ok(),
        "update hung"
    );
}

#[test]
fn a_toast_that_stays_does_not_keep_the_app_awake() {
    let ctx = Context::default();
    install_fonts(&ctx);
    Toasts::push(&ctx, Toast::info("Stays").seconds(0.0));
    let mut delay = std::time::Duration::ZERO;
    for f in 0..90 {
        delay = run(&ctx, vec2(800.0, 600.0), f as f64 / 30.0, |ui| {
            Toasts::show(ui.ctx());
        })
        .1;
    }
    assert!(
        delay > std::time::Duration::from_secs(1),
        "still repainting every {delay:?}"
    );
}

#[test]
fn toasts_leave_no_layers_behind() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut t = 0.0;
    for _ in 0..30 {
        Toasts::push(&ctx, Toast::info("Brief").seconds(0.1));
        for _ in 0..12 {
            t += 1.0 / 30.0;
            run(&ctx, vec2(800.0, 600.0), t, |ui| {
                Toasts::show(ui.ctx());
            });
        }
    }
    let layers = ctx.memory(|m| m.layer_ids().count());
    assert!(layers <= 10, "{layers} layers kept");
}
