//! The range slider, as Bar with values: the Bar with two handles and the fill between them;
//! while a handle is held its value stands over it in Ink.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Ui, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::RangeSlider;

const AT: Rect = Rect {
    min: pos2(20.0, 60.0),
    max: pos2(300.0, 92.0),
};

fn page(theme: Theme) -> Harness<'static, (f32, f32)> {
    Harness::builder()
        .with_size(vec2(400.0, 160.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut (f32, f32)| {
                photophore::install(ui.ctx(), theme);
                ui.put(
                    AT,
                    RangeSlider::new(&mut s.0, &mut s.1, 0.0..=100.0)
                        .step(1.0)
                        .label("Price"),
                );
            },
            (20.0, 60.0),
        )
}

fn press(h: &Harness<'_, impl Sized>, at: Pos2, pressed: bool) {
    h.event(Event::PointerMoved(at));
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
}

/// Where value `v` stands along the bar, left to right.
fn x(v: f32) -> f32 {
    AT.left() + AT.width() * v / 100.0
}

#[test]
fn dragging_moves_the_nearer_handle() {
    let mut h = page(Theme::default());
    h.run();
    press(&h, pos2(x(70.0), AT.center().y), true);
    h.run();
    press(&h, pos2(x(70.0), AT.center().y), false);
    h.run();
    assert_eq!(*h.state(), (20.0, 70.0), "the high one was nearer");
    press(&h, pos2(x(10.0), AT.center().y), true);
    h.run();
    h.event(Event::PointerMoved(pos2(x(5.0), AT.center().y)));
    h.run();
    press(&h, pos2(x(5.0), AT.center().y), false);
    h.run();
    assert_eq!(*h.state(), (5.0, 70.0), "the low one, dragged");
}

#[test]
fn the_handles_do_not_cross() {
    let mut h = page(Theme::default());
    h.run();
    press(&h, pos2(x(21.0), AT.center().y), true);
    h.run();
    h.event(Event::PointerMoved(pos2(x(95.0), AT.center().y)));
    h.run();
    press(&h, pos2(x(95.0), AT.center().y), false);
    h.run();
    assert_eq!(*h.state(), (60.0, 60.0), "the low one stops at the high");

    let mut h = page(Theme::default());
    h.run();
    h.get_by_label("Minimum").focus();
    h.run();
    h.key_press(Key::End);
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(*h.state(), (60.0, 60.0), "by keys too");
    h.get_by_label("Maximum").focus();
    h.run();
    h.key_press(Key::ArrowLeft);
    h.run();
    assert_eq!(*h.state(), (60.0, 60.0));
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(*h.state(), (60.0, 61.0));
}

#[test]
fn a_hebrew_range_fills_from_the_right() {
    let mut h = page(Theme::default().direction(Direction::Rtl));
    h.run();
    let (low, high) = (
        h.get_by_label("Minimum").rect(),
        h.get_by_label("Maximum").rect(),
    );
    assert!(low.center().x > high.center().x, "the low end at the right");
    // 10 from the right edge is near the low end.
    press(&h, pos2(AT.right() - AT.width() * 0.1, AT.center().y), true);
    h.run();
    press(
        &h,
        pos2(AT.right() - AT.width() * 0.1, AT.center().y),
        false,
    );
    h.run();
    assert_eq!(*h.state(), (10.0, 60.0));
    h.get_by_label("Minimum").focus();
    h.run();
    h.key_press(Key::ArrowLeft);
    h.run();
    assert_eq!(h.state().0, 11.0, "Left goes up in Hebrew");
}

#[test]
fn range_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, held, name) in [
        (Mode::Dark, Direction::Ltr, false, "range_night"),
        (Mode::Dark, Direction::Ltr, true, "range_night_held"),
        (Mode::Light, Direction::Rtl, true, "range_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(340.0, 110.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut (f32, f32)| {
                    let theme = Theme::default().mode(mode).direction(direction);
                    photophore::install(ui.ctx(), theme);
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    ui.put(
                        AT,
                        RangeSlider::new(&mut s.0, &mut s.1, 0.0..=200.0)
                            .step(1.0)
                            .label("Price")
                            .value_text(|v| format!("₪{v:.0}")),
                    );
                },
                (40.0, 120.0),
            );
        h.run();
        if held {
            let at = if direction == Direction::Rtl {
                pos2(AT.right() - AT.width() * 0.6, AT.center().y)
            } else {
                pos2(AT.left() + AT.width() * 0.6, AT.center().y)
            };
            press(&h, at, true);
            h.run();
        }
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

fn handles_at(start: (f32, f32)) -> Harness<'static, (f32, f32)> {
    Harness::builder()
        .with_size(vec2(400.0, 160.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, s: &mut (f32, f32)| {
                photophore::install(ui.ctx(), Theme::default());
                ui.put(
                    AT,
                    RangeSlider::new(&mut s.0, &mut s.1, 0.0..=100.0)
                        .step(1.0)
                        .label("Price"),
                );
            },
            start,
        )
}

#[test]
fn close_values_draw_their_handles_in_order() {
    for start in [(50.0, 50.0), (50.0, 52.0), (0.0, 0.0), (100.0, 100.0)] {
        let mut h = handles_at(start);
        h.run();
        let (low, high) = (
            h.get_by_label("Minimum").rect(),
            h.get_by_label("Maximum").rect(),
        );
        assert!(
            low.center().x < high.center().x,
            "{start:?}: {low:?} {high:?}"
        );
        assert!(
            AT.contains_rect(low) && AT.contains_rect(high),
            "{start:?} inside the bar"
        );
    }
}

#[test]
fn a_click_on_a_handle_keeps_its_value() {
    let mut h = handles_at((20.0, 60.0));
    h.run();
    let at = h.get_by_label("Minimum").rect().center();
    press(&h, at, true);
    h.run();
    press(&h, at, false);
    h.run();
    assert_eq!(*h.state(), (20.0, 60.0));
}
