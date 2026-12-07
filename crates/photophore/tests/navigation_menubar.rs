//! The menu bar, as Plain: words on the page over a fine line; the open one washed.

use egui::accesskit::Role;
use egui::{Event, Key, Ui, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::navigation::MenuBar;
use photophore::overlay::{Menu, MenuItem};
use photophore::theme::{Direction, Mode, Theme};

fn bar(rtl: bool) -> MenuBar<'static> {
    let (file, edit, view) = if rtl {
        ("קובץ", "עריכה", "תצוגה")
    } else {
        ("File", "Edit", "View")
    };
    MenuBar::new()
        .menu(
            file,
            Menu::new()
                .item(MenuItem::new(if rtl { "חדש" } else { "New" }).id("new"))
                .item(MenuItem::new(if rtl { "פתיחה" } else { "Open" }).id("open")),
        )
        .menu(
            edit,
            Menu::new()
                .item(
                    MenuItem::new(if rtl { "ביטול" } else { "Undo" })
                        .id("undo")
                        .icon("undo")
                        .shortcut("Z"),
                )
                .item(
                    MenuItem::new(if rtl { "חזרה" } else { "Redo" })
                        .id("redo")
                        .icon("redo"),
                )
                .item(
                    MenuItem::new(if rtl { "העתקה" } else { "Copy" })
                        .id("copy")
                        .icon("copy")
                        .shortcut("C"),
                ),
        )
        .menu(
            view,
            Menu::new().item(MenuItem::new(if rtl { "הגדלה" } else { "Zoom in" }).id("zoom")),
        )
}

fn page(theme: Theme) -> Harness<'static, Vec<String>> {
    let rtl = theme.direction == Direction::Rtl;
    Harness::builder()
        .with_size(vec2(600.0, 360.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, picked: &mut Vec<String>| {
                photophore::install(ui.ctx(), theme);
                if let Some(p) = bar(rtl).show(ui) {
                    picked.push(p);
                }
            },
            Vec::new(),
        )
}

fn title<'a>(h: &'a Harness<'_, Vec<String>>, l: &'a str) -> egui_kittest::Node<'a> {
    h.get_by_role_and_label(Role::MenuItem, l)
}

#[test]
fn a_click_opens_and_a_row_is_chosen() {
    let mut h = page(Theme::default());
    h.run();
    assert!(h.query_by_label("Undo").is_none());
    title(&h, "Edit").click();
    h.run();
    assert_eq!(
        title(&h, "Edit").accesskit_node().data().is_expanded(),
        Some(true)
    );
    let menu = h.get_by_role(Role::Menu).rect();
    let edit = title(&h, "Edit").rect();
    let strip_bottom = 36.0 + h.get_by_role(Role::MenuBar).rect().top();
    assert!((menu.top() - (strip_bottom + 6.0)).abs() < 0.5, "{menu:?}");
    assert!((menu.left() - edit.left()).abs() < 0.5);
    assert!(menu.width() >= 210.0);
    h.get_by_label("Copy").click();
    h.run();
    assert_eq!(h.state().as_slice(), ["copy".to_string()]);
    assert!(h.query_by_label("Copy").is_none(), "closed");
}

#[test]
fn titles_stand_4_apart_from_the_start() {
    let mut h = page(Theme::default());
    h.run();
    let strip = h.get_by_role(Role::MenuBar).rect();
    let (f, e) = (title(&h, "File").rect(), title(&h, "Edit").rect());
    assert!((f.left() - (strip.left() + 8.0)).abs() < 0.5, "{f:?}");
    assert!((e.left() - f.right() - 4.0).abs() < 0.5);
    assert!((f.height() - 26.0).abs() < 0.5 && (f.top() - (strip.top() + 5.0)).abs() < 0.5);
    assert!((strip.height() - 36.0).abs() < 0.5);
}

#[test]
fn arrows_cross_the_bar() {
    let mut h = page(Theme::default());
    h.run();
    title(&h, "File").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(h.query_by_label("New").is_some(), "Enter opens");
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(h.query_by_label("Undo").is_some(), "Right: the next menu");
    assert!(h.query_by_label("New").is_none());
    h.key_press(Key::ArrowLeft);
    h.run();
    h.key_press(Key::ArrowLeft);
    h.run();
    assert!(
        h.query_by_label("Zoom in").is_some(),
        "Left from the first wraps"
    );
}

#[test]
fn arrows_cross_the_bar_the_other_way_in_hebrew() {
    let mut h = page(Theme::default().direction(Direction::Rtl));
    h.run();
    let (f, e) = (title(&h, "קובץ").rect(), title(&h, "עריכה").rect());
    assert!(e.right() < f.left(), "from the right");
    title(&h, "קובץ").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    h.key_press(Key::ArrowLeft);
    h.run();
    assert!(
        h.query_by_label("ביטול").is_some(),
        "Left: the next menu in Hebrew"
    );
}

#[test]
fn hovering_another_title_moves_the_menu() {
    let mut h = page(Theme::default());
    h.run();
    title(&h, "File").click();
    h.run();
    let at = title(&h, "View").rect().center();
    h.event(Event::PointerMoved(pos2(at.x, at.y)));
    h.run();
    assert!(h.query_by_label("Zoom in").is_some());
    assert!(h.query_by_label("New").is_none());
}

#[test]
fn escape_returns_the_focus() {
    let mut h = page(Theme::default());
    h.run();
    title(&h, "Edit").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(h.query_by_label("Undo").is_some());
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_label("Undo").is_none());
    assert!(title(&h, "Edit").is_focused());
}

#[test]
fn menubar_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "menubar_night"),
        (Mode::Light, Direction::Rtl, "menubar_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(420.0, 240.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui(move |ui: &mut Ui| {
                let theme = Theme::default().mode(mode).direction(direction);
                photophore::install(ui.ctx(), theme);
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let _ = bar(rtl).show(ui);
            });
        h.run();
        let edit = if rtl { "עריכה" } else { "Edit" };
        h.get_by_role_and_label(Role::MenuItem, edit).click();
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn arrows_win_over_a_resting_pointer() {
    let mut h = page(Theme::default());
    h.run();
    title(&h, "File").click();
    h.run();
    assert!(h.query_by_label("New").is_some());
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(h.query_by_label("Undo").is_some(), "Right moved on");
    assert!(
        h.query_by_label("New").is_none(),
        "the pointer resting on File did not bring it back"
    );
}
