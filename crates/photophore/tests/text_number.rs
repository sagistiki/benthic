//! The number field: the inspector's small Well, and the stepper Sagi picked (Stack, with Ends
//! kept as an option).

use egui::{Event, Key, Modifiers, Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::{NumberField, StepperLook};
use photophore::theme::{Direction, Mode, Theme};

fn page(theme: Theme, start: f64, stepper: bool) -> Harness<'static, (f64, usize)> {
    page_with(theme, start, stepper, StepperLook::default())
}

fn page_with(
    theme: Theme,
    start: f64,
    stepper: bool,
    stepper_look: StepperLook,
) -> Harness<'static, (f64, usize)> {
    Harness::builder()
        .with_size(vec2(400.0, 160.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut (f64, usize)| {
                photophore::install(ui.ctx(), theme);
                let field = NumberField::new(&mut s.0)
                    .label("X")
                    .range(0.0..=100.0)
                    .stepper(stepper)
                    .stepper_look(stepper_look);
                if ui.add(field).changed() {
                    s.1 += 1;
                }
                ui.add(photophore::widgets::Button::secondary("Elsewhere"));
            },
            (start, 0),
        )
}

#[test]
fn arrows_step_and_shift_steps_ten() {
    let mut h = page(Theme::default(), 10.0, false);
    h.run();
    h.get_by_label("X").focus();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(h.state().0, 11.0);
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowUp);
    h.run();
    assert_eq!(h.state().0, 21.0);
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(h.state().0, 20.0);
    assert!(h.state().1 >= 3);
}

#[test]
fn typing_commits_on_enter_and_escape_reverts() {
    let mut h = page(Theme::default(), 10.0, false);
    h.run();
    h.get_by_label("X").focus();
    h.run();
    h.event(Event::Text("42".into()));
    h.run();
    assert_eq!(h.state().0, 10.0, "not until Enter");
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, 42.0);
    h.get_by_label("X").focus();
    h.run();
    h.event(Event::Text("7".into()));
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().0, 42.0, "Escape keeps it");
    h.get_by_label("X").focus();
    h.run();
    h.event(Event::Text("55".into()));
    h.run();
    h.get_by_label("Elsewhere").click();
    h.run();
    assert_eq!(h.state().0, 55.0, "leaving it commits");
}

#[test]
fn bad_text_keeps_the_last_good_value() {
    for bad in ["-", "1.2.3", "."] {
        let mut h = page(Theme::default(), 30.0, false);
        h.run();
        h.get_by_label("X").focus();
        h.run();
        h.event(Event::Text(bad.into()));
        h.run();
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(h.state().0, 30.0, "{bad:?}");
    }
    let mut h = page(Theme::default(), 30.0, false);
    h.run();
    h.get_by_label("X").focus();
    h.run();
    h.event(Event::Text("500".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, 100.0, "held to the range");
}

#[test]
fn the_range_holds_and_the_ends_disable() {
    let mut h = page(Theme::default(), 100.0, true);
    h.run();
    h.get_by_label("X").focus();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(h.state().0, 100.0);
    assert!(h.get_by_label("More").accesskit_node().is_disabled());
    assert!(!h.get_by_label("Less").accesskit_node().is_disabled());
}

#[test]
fn the_stack_is_the_default_stepper_at_the_far_end() {
    assert_eq!(StepperLook::default(), StepperLook::Stack);
    let mut h = page(Theme::default(), 5.0, true);
    h.run();
    h.get_by_label("More").click();
    h.run();
    assert_eq!(h.state().0, 6.0);
    h.get_by_label("Less").click();
    h.run();
    h.get_by_label("Less").click();
    h.run();
    assert_eq!(h.state().0, 4.0);
    let field = h.get_by_label("X").rect();
    assert_eq!(field.height(), 48.0, "each half 24 high to the pointer");
    let (more, less) = (h.get_by_label("More").rect(), h.get_by_label("Less").rect());
    assert!(more.center().y < less.center().y, "up above down");
    assert!(
        (more.width() - 36.0).abs() < 0.5,
        "36 wide, behind the line"
    );
    assert!((more.right() - field.right()).abs() < 0.5, "at the far end");
    assert!((less.right() - field.right()).abs() < 0.5);

    let mut h = page(Theme::default().direction(Direction::Rtl), 5.0, true);
    h.run();
    let field = h.get_by_label("X").rect();
    let more = h.get_by_label("More").rect();
    assert!(
        (more.left() - field.left()).abs() < 0.5,
        "in Hebrew at the left"
    );
}

#[test]
fn the_ends_stepper_buttons_step() {
    let mut h = page_with(Theme::default(), 5.0, true, StepperLook::Ends);
    h.run();
    h.get_by_label("More").click();
    h.run();
    assert_eq!(h.state().0, 6.0);
    h.get_by_label("Less").click();
    h.run();
    h.get_by_label("Less").click();
    h.run();
    assert_eq!(h.state().0, 4.0);
    let field = h.get_by_label("X").rect();
    assert_eq!(field.height(), 44.0);
    let less = h.get_by_label("Less").rect();
    assert!(
        (less.center().x - (field.left() + 22.0)).abs() < 0.5,
        "− at the start"
    );

    let mut h = page_with(
        Theme::default().direction(Direction::Rtl),
        5.0,
        true,
        StepperLook::Ends,
    );
    h.run();
    let field = h.get_by_label("X").rect();
    let less = h.get_by_label("Less").rect();
    assert!(
        (less.center().x - (field.right() - 22.0)).abs() < 0.5,
        "in Hebrew − at the right"
    );
}

#[test]
fn number_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "number_night"),
        (Mode::Light, Direction::Rtl, "number_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(300.0, 200.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, v: &mut (f64, f64, f64, f64)| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    ui.horizontal(|ui| {
                        ui.add(NumberField::new(&mut v.0).label("X"));
                        ui.add(NumberField::new(&mut v.1).label("Y"));
                    });
                    ui.add(
                        NumberField::new(&mut v.2)
                            .label("Width")
                            .unit("px")
                            .stepper(true)
                            .width(170.0),
                    );
                    ui.add(
                        NumberField::new(&mut v.3)
                            .label("Copies")
                            .stepper(true)
                            .stepper_look(StepperLook::Ends)
                            .width(170.0),
                    );
                },
                (248.0, 96.0, 240.0, 3.0),
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn a_click_puts_the_focus_in_for_typing() {
    let mut h = page(Theme::default(), 10.0, false);
    h.run();
    h.get_by_label("X").click();
    h.run();
    h.event(Event::Text("42".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, 42.0);
}

#[test]
fn a_half_step_moves_by_halves() {
    let mut h = Harness::builder()
        .with_size(vec2(400.0, 160.0))
        .build_ui_state(
            |ui: &mut Ui, v: &mut f64| {
                photophore::install(ui.ctx(), Theme::default());
                ui.add(NumberField::new(v).label("X").step(0.5));
            },
            2.0,
        );
    h.run();
    h.get_by_label("X").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(*h.state(), 1.5);
    h.key_press(Key::ArrowUp);
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(*h.state(), 2.5);
}
