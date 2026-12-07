//! The popover, as Card with a point: a raised card beside what opened it, its small point
//! toward it.

use egui::{Event, Key, Modifiers, PointerButton, Rect, Ui, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::overlay::Popover;
use photophore::text::{Text, TextStyle};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::{Button, Toggle};

const SCREEN: egui::Vec2 = vec2(600.0, 400.0);

fn click_at(h: &Harness<'_, impl Sized>, at: egui::Pos2) {
    h.event(Event::PointerMoved(at));
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
}

/// A Share button at `at`, and its popover with one button and a switch in it.
fn page(theme: Theme, at: Rect) -> Harness<'static, bool> {
    Harness::builder()
        .with_size(SCREEN)
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, on: &mut bool| {
                photophore::install(ui.ctx(), theme);
                let r = ui.put(at, Button::secondary("Share").icon("share"));
                Popover::new().label("Share link").show(&r, |ui| {
                    ui.add(Button::secondary("Copy link"));
                    ui.add(Toggle::new(on).label("Anyone can view"));
                });
            },
            true,
        )
}

fn top_left() -> Rect {
    Rect::from_min_size(pos2(40.0, 30.0), vec2(110.0, 38.0))
}

fn card(h: &Harness<'_, bool>) -> Rect {
    h.get_by_label("Share link").rect()
}

#[test]
fn a_click_opens_and_escape_closes() {
    let mut h = page(Theme::default(), top_left());
    h.run();
    assert!(h.query_by_label("Copy link").is_none());
    h.get_by_label("Share").click();
    h.run();
    assert!(h.query_by_label("Copy link").is_some(), "open");
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_label("Copy link").is_none(), "Escape closes");
    assert!(h.get_by_label("Share").is_focused(), "the focus is back");
    h.get_by_label("Share").click();
    h.run();
    h.get_by_label("Share").click();
    h.run();
    assert!(
        h.query_by_label("Copy link").is_none(),
        "a second click closes"
    );
}

#[test]
fn a_press_outside_closes() {
    let mut h = page(Theme::default(), top_left());
    h.run();
    h.get_by_label("Share").click();
    h.run();
    h.get_by_label("Copy link").click();
    h.run();
    assert!(
        h.query_by_label("Copy link").is_some(),
        "a press inside keeps it"
    );
    click_at(&h, pos2(560.0, 380.0));
    h.run();
    assert!(h.query_by_label("Copy link").is_none());
}

#[test]
fn it_hangs_12_under_from_the_start() {
    let mut h = page(Theme::default(), top_left());
    h.run();
    h.get_by_label("Share").click();
    h.run();
    let (share, card) = (h.get_by_label("Share").rect(), card(&h));
    assert!(
        (card.top() - (share.bottom() + 12.0)).abs() < 0.5,
        "{card:?}"
    );
    assert!((card.left() - share.left()).abs() < 0.5);
    assert!((card.width() - 290.0).abs() < 0.5);
    let copy = h.get_by_label("Copy link").rect();
    assert!((copy.left() - (card.left() + 16.0)).abs() < 0.5, "16 in");
    assert!((copy.top() - (card.top() + 14.0)).abs() < 0.5, "14 down");
}

#[test]
fn a_hebrew_popover_hangs_from_the_right() {
    let at = Rect::from_min_size(pos2(450.0, 30.0), vec2(110.0, 38.0));
    let mut h = page(Theme::default().direction(Direction::Rtl), at);
    h.run();
    h.get_by_label("Share").click();
    h.run();
    let (share, card) = (h.get_by_label("Share").rect(), card(&h));
    assert!((card.right() - share.right()).abs() < 0.5, "{card:?}");
    let copy = h.get_by_label("Copy link").rect();
    assert!(
        (copy.right() - (card.right() - 16.0)).abs() < 0.5,
        "from the right"
    );
}

#[test]
fn near_the_edge_it_flips_and_stays_inside() {
    let at = Rect::from_min_size(pos2(480.0, 350.0), vec2(110.0, 38.0));
    let mut h = page(Theme::default(), at);
    h.run();
    h.get_by_label("Share").click();
    h.run();
    let (share, card) = (h.get_by_label("Share").rect(), card(&h));
    assert!(
        (card.bottom() - (share.top() - 12.0)).abs() < 0.5,
        "above: {card:?}"
    );
    let room = Rect::from_min_size(pos2(0.0, 0.0), SCREEN).shrink(8.0);
    assert!(room.contains_rect(card), "inside: {card:?}");
}

#[test]
fn popover_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "popover_night"),
        (Mode::Light, Direction::Rtl, "popover_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(420.0, 280.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, on: &mut bool| {
                    let theme = Theme::default().mode(mode).direction(direction);
                    photophore::install(ui.ctx(), theme);
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let at = if rtl {
                        Rect::from_min_size(pos2(290.0, 24.0), vec2(110.0, 38.0))
                    } else {
                        Rect::from_min_size(pos2(20.0, 24.0), vec2(110.0, 38.0))
                    };
                    let words = if rtl { "שיתוף" } else { "Share" };
                    let r = ui.put(at, Button::secondary(words).icon("share"));
                    if ui.ctx().cumulative_frame_nr() == 1 {
                        photophore::overlay::open(ui.ctx(), photophore::overlay::popover_id(&r));
                    }
                    Popover::new().show(&r, |ui| {
                        ui.add(
                            Text::new(if rtl {
                                "שיתוף קישור"
                            } else {
                                "Share link"
                            })
                            .style(TextStyle::Label),
                        );
                        ui.add(Toggle::new(on).label(if rtl {
                            "כולם יכולים לצפות"
                        } else {
                            "Anyone can view"
                        }));
                    });
                },
                true,
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn a_list_inside_it_can_be_picked() {
    use photophore::overlay::Select;
    let mut h = Harness::builder()
        .with_size(SCREEN)
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, v: &mut usize| {
                photophore::install(ui.ctx(), Theme::default());
                let r = ui.put(top_left(), Button::secondary("Share"));
                Popover::new().label("Share link").show(&r, |ui| {
                    ui.add(
                        Select::new(v)
                            .option(0, "Mesh")
                            .option(1, "Linear")
                            .option(2, "Aurora")
                            .label("Gradient"),
                    );
                });
            },
            0usize,
        );
    h.run();
    h.get_by_label("Share").click();
    h.run();
    h.get_by_label("Gradient").click();
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert!(
        h.query_by_label("Gradient").is_some(),
        "Escape closed the list, not the popover"
    );
    h.get_by_label("Gradient").click();
    h.run();
    h.get_by_label("Aurora").click();
    h.run();
    assert_eq!(*h.state(), 2, "picked");
    assert!(
        h.query_by_label("Gradient").is_some(),
        "the popover stays open"
    );
}
