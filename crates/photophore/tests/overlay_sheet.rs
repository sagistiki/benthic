//! The sheet, as Inset: a floating card from the reading end, 12 off three edges of the
//! window, over the dimmed page.

use egui::{Event, Id, Key, Modifiers, PointerButton, Ui, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::overlay::{Answer, Sheet, open};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::{Button, Toggle};

fn id() -> Id {
    Id::unique("sheet-test")
}

#[derive(Default)]
struct S {
    on: bool,
    answers: Vec<Answer>,
}

fn page(theme: Theme) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(800.0, 500.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                if ui.add(Button::secondary("Filters")).clicked() {
                    open(ui.ctx(), id());
                }
                let on = &mut s.on;
                if let Some(a) = Sheet::new(id()).title("Filters").show(ui.ctx(), |ui| {
                    ui.add(Toggle::new(on).label("Hide drafts"));
                    ui.add(Button::primary("Apply"));
                }) {
                    s.answers.push(a);
                }
            },
            S::default(),
        )
}

fn opened(theme: Theme) -> Harness<'static, S> {
    let mut h = page(theme);
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Filters")
        .click();
    h.run();
    h
}

fn panel(h: &Harness<'_, S>) -> egui::Rect {
    h.get_by_role(egui::accesskit::Role::Dialog).rect()
}

#[test]
fn it_sits_12_off_three_edges() {
    let h = opened(Theme::default());
    let p = panel(&h);
    assert!((p.top() - 12.0).abs() < 0.5, "{p:?}");
    assert!((p.bottom() - 488.0).abs() < 0.5);
    assert!((p.right() - 788.0).abs() < 0.5, "at the end");
    assert!((p.width() - 400.0).abs() < 0.5);
    let apply = h.get_by_label("Apply").rect();
    assert!((apply.left() - (p.left() + 18.0)).abs() < 0.5, "18 in");
}

#[test]
fn in_hebrew_the_sheet_comes_from_the_left() {
    let h = opened(Theme::default().direction(Direction::Rtl));
    let p = panel(&h);
    assert!((p.left() - 12.0).abs() < 0.5, "{p:?}");
    let close = h.get_by_label("Close").rect();
    assert!(close.center().x < p.center().x, "close at the far end");
}

#[test]
fn escape_and_the_scrim_and_close_cancel() {
    let mut h = opened(Theme::default());
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().answers, vec![Answer::Cancel]);
    assert!(h.query_by_label("Apply").is_none());

    h.get_by_role_and_label(egui::accesskit::Role::Button, "Filters")
        .click();
    h.run();
    let at = pos2(100.0, 300.0);
    h.event(Event::PointerMoved(at));
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    h.run();
    assert_eq!(h.state().answers.len(), 2, "a press on the dimmed page");
    assert!(h.query_by_label("Apply").is_none());

    h.get_by_role_and_label(egui::accesskit::Role::Button, "Filters")
        .click();
    h.run();
    h.get_by_label("Close").click();
    h.run();
    assert_eq!(h.state().answers.len(), 3, "its close button");
    assert!(h.query_by_label("Apply").is_none());
}

#[test]
fn tab_stays_inside() {
    let mut h = opened(Theme::default());
    assert!(h.get_by_label("Close").is_focused(), "the first focus");
    for _ in 0..6 {
        h.key_press(Key::Tab);
        h.run();
        assert!(
            !h.get_by_role_and_label(egui::accesskit::Role::Button, "Filters")
                .is_focused(),
            "the page under it takes no focus"
        );
    }
}

#[test]
fn sheet_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "sheet_night"),
        (Mode::Light, Direction::Rtl, "sheet_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(640.0, 420.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut (bool, bool)| {
                    let theme = Theme::default().mode(mode).direction(direction);
                    photophore::install(ui.ctx(), theme);
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    ui.add(Button::secondary(if rtl {
                        "מסננים"
                    } else {
                        "Filters"
                    }));
                    if ui.ctx().cumulative_frame_nr() == 1 {
                        open(ui.ctx(), id());
                    }
                    let (a, b) = (&mut s.0, &mut s.1);
                    Sheet::new(id())
                        .title(if rtl { "מסננים" } else { "Filters" })
                        .width(360.0)
                        .confirm(if rtl { "החלה" } else { "Apply" })
                        .show(ui.ctx(), |ui| {
                            ui.add(Toggle::new(a).label(if rtl {
                                "רק מופעים עם תאורה"
                            } else {
                                "Only shows with lights"
                            }));
                            ui.add(Toggle::new(b).label(if rtl {
                                "הסתרת טיוטות"
                            } else {
                                "Hide drafts"
                            }));
                        });
                },
                (true, false),
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn confirm_answers_and_stands_at_the_bottom_end() {
    let mut h = Harness::builder()
        .with_size(vec2(800.0, 500.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, answers: &mut Vec<Answer>| {
                photophore::install(ui.ctx(), Theme::default());
                if ui.ctx().cumulative_frame_nr() == 0 {
                    open(ui.ctx(), id());
                }
                if let Some(a) = Sheet::new(id())
                    .title("Filters")
                    .confirm("Apply")
                    .show(ui.ctx(), |_| {})
                {
                    answers.push(a);
                }
            },
            Vec::new(),
        );
    h.run();
    let p = panel_of(&h);
    let apply = h.get_by_label("Apply").rect();
    assert!(
        (apply.right() - (p.right() - 18.0)).abs() < 0.5,
        "{apply:?}"
    );
    assert!((apply.bottom() - (p.bottom() - 14.0)).abs() < 0.5);
    assert!(apply.width() >= 96.0 && (apply.height() - 38.0).abs() < 0.5);
    h.get_by_label("Apply").click();
    h.run();
    assert_eq!(h.state().as_slice(), [Answer::Confirm]);
    assert!(h.query_by_label("Apply").is_none(), "closed");
}

fn panel_of<T>(h: &Harness<'_, T>) -> egui::Rect {
    h.get_by_role(egui::accesskit::Role::Dialog).rect()
}
