//! The dialog, as Leading: an icon and the title from the reading side, the words under them,
//! small buttons at the far end; over a dimmed page that takes no clicks or focus.

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, PointerButton, Ui, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::overlay::{Answer, Dialog, open_from};
use photophore::text::TextField;
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Button;

#[derive(Default)]
struct S {
    answers: Vec<Answer>,
    page_clicks: usize,
}

fn dialog_id() -> Id {
    Id::unique("photophore-test-dialog")
}

fn page(theme: Theme, size: egui::Vec2) -> Harness<'static, S> {
    Harness::builder()
        .with_size(size)
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let open = ui.add(Button::secondary("Open"));
                if open.clicked() {
                    s.page_clicks += 1;
                    open_from(ui.ctx(), dialog_id(), open.id);
                }
                if let Some(a) = Dialog::new(dialog_id())
                    .icon("trash")
                    .title("Delete this show?")
                    .text("24 cues and their lights will be removed.")
                    .text("This cannot be undone.")
                    .danger(true)
                    .confirm("Delete")
                    .cancel("Cancel")
                    .show(ui.ctx())
                {
                    s.answers.push(a);
                }
            },
            S::default(),
        )
}

fn open(h: &mut Harness<'_, S>) {
    h.get_by_label("Open").click();
    h.run();
    assert!(h.query_by_role(Role::Dialog).is_some(), "open");
}

#[test]
fn the_answers() {
    let mut h = page(Theme::default(), vec2(800.0, 600.0));
    h.run();
    open(&mut h);
    h.get_by_label("Delete").click();
    h.run();
    assert_eq!(h.state().answers, vec![Answer::Confirm]);
    assert!(h.query_by_role(Role::Dialog).is_none(), "closed");

    open(&mut h);
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().answers.last(), Some(&Answer::Cancel));
    assert!(h.query_by_role(Role::Dialog).is_none());

    open(&mut h);
    let at = pos2(790.0, 590.0);
    h.event(Event::PointerMoved(at));
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
    assert_eq!(h.state().answers.len(), 3);
    assert_eq!(
        h.state().answers.last(),
        Some(&Answer::Cancel),
        "a click on the dimmed page"
    );
}

#[test]
fn focus_starts_on_the_safe_answer_and_stays_inside() {
    let mut h = page(Theme::default(), vec2(800.0, 600.0));
    h.run();
    open(&mut h);
    assert!(h.get_by_label("Cancel").is_focused(), "the safe answer");
    h.key_press(Key::Tab);
    h.run();
    assert!(h.get_by_label("Delete").is_focused());
    h.key_press(Key::Tab);
    h.run();
    assert!(
        !h.get_by_label("Open").is_focused(),
        "not the page under it"
    );
    assert!(h.get_by_label("Cancel").is_focused(), "round again");
}

#[test]
fn the_page_under_it_does_not_take_clicks() {
    let mut h = page(Theme::default(), vec2(800.0, 600.0));
    h.run();
    open(&mut h);
    let before = h.state().page_clicks;
    let at = h.get_by_label("Open").rect().center();
    h.event(Event::PointerMoved(at));
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
    assert_eq!(
        h.state().page_clicks,
        before,
        "the click went to the dimmed page"
    );
}

#[test]
fn the_answer_that_goes_on_stands_at_the_far_end() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut h = page(Theme::default().direction(direction), vec2(800.0, 600.0));
        h.run();
        open(&mut h);
        let panel = h.get_by_role(Role::Dialog).rect();
        let yes = h.get_by_label("Delete").rect();
        let no = h.get_by_label("Cancel").rect();
        if direction == Direction::Rtl {
            assert!(
                (yes.min.x - (panel.min.x + 20.0)).abs() < 0.5,
                "{yes:?} {panel:?}"
            );
            assert!((no.min.x - (yes.max.x + 10.0)).abs() < 0.5, "{no:?}");
        } else {
            assert!(
                (yes.max.x - (panel.max.x - 20.0)).abs() < 0.5,
                "{yes:?} {panel:?}"
            );
            assert!((no.max.x - (yes.min.x - 10.0)).abs() < 0.5, "{no:?}");
        }
        assert_eq!(yes.height(), 38.0);
        assert!(yes.width() >= 86.0 && no.width() >= 86.0);
        assert!((panel.width() - 420.0).abs() < 0.5);
    }
}

#[test]
fn a_dialog_fits_a_narrow_window() {
    let mut h = page(Theme::default(), vec2(300.0, 500.0));
    h.run();
    open(&mut h);
    let panel = h.get_by_role(Role::Dialog).rect();
    assert!((panel.width() - 268.0).abs() < 0.5, "{panel:?}");
    for label in ["Delete", "Cancel"] {
        let b = h.get_by_label(label).rect();
        assert!(panel.contains_rect(b), "{label} inside: {b:?} {panel:?}");
    }
}

#[test]
fn dialog_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name, which) in [
        (Mode::Dark, Direction::Ltr, "dialog_night", 0),
        (Mode::Light, Direction::Ltr, "dialog_day", 1),
        (Mode::Light, Direction::Rtl, "dialog_day_rtl", 0),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(480.0, 300.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, name: &mut String| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let rtl = look.rtl;
                    let say = |en: &'static str, he: &'static str| if rtl { he } else { en };
                    for i in 0..4 {
                        ui.add(
                            Button::secondary(say("A card behind", "כרטיס מאחור"))
                                .min_width(300.0 - i as f32 * 40.0),
                        );
                    }
                    let d = if which == 0 {
                        Dialog::new(dialog_id())
                            .icon("trash")
                            .title(say("Delete this show?", "למחוק את המופע?"))
                            .text(say(
                                "24 cues and their lights will be removed.",
                                "24 רמזים והתאורה שלהם יימחקו.",
                            ))
                            .text(say("This cannot be undone.", "אי אפשר לבטל את הפעולה."))
                            .danger(true)
                            .confirm(say("Delete", "מחיקה"))
                            .cancel(say("Cancel", "ביטול"))
                    } else {
                        Dialog::new(dialog_id())
                            .icon("edit")
                            .title("Rename show")
                            .text("Shown to the whole team.")
                            .content(
                                TextField::singleline(name)
                                    .label("Show name")
                                    .desired_width(380.0),
                            )
                            .confirm("Save")
                            .cancel("Cancel")
                    };
                    d.show(ui.ctx());
                },
                String::from("Friday night"),
            );
        photophore::overlay::open(&h.ctx, dialog_id());
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
