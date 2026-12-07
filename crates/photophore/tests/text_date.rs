//! Dates, the calendar's words, and the date picker (Block).

use egui::accesskit::Role;
use egui::{Event, Key, Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::{Calendar, Date, DatePicker};
use photophore::theme::{Direction, Mode, Theme};

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::new(y, m, day).expect("a real date")
}

#[test]
fn months_and_years_turn_over() {
    assert!(Date::new(2028, 2, 29).is_some(), "2028 is a leap year");
    assert!(Date::new(2027, 2, 29).is_none());
    assert!(Date::new(2027, 4, 31).is_none());
    assert_eq!(d(2027, 1, 31).add_months(1), d(2027, 2, 28));
    assert_eq!(d(2028, 1, 31).add_months(1), d(2028, 2, 29));
    assert_eq!(d(2027, 12, 5).add_months(1), d(2028, 1, 5));
    assert_eq!(d(2027, 1, 5).add_months(-1), d(2026, 12, 5));
    assert_eq!(d(2027, 12, 31).add_days(1), d(2028, 1, 1));
    assert_eq!(d(2028, 3, 1).add_days(-1), d(2028, 2, 29));
}

#[test]
fn weekdays_are_right() {
    assert_eq!(d(2027, 1, 1).weekday(), 5, "a Friday");
    assert_eq!(d(2026, 12, 7).weekday(), 1, "a Monday");
    assert_eq!(Calendar::english().format(d(2027, 6, 17)), "17 June 2027");
    assert_eq!(Calendar::hebrew().format(d(2027, 6, 17)), "17 ביוני 2027");
}

struct S {
    from: Date,
    to: Date,
    changes: usize,
}

fn page(theme: Theme, calendar: fn() -> Calendar, range: bool) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(500.0, 520.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let picker = if range {
                    DatePicker::range(&mut s.from, &mut s.to)
                } else {
                    DatePicker::new(&mut s.from)
                };
                if ui
                    .add(
                        picker
                            .calendar(calendar())
                            .today(d(2027, 6, 4))
                            .label("Show date")
                            .width(320.0),
                    )
                    .changed()
                {
                    s.changes += 1;
                }
            },
            S {
                from: d(2027, 6, 10),
                to: d(2027, 6, 10),
                changes: 0,
            },
        )
}

#[test]
fn a_click_chooses_a_day() {
    let mut h = page(Theme::default(), Calendar::english, false);
    h.run();
    h.get_by_label("Show date").click();
    h.run();
    h.get_by_label("17 June 2027").click();
    h.run();
    assert_eq!(h.state().from, d(2027, 6, 17));
    assert_eq!(h.state().changes, 1);
    assert!(
        h.query_by_label("17 June 2027").is_none(),
        "the month closed"
    );
}

#[test]
fn the_keyboard_moves_and_chooses() {
    for (direction, forward) in [
        (Direction::Ltr, Key::ArrowRight),
        (Direction::Rtl, Key::ArrowLeft),
    ] {
        let mut h = page(
            Theme::default().direction(direction),
            Calendar::english,
            false,
        );
        h.run();
        h.get_by_label("Show date").click();
        h.run();
        h.key_press(forward);
        h.run();
        h.key_press(Key::ArrowDown);
        h.run();
        h.key_press(Key::PageDown);
        h.run();
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(
            h.state().from,
            d(2027, 7, 18),
            "{direction:?}: a day on, a week on, a month on"
        );
    }
}

#[test]
fn a_range_is_two_clicks() {
    let mut h = page(Theme::default(), Calendar::english, true);
    h.run();
    h.get_by_label("Show date").click();
    h.run();
    h.get_by_label("17 June 2027").click();
    h.run();
    h.get_by_label("12 June 2027").click();
    h.run();
    assert_eq!(
        (h.state().from, h.state().to),
        (d(2027, 6, 12), d(2027, 6, 17)),
        "swapped into order"
    );
}

#[test]
fn in_hebrew_the_week_runs_from_the_right() {
    let mut h = page(
        Theme::default().direction(Direction::Rtl),
        Calendar::hebrew,
        false,
    );
    h.run();
    h.get_by_label("Show date").click();
    h.run();
    let one = h.get_by_label("1 ביוני 2027").rect();
    let two = h.get_by_label("2 ביוני 2027").rect();
    assert!(
        two.center().x < one.center().x,
        "the 2nd stands left of the 1st"
    );
    assert!((two.center().y - one.center().y).abs() < 0.5);
    assert!(h.query_all_by_role(Role::Button).next().is_some());
}

#[test]
fn date_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name, hebrew) in [
        (Mode::Dark, Direction::Ltr, "date_night", false),
        (Mode::Light, Direction::Rtl, "date_day_rtl", true),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(360.0, 440.0))
            .with_pixels_per_point(1.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut (Date, Date)| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let calendar = if hebrew {
                        Calendar::hebrew()
                    } else {
                        Calendar::english()
                    };
                    ui.add(
                        DatePicker::range(&mut s.0, &mut s.1)
                            .calendar(calendar)
                            .today(d(2027, 6, 4))
                            .label("Show date")
                            .width(320.0),
                    );
                },
                (d(2027, 6, 12), d(2027, 6, 17)),
            );
        h.run();
        h.get_by_label("Show date").click();
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

fn time_page(calendar: fn() -> Calendar, h0: u8, m0: u8) -> Harness<'static, (u8, u8)> {
    Harness::builder()
        .with_size(vec2(400.0, 120.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut (u8, u8)| {
                photophore::install(ui.ctx(), Theme::default());
                ui.add(
                    photophore::text::TimeField::new(&mut s.0, &mut s.1)
                        .calendar(calendar())
                        .label("Doors open"),
                );
            },
            (h0, m0),
        )
}

#[test]
fn the_arrows_turn_hours_and_minutes() {
    let mut h = time_page(Calendar::hebrew, 23, 59);
    h.run();
    h.get_by_label("Hour").focus();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(h.state().0, 0, "23 → 0");
    h.get_by_label("Minute").focus();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(h.state().1, 0, "59 → 0");
    h.key_press_modifiers(egui::Modifiers::SHIFT, Key::ArrowUp);
    h.run();
    assert_eq!(h.state().1, 5, "Shift: five");
}

#[test]
fn typing_sets_and_twelve_hours_show_am_pm() {
    let mut h = time_page(Calendar::hebrew, 10, 30);
    h.run();
    assert!(h.query_by_label("PM").is_none(), "24 hours: no AM or PM");
    h.get_by_label("Hour").focus();
    h.run();
    h.event(egui::Event::Text("07".into()));
    h.run();
    assert_eq!(h.state().0, 7);

    let mut h = time_page(Calendar::english, 22, 30);
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let texts = photophore::record::take(&h.ctx);
    assert!(texts.iter().any(|t| t.text == "10"), "22 shows as 10");
    h.get_by_label("AM").click();
    h.run();
    assert_eq!(h.state().0, 10, "AM: the morning");
}

#[test]
fn time_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name, hebrew) in [
        (Mode::Dark, Direction::Ltr, "time_night", false),
        (Mode::Light, Direction::Rtl, "time_day_rtl", true),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(280.0, 70.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut (u8, u8)| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let calendar = if hebrew {
                        Calendar::hebrew()
                    } else {
                        Calendar::english()
                    };
                    ui.add(
                        photophore::text::TimeField::new(&mut s.0, &mut s.1)
                            .calendar(calendar)
                            .label("Doors open"),
                    );
                },
                (22, 30),
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn a_click_on_the_hour_lets_it_be_typed() {
    let mut h = time_page(Calendar::hebrew, 10, 30);
    h.run();
    h.get_by_label("Hour").click();
    h.run();
    h.event(Event::Text("07".into()));
    h.run();
    assert_eq!(*h.state(), (7, 30));
}

#[test]
fn typed_hours_keep_am_and_pm() {
    // 10 PM: typing 11 is 11 PM.
    let mut h = time_page(Calendar::english, 22, 30);
    h.run();
    h.get_by_label("Hour").focus();
    h.run();
    h.event(Event::Text("11".into()));
    h.run();
    assert_eq!(*h.state(), (23, 30));
    // 12 AM: typing 12 stays at midnight.
    let mut h = time_page(Calendar::english, 0, 30);
    h.run();
    h.get_by_label("Hour").focus();
    h.run();
    h.event(Event::Text("12".into()));
    h.run();
    assert_eq!(*h.state(), (0, 30));
    // 13 is no hour on a 12-hour clock.
    h.event(Event::Text("13".into()));
    h.run();
    assert_eq!(*h.state(), (0, 30));
}
