//! Where floating things meet (phase 2's closing review): focus going back to what opened a
//! modal thing, and a popover beside a dialog or inside a sheet.

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, PointerButton, Pos2, Ui, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photophore::overlay::{
    Answer, Command, CommandPalette, Dialog, Menu, MenuItem, Popover, Sheet, dropdown, open,
    open_from, popover_id,
};
use photophore::theme::Theme;
use photophore::widgets::Button;

fn click_at(h: &Harness<'_, impl Sized>, at: Pos2) {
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

fn harness<S: 'static>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(64)
        .build_ui_state(ui, state)
}

#[test]
fn the_focus_returns_to_the_opener_of_a_dialog() {
    let id = Id::unique("join-dialog");
    let mut h = harness(Vec::<Answer>::new(), move |ui, answers| {
        photophore::install(ui.ctx(), Theme::default());
        let r = ui.add(Button::secondary("Open"));
        if r.clicked() {
            open_from(ui.ctx(), id, r.id);
        }
        if let Some(a) = Dialog::new(id)
            .title("Discard?")
            .confirm("Discard")
            .cancel("Keep")
            .show(ui.ctx())
        {
            answers.push(a);
        }
    });
    h.run();
    h.get_by_label("Open").click();
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().as_slice(), [Answer::Cancel]);
    assert!(h.get_by_label("Open").is_focused(), "after Escape");
    h.get_by_label("Open").click();
    h.run();
    h.get_by_label("Keep").click();
    h.run();
    assert!(h.get_by_label("Open").is_focused(), "after Cancel");
}

#[test]
fn the_focus_returns_to_the_opener_of_a_sheet() {
    let id = Id::unique("join-sheet");
    let mut h = harness((), move |ui, _| {
        photophore::install(ui.ctx(), Theme::default());
        let r = ui.add(Button::secondary("Filters"));
        if r.clicked() {
            open_from(ui.ctx(), id, r.id);
        }
        Sheet::new(id).title("Sheet").show(ui.ctx(), |_| {});
    });
    h.run();
    h.get_by_label("Filters").click();
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert!(h.get_by_label("Filters").is_focused());
}

fn commands(p: CommandPalette<'_>) -> CommandPalette<'_> {
    p.command(Command::new("save", "Save show"))
        .command(Command::new("delete", "Delete show"))
}

#[test]
fn the_palette_drawn_first_still_gives_the_focus_back() {
    let id = Id::unique("join-palette-first");
    let mut h = harness((), move |ui, _| {
        photophore::install(ui.ctx(), Theme::default());
        commands(CommandPalette::new(id)).show(ui.ctx());
        ui.add(Button::secondary("Actions"));
    });
    h.run();
    h.get_by_label("Actions").focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert!(h.get_by_label("Actions").is_focused());
}

#[test]
fn the_palette_over_a_menu_gives_the_focus_to_the_menus_opener() {
    let id = Id::unique("join-palette-menu");
    let mut h = harness((), move |ui, _| {
        photophore::install(ui.ctx(), Theme::default());
        let r = ui.add(Button::secondary("Actions"));
        dropdown(&r, Menu::new().item(MenuItem::new("Rename")));
        commands(CommandPalette::new(id)).show(ui.ctx());
    });
    h.run();
    h.get_by_label("Actions").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some());
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert!(h.get_by_label("Actions").is_focused());
}

#[test]
fn a_command_that_opens_a_dialog_keeps_the_dialogs_focus() {
    let (palette, dialog) = (
        Id::unique("join-palette-cmd"),
        Id::unique("join-dialog-cmd"),
    );
    let mut h = harness((), move |ui, _| {
        photophore::install(ui.ctx(), Theme::default());
        let opener = ui.add(Button::secondary("Actions"));
        Dialog::new(dialog)
            .title("Delete this show?")
            .confirm("Delete")
            .cancel("Cancel")
            .danger(true)
            .show(ui.ctx());
        if commands(CommandPalette::new(palette))
            .show(ui.ctx())
            .as_deref()
            == Some("delete")
        {
            open_from(ui.ctx(), dialog, opener.id);
        }
    });
    h.run();
    h.get_by_label("Actions").focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run();
    h.event(Event::Text("Delete".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(
        h.query_by_label("Delete this show?").is_some(),
        "the dialog is open"
    );
    assert!(
        h.get_by_label("Cancel").is_focused(),
        "its safe answer has the focus"
    );
}

#[test]
fn escape_answers_the_dialog_over_a_popover() {
    let dialog = Id::unique("join-dialog-over-popover");
    let mut h = harness(Vec::<Answer>::new(), move |ui, answers| {
        photophore::install(ui.ctx(), Theme::default());
        let r = ui.add(Button::secondary("Share"));
        let mut delete = None;
        Popover::new().label("Share link").show(&r, |ui| {
            let d = ui.add(Button::secondary("Delete…"));
            if d.clicked() {
                delete = Some(d.id);
            }
        });
        if let Some(opener) = delete {
            open_from(ui.ctx(), dialog, opener);
        }
        if let Some(a) = Dialog::new(dialog)
            .title("Delete?")
            .confirm("Delete")
            .cancel("Keep")
            .show(ui.ctx())
        {
            answers.push(a);
        }
    });
    h.run();
    h.get_by_label("Share").click();
    h.run();
    h.get_by_label("Delete…").click();
    h.run();
    assert!(
        h.get_by_label("Keep").is_focused(),
        "the dialog has the focus"
    );
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(
        h.state().as_slice(),
        [Answer::Cancel],
        "one Escape answers the dialog"
    );
}

#[test]
fn a_press_in_the_sheet_closes_its_popover() {
    let sheet = Id::unique("join-sheet-popover");
    let mut h = harness((), move |ui, _| {
        photophore::install(ui.ctx(), Theme::default());
        if ui.ctx().cumulative_frame_nr() == 0 {
            open(ui.ctx(), sheet);
        }
        Sheet::new(sheet).title("Filters").show(ui.ctx(), |ui| {
            let r = ui.add(Button::secondary("Share"));
            if ui.ctx().cumulative_frame_nr() == 2 {
                open(ui.ctx(), popover_id(&r));
            }
            Popover::new().label("Share link").show(&r, |ui| {
                ui.add(Button::secondary("Copy link"));
            });
        });
    });
    for _ in 0..6 {
        h.step();
    }
    h.run();
    assert!(h.query_by_label("Copy link").is_some(), "open");
    let sheet_rect = h.get_by_role(Role::Dialog).rect();
    click_at(&h, pos2(sheet_rect.center().x, sheet_rect.bottom() - 30.0));
    h.run();
    assert!(
        h.query_by_label("Copy link").is_none(),
        "a press elsewhere in the sheet closes it"
    );
}
