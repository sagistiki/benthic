//! The 2a review's findings, each pinned by a test.

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, PointerButton, Ui, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photophore::overlay::{Answer, Dialog, Menu, MenuItem, Select, dropdown, open};
use photophore::text::TextField;
use photophore::theme::{Direction, Theme};
use photophore::widgets::Button;

fn click_at(h: &Harness<'_, impl Sized>, at: egui::Pos2) {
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
}

#[derive(Default)]
struct D {
    value: usize,
    answers: Vec<Answer>,
}

#[test]
fn a_select_in_a_dialog_does_not_cancel_it() {
    let id = Id::unique("fix-dialog-select");
    let mut h = Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut D| {
                photophore::install(ui.ctx(), Theme::default());
                if let Some(a) = Dialog::new(id)
                    .title("Gradient")
                    .content(
                        Select::new(&mut s.value)
                            .option(0, "Mesh")
                            .option(1, "Linear")
                            .option(2, "Aurora")
                            .option(3, "Radial")
                            .label("Kind"),
                    )
                    .show(ui.ctx())
                {
                    s.answers.push(a);
                }
            },
            D::default(),
        );
    open(&h.ctx, id);
    h.run();
    h.get_by_label("Kind").click();
    h.run();
    let dialog = h.get_by_role(Role::Dialog).rect();
    let radial = h.get_by_label("Radial").rect();
    assert!(
        radial.top() > dialog.bottom() - 10.0,
        "the row hangs below the dialog: {radial:?} {dialog:?}"
    );
    click_at(&h, radial.center());
    h.run();
    assert_eq!(h.state().value, 3, "picked");
    assert!(h.state().answers.is_empty(), "the dialog was not answered");
    assert!(h.query_by_role(Role::Dialog).is_some(), "still open");
}

#[test]
fn a_click_elsewhere_keeps_its_focus() {
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, s: &mut (String, usize)| {
                photophore::install(ui.ctx(), Theme::default());
                ui.add(TextField::singleline(&mut s.0).label("Name"));
                ui.add(
                    Select::new(&mut s.1)
                        .option(0, "Mesh")
                        .option(1, "Linear")
                        .label("Kind"),
                );
            },
            (String::new(), 0usize),
        );
    h.run();
    h.get_by_label("Kind").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some());
    h.get_by_label("Name").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_none(), "closed");
    assert!(
        h.get_by_label("Name").is_focused(),
        "the field the click went to has the focus"
    );
}

#[test]
fn a_long_list_scrolls_inside_the_window() {
    let mut h = Harness::builder()
        .with_size(vec2(400.0, 600.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, v: &mut usize| {
                photophore::install(ui.ctx(), Theme::default());
                let mut s = Select::new(v).label("Row");
                for i in 0..30 {
                    s = s.option(i, format!("Row {i}"));
                }
                ui.add(s);
            },
            0usize,
        );
    h.run();
    h.get_by_label("Row").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    let panel = h.get_by_role(Role::Menu).rect();
    assert!(
        panel.bottom() <= 592.0 && panel.top() >= 8.0,
        "on screen: {panel:?}"
    );
    h.key_press(Key::End);
    h.run();
    let last = h.get_by_label("Row 29").rect();
    assert!(
        panel.contains_rect(last),
        "the active row is in view: {last:?} {panel:?}"
    );
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), 29);
}

#[test]
fn narrow_dialog_buttons_stack() {
    let id = Id::unique("fix-dialog-narrow");
    let mut h = Harness::builder()
        .with_size(vec2(220.0, 500.0))
        .with_max_steps(64)
        .build_ui(move |ui| {
            photophore::install(ui.ctx(), Theme::default());
            Dialog::new(id)
                .title("Unsaved changes")
                .text("Leave without saving?")
                .confirm("Discard changes")
                .cancel("Keep editing")
                .show(ui.ctx());
        });
    open(&h.ctx, id);
    h.run();
    let panel = h.get_by_role(Role::Dialog).rect();
    for label in ["Discard changes", "Keep editing"] {
        let b = h.get_by_label(label).rect();
        assert!(panel.contains_rect(b), "{label} inside: {b:?} {panel:?}");
    }
}

#[test]
fn hebrew_dialog_words_are_cut_at_their_end() {
    let id = Id::unique("fix-dialog-hebrew");
    let mut h = Harness::builder()
        .with_size(vec2(300.0, 500.0))
        .with_max_steps(64)
        .build_ui(move |ui| {
            photophore::install(ui.ctx(), Theme::default().direction(Direction::Rtl));
            Dialog::new(id)
                .icon("trash")
                .title("למחוק את המופע ואת כל הרמזים והתאורה שלו לתמיד?")
                .confirm("מחיקה")
                .cancel("ביטול")
                .show(ui.ctx());
        });
    open(&h.ctx, id);
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let panel = h.get_by_role(Role::Dialog).rect();
    let texts = photophore::record::take(&h.ctx);
    let title = texts
        .iter()
        .find(|t| t.text.starts_with("למחוק"))
        .expect("the title");
    assert!(title.cut > 0.0, "it is cut");
    assert!(
        (title.rect.right() - (panel.right() - 20.0 - 28.0)).abs() < 1.0,
        "it starts at the right: {:?} {panel:?}",
        title.rect
    );
}

#[test]
fn a_menu_that_shrinks_under_an_open_submenu_does_not_panic() {
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, n: &mut usize| {
                photophore::install(ui.ctx(), Theme::default());
                let r = ui.add(Button::secondary("Recent"));
                let mut m = Menu::new();
                for i in 0..*n {
                    m = m.item(
                        MenuItem::new(format!("File {i}"))
                            .submenu(Menu::new().item(MenuItem::new(format!("Open {i}")))),
                    );
                }
                dropdown(&r, m);
            },
            3usize,
        );
    h.run();
    h.get_by_label("Recent").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    h.key_press(Key::End);
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(
        h.query_by_label("Open 2").is_some(),
        "the last row's submenu is open"
    );
    *h.state_mut() = 1;
    h.run();
    assert!(h.query_by_label("Open 2").is_none());
}

#[test]
fn escape_answers_only_the_top_dialog() {
    let (a, b) = (Id::unique("fix-under"), Id::unique("fix-over"));
    let mut h = Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut Vec<&'static str>| {
                photophore::install(ui.ctx(), Theme::default());
                if Dialog::new(a).title("Under").show(ui.ctx()).is_some() {
                    s.push("under");
                }
                if Dialog::new(b).title("Over").show(ui.ctx()).is_some() {
                    s.push("over");
                }
            },
            Vec::new(),
        );
    open(&h.ctx, a);
    h.run();
    open(&h.ctx, b);
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(*h.state(), vec!["over"]);
    assert!(
        h.query_by_label("Under").is_some(),
        "the one under it stays"
    );
}

#[test]
fn a_menu_left_open_under_a_dialog_closes() {
    let d = Id::unique("fix-dialog-over-menu");
    let mut h = Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, show: &mut bool| {
                photophore::install(ui.ctx(), Theme::default());
                let r = ui.add(Button::secondary("Actions"));
                dropdown(&r, Menu::new().item(MenuItem::new("Delete")));
                if *show {
                    open(ui.ctx(), d);
                    *show = false;
                }
                Dialog::new(d).title("Sure?").show(ui.ctx());
            },
            false,
        );
    h.run();
    h.get_by_label("Actions").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some());
    *h.state_mut() = true;
    h.run();
    assert!(h.query_by_role(Role::Dialog).is_some());
    assert!(
        h.query_by_role(Role::Menu).is_none(),
        "the menu under the dialog closed"
    );
}
