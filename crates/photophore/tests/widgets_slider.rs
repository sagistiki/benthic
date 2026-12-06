//! Slider: Bar.

mod common;

use egui::accesskit::Role;
use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Response, Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::install_fonts;
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Slider;

struct Page {
    ctx: Context,
    time: f64,
}

impl Page {
    fn new(theme: Theme) -> Self {
        let ctx = Context::default();
        install_fonts(&ctx);
        photophore::install(&ctx, theme);
        Self { ctx, time: 0.0 }
    }
    fn frame(
        &mut self,
        events: Vec<Event>,
        add: impl FnOnce(&mut Ui) -> Response,
    ) -> (Response, Vec<egui::epaint::ClippedShape>) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            events,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut add = Some(add);
        let mut got = None;
        let mut out = self
            .ctx
            .run_ui(input, |ui| got = Some((add.take().unwrap())(ui)));
        out.textures_delta.clear();
        (got.expect("drawn"), out.shapes)
    }
}

fn button(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn key(k: Key, pressed: bool) -> Event {
    Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_click_sets_the_value_where_it_lands() {
    for (direction, expected) in [(Direction::Ltr, 0.75), (Direction::Rtl, 0.25)] {
        let mut value = 0.5_f32;
        let mut p = Page::new(Theme::default().direction(direction));
        let r = p
            .frame(vec![], |ui| {
                ui.add(
                    Slider::new(&mut value, 0.0..=1.0)
                        .length(200.0)
                        .label("Level"),
                )
            })
            .0;
        let at = Pos2::new(r.rect.left() + r.rect.width() * 0.75, r.rect.center().y);
        p.frame(vec![Event::PointerMoved(at)], |ui| {
            ui.add(
                Slider::new(&mut value, 0.0..=1.0)
                    .length(200.0)
                    .label("Level"),
            )
        });
        p.frame(vec![button(at, true)], |ui| {
            ui.add(
                Slider::new(&mut value, 0.0..=1.0)
                    .length(200.0)
                    .label("Level"),
            )
        });
        p.frame(vec![button(at, false)], |ui| {
            ui.add(
                Slider::new(&mut value, 0.0..=1.0)
                    .length(200.0)
                    .label("Level"),
            )
        });
        assert!((value - expected).abs() < 0.02, "{direction:?}: {value}");
    }
}

#[test]
fn the_arrows_step_and_turn_over_from_the_right() {
    for (direction, after_right) in [(Direction::Ltr, 0.6), (Direction::Rtl, 0.4)] {
        let mut value = 0.5_f32;
        let mut p = Page::new(Theme::default().direction(direction));
        let mut add =
            |ui: &mut Ui| ui.add(Slider::new(&mut value, 0.0..=1.0).step(0.1).label("Level"));
        p.frame(vec![key(Key::Tab, true)], &mut add);
        p.frame(vec![key(Key::Tab, false)], &mut add);
        p.frame(vec![key(Key::ArrowRight, true)], &mut add);
        p.frame(vec![key(Key::ArrowRight, false)], &mut add);
        drop(add);
        assert!((value - after_right).abs() < 1e-4, "{direction:?}: {value}");
        let mut add =
            |ui: &mut Ui| ui.add(Slider::new(&mut value, 0.0..=1.0).step(0.1).label("Level"));
        p.frame(vec![key(Key::End, true)], &mut add);
        p.frame(vec![key(Key::End, false)], &mut add);
        drop(add);
        assert_eq!(value, 1.0);
    }
}

#[test]
fn odd_ranges_and_values() {
    let cases: [(f32, std::ops::RangeInclusive<f32>, Option<f32>, f32); 5] = [
        (3.0, 5.0..=5.0, None, 5.0),
        (f32::NAN, 0.0..=1.0, None, 0.0),
        (99.0, 0.0..=1.0, None, 1.0),
        (0.4, 0.0..=1.0, Some(10.0), 0.0),
        (0.5, 1.0..=0.0, None, 0.5),
    ];
    for (start, range, step, expected) in cases {
        let mut value = start;
        let mut p = Page::new(Theme::default());
        let (_, shapes) = p.frame(vec![], |ui| {
            let mut s = Slider::new(&mut value, range.clone()).label("Odd");
            if let Some(step) = step {
                s = s.step(step);
            }
            ui.add(s)
        });
        assert!(
            value.is_finite() && (value - expected).abs() < 1e-5,
            "{start} in {range:?}: {value}"
        );
        let bad = common::bad_points(&shapes);
        assert!(bad.is_empty(), "{bad:?}");
    }
}

/// The height of the tallest filled shape: the track.
fn track_height(shapes: &[egui::epaint::ClippedShape]) -> f32 {
    shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Path(path) if path.fill != egui::Color32::TRANSPARENT => {
                let (lo, hi) = path
                    .points
                    .iter()
                    .fold((f32::MAX, f32::MIN), |(lo, hi), q| {
                        (lo.min(q.y), hi.max(q.y))
                    });
                Some(hi - lo)
            }
            _ => None,
        })
        .fold(0.0, f32::max)
}

#[test]
fn the_bar_grows_while_held() {
    let mut value = 0.5_f32;
    let mut p = Page::new(Theme::default());
    let (r, shapes) = p.frame(vec![], |ui| {
        ui.add(
            Slider::new(&mut value, 0.0..=1.0)
                .length(200.0)
                .label("Level"),
        )
    });
    assert!(
        (track_height(&shapes) - 28.0).abs() < 0.6,
        "{}",
        track_height(&shapes)
    );
    let at = r.rect.center();
    p.frame(vec![Event::PointerMoved(at)], |ui| {
        ui.add(
            Slider::new(&mut value, 0.0..=1.0)
                .length(200.0)
                .label("Level"),
        )
    });
    p.frame(vec![button(at, true)], |ui| {
        ui.add(
            Slider::new(&mut value, 0.0..=1.0)
                .length(200.0)
                .label("Level"),
        )
    });
    let mut held = Vec::new();
    for _ in 0..40 {
        held = p
            .frame(vec![], |ui| {
                ui.add(
                    Slider::new(&mut value, 0.0..=1.0)
                        .length(200.0)
                        .label("Level"),
                )
            })
            .1;
    }
    assert!(
        (track_height(&held) - 32.0).abs() < 0.6,
        "{}",
        track_height(&held)
    );
}

#[test]
fn it_says_what_it_is() {
    let mut value = 0.25_f32;
    let harness = Harness::new_ui(|ui| {
        ui.add(
            Slider::new(&mut value, 0.0..=1.0)
                .step(0.05)
                .label("Volume"),
        );
    });
    let node = harness.get_by_role_and_label(Role::Slider, "Volume");
    let n = node.accesskit_node();
    assert_eq!(n.numeric_value(), Some(0.25f32 as f64));
    assert_eq!(
        (n.min_numeric_value(), n.max_numeric_value()),
        (Some(0.0), Some(1.0))
    );
}

#[test]
fn sliders_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [(Mode::Dark, "sliders_night"), (Mode::Light, "sliders_day")] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 260.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        let mut a = 0.62_f32;
                        ui.add(
                            Slider::new(&mut a, 0.0..=1.0)
                                .length(300.0)
                                .label("Brightness"),
                        );
                        ui.add_space(12.0);
                        let mut b = 2.0_f32;
                        ui.add(
                            Slider::new(&mut b, 0.0..=4.0)
                                .step(1.0)
                                .ticks(5)
                                .length(300.0)
                                .label("Quality"),
                        );
                        ui.add_space(12.0);
                        let mut c = 0.3_f32;
                        ui.add(
                            Slider::new(&mut c, 0.0..=1.0)
                                .length(300.0)
                                .enabled(false)
                                .label("Off"),
                        );
                        ui.add_space(12.0);
                        let mut d = 0.0_f32;
                        ui.add(Slider::new(&mut d, 0.0..=1.0).length(300.0).label("Empty"));
                    });
                    ui.add_space(24.0);
                    let mut e = 0.7_f32;
                    ui.add(
                        Slider::new(&mut e, 0.0..=1.0)
                            .vertical()
                            .length(160.0)
                            .label("Fader"),
                    );
                });
            });
        harness.run_steps(3);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
