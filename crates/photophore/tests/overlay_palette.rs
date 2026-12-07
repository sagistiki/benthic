//! The command palette, as Bare: what you type is written large on the panel itself.

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::overlay::{Command, CommandPalette, Menu, MenuItem, dropdown};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Button;

fn id() -> Id {
    Id::unique("palette-test")
}

fn commands<'a>(p: CommandPalette<'a>, hebrew: bool) -> CommandPalette<'a> {
    if hebrew {
        p.command(
            Command::new("save", "שמירת מופע")
                .icon("check")
                .shortcut("S")
                .group("פעולות"),
        )
        .command(
            Command::new("export", "ייצוא מופע")
                .icon("upload")
                .shortcut("E")
                .group("פעולות"),
        )
        .command(
            Command::new("settings", "הגדרות")
                .icon("settings")
                .group("מעבר"),
        )
    } else {
        p.command(
            Command::new("save", "Save show")
                .icon("check")
                .shortcut("S")
                .group("Actions"),
        )
        .command(
            Command::new("copy", "Save as a copy")
                .icon("copy")
                .group("Actions"),
        )
        .command(
            Command::new("export", "Export show")
                .icon("upload")
                .shortcut("E")
                .group("Actions"),
        )
        .command(
            Command::new("scenes", "Saved scenes")
                .icon("layers")
                .group("Go to"),
        )
        .command(
            Command::new("settings", "Settings")
                .icon("settings")
                .group("Go to"),
        )
    }
}

fn page(theme: Theme, hebrew: bool) -> Harness<'static, Vec<String>> {
    Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, picked: &mut Vec<String>| {
                photophore::install(ui.ctx(), theme);
                let r = ui.add(Button::secondary("Actions"));
                dropdown(&r, Menu::new().item(MenuItem::new("Rename")));
                if let Some(p) = commands(CommandPalette::new(id()), hebrew).show(ui.ctx()) {
                    picked.push(p);
                }
            },
            Vec::new(),
        )
}

fn cmd_k(h: &mut Harness<'_, Vec<String>>) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run();
}

#[test]
fn cmd_k_opens_and_typing_filters() {
    let mut h = page(Theme::default(), false);
    h.run();
    assert!(h.query_by_role(Role::Dialog).is_none());
    cmd_k(&mut h);
    assert!(h.query_by_role(Role::Dialog).is_some(), "open");
    assert!(h.query_by_label("Settings").is_some(), "all, before typing");
    h.event(Event::Text("sav".into()));
    h.run();
    assert!(h.query_by_label("Save show").is_some());
    assert!(h.query_by_label("Save as a copy").is_some());
    assert!(h.query_by_label("Saved scenes").is_some());
    assert!(h.query_by_label("Settings").is_none(), "filtered out");
    assert!(h.query_by_label("Export show").is_none());
    cmd_k(&mut h);
    assert!(
        h.query_by_role(Role::Dialog).is_none(),
        "Cmd+K again closes"
    );
}

#[test]
fn the_keyboard_picks() {
    let mut h = page(Theme::default(), false);
    h.run();
    cmd_k(&mut h);
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().as_slice(), ["copy".to_string()]);
    assert!(
        h.query_by_role(Role::Dialog).is_none(),
        "closed after a pick"
    );
    cmd_k(&mut h);
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_role(Role::Dialog).is_none(), "Escape closes");
    assert_eq!(h.state().len(), 1);
}

#[test]
fn hebrew_finds_hebrew() {
    let mut h = page(Theme::default().direction(Direction::Rtl), true);
    h.run();
    cmd_k(&mut h);
    photophore::record::start(&h.ctx);
    h.event(Event::Text("שמ".into()));
    h.run();
    assert!(h.query_by_label("שמירת מופע").is_some());
    assert!(h.query_by_label("ייצוא מופע").is_none());
    let panel = h.get_by_role(Role::Dialog).rect();
    let texts = photophore::record::take(&h.ctx);
    let typed = texts
        .iter()
        .rev()
        .find(|t| t.text == "שמ")
        .expect("the query");
    assert!(
        (typed.rect.right() - (panel.right() - 48.0)).abs() < 1.0,
        "from the right: {:?} {panel:?}",
        typed.rect
    );
}

#[test]
fn nothing_found() {
    let mut h = page(Theme::default(), false);
    h.run();
    cmd_k(&mut h);
    photophore::record::start(&h.ctx);
    h.event(Event::Text("zzz".into()));
    h.run();
    let texts = photophore::record::take(&h.ctx);
    assert!(texts.iter().any(|t| t.text == "Nothing found"));
    h.key_press(Key::Enter);
    h.run();
    assert!(h.state().is_empty(), "Enter picks nothing");
}

#[test]
fn the_palette_closes_an_open_menu() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.get_by_label("Actions").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some());
    cmd_k(&mut h);
    assert!(h.query_by_role(Role::Menu).is_none(), "the menu closed");
    assert!(h.query_by_role(Role::Dialog).is_some());
}

#[test]
fn palette_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name, hebrew, typed) in [
        (Mode::Dark, Direction::Ltr, "palette_night", false, "sav"),
        (Mode::Light, Direction::Rtl, "palette_day_rtl", true, "שמ"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(640.0, 480.0))
            .with_pixels_per_point(1.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                commands(CommandPalette::new(id()), hebrew).show(ui.ctx());
            });
        photophore::overlay::open(&h.ctx, id());
        h.run();
        h.event(Event::Text(typed.into()));
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
