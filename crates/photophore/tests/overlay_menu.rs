//! Menus, as Wash: opened by a button or a right click, driven by pointer and keyboard.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Ui, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::overlay::{Menu, MenuItem, context_menu, dropdown, is_open};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Button;

#[derive(Default)]
struct S {
    picked: Option<String>,
    draw_button: bool,
}

fn actions() -> Menu {
    Menu::new()
        .item(MenuItem::new("Rename").icon("edit").shortcut("R"))
        .item(
            MenuItem::new("Duplicate")
                .id("duplicate")
                .icon("copy")
                .shortcut("D"),
        )
        .item(
            MenuItem::new("Share").icon("share").submenu(
                Menu::new()
                    .item(MenuItem::new("Copy link"))
                    .item(MenuItem::new("Email")),
            ),
        )
        .separator()
        .item(MenuItem::new("Lock").icon("lock").enabled(false))
        .item(MenuItem::new("Delete").icon("trash").danger(true))
}

fn page(theme: Theme, menu: fn() -> Menu) -> Harness<'static, S> {
    Harness::builder()
        .with_max_steps(64)
        .with_size(vec2(600.0, 500.0))
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                if s.draw_button {
                    // (A page in Hebrew starts from the right.)
                    let layout = if photophore::look(ui).rtl {
                        egui::Layout::right_to_left(egui::Align::TOP)
                    } else {
                        egui::Layout::left_to_right(egui::Align::TOP)
                    };
                    ui.with_layout(layout, |ui| {
                        let r = ui.add(Button::secondary("Actions"));
                        if let Some(id) = dropdown(&r, menu()) {
                            s.picked = Some(id);
                        }
                    });
                }
            },
            S {
                draw_button: true,
                ..Default::default()
            },
        )
}

#[test]
fn a_click_opens_and_a_pick_returns_its_id() {
    let mut h = page(Theme::default(), actions);
    h.run();
    assert!(h.query_by_role(Role::Menu).is_none());
    h.get_by_label("Actions").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some(), "open");
    h.get_by_label("Duplicate").click();
    h.run();
    assert_eq!(h.state().picked.as_deref(), Some("duplicate"));
    assert!(h.query_by_role(Role::Menu).is_none(), "closed after a pick");
}

#[test]
fn the_keyboard_walks_skips_and_wraps() {
    fn three() -> Menu {
        Menu::new()
            .item(MenuItem::new("Rename"))
            .item(MenuItem::new("Lock").enabled(false))
            .item(MenuItem::new("Delete"))
    }
    let mut h = page(Theme::default(), three);
    h.run();
    h.get_by_label("Actions").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some(), "Enter opens it");
    // Opened by the keyboard, the first row is active.
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(
        h.state().picked.as_deref(),
        Some("Rename"),
        "Down from Delete wraps to Rename"
    );
}

#[test]
fn a_letter_jumps_to_its_row() {
    fn three() -> Menu {
        Menu::new()
            .item(MenuItem::new("Rename"))
            .item(MenuItem::new("Share"))
            .item(MenuItem::new("Delete"))
    }
    let mut h = page(Theme::default(), three);
    h.run();
    h.get_by_label("Actions").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    h.event(Event::Text("d".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().picked.as_deref(), Some("Delete"));
}

#[test]
fn escape_closes_and_focus_returns() {
    let mut h = page(Theme::default(), actions);
    h.run();
    h.get_by_label("Actions").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some());
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_role(Role::Menu).is_none());
    assert!(h.get_by_label("Actions").is_focused());
}

fn menus(h: &Harness<'_, S>) -> Vec<egui::Rect> {
    let mut rects: Vec<egui::Rect> = h.query_all_by_role(Role::Menu).map(|n| n.rect()).collect();
    rects.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
    rects
}

#[test]
fn submenus_open_toward_the_reading_end() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut h = page(Theme::default().direction(direction), actions);
        h.run();
        h.get_by_label("Actions").focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
        // Rename, Duplicate, Share.
        h.key_press(Key::ArrowDown);
        h.run();
        h.key_press(Key::ArrowDown);
        h.run();
        let forward = if direction == Direction::Rtl {
            Key::ArrowLeft
        } else {
            Key::ArrowRight
        };
        let back = if direction == Direction::Rtl {
            Key::ArrowRight
        } else {
            Key::ArrowLeft
        };
        h.key_press(forward);
        h.run();
        let m = menus(&h);
        assert_eq!(m.len(), 2, "{direction:?}: the submenu is open");
        let main = h.get_by_label("Rename").rect();
        let sub = h.get_by_label("Copy link").rect();
        if direction == Direction::Rtl {
            assert!(sub.max.x <= main.min.x, "to the left: {sub:?} {main:?}");
        } else {
            assert!(sub.min.x >= main.max.x, "to the right: {sub:?} {main:?}");
        }
        h.key_press(back);
        h.run();
        assert_eq!(
            menus(&h).len(),
            1,
            "{direction:?}: the other arrow closes it"
        );
    }
}

#[test]
fn opening_another_menu_closes_the_first() {
    let mut h = Harness::builder()
        .with_max_steps(64)
        .with_size(vec2(600.0, 500.0))
        .build_ui(|ui| {
            photophore::install(ui.ctx(), Theme::default());
            ui.horizontal(|ui| {
                let a = ui.add(Button::secondary("First"));
                dropdown(&a, Menu::new().item(MenuItem::new("One")));
                let b = ui.add(Button::secondary("Second"));
                dropdown(&b, Menu::new().item(MenuItem::new("Two")));
            });
        });
    h.run();
    h.get_by_label("First").click();
    h.run();
    assert!(h.query_by_label("One").is_some());
    h.get_by_label("Second").click();
    h.run();
    assert!(h.query_by_label("One").is_none(), "the first closed");
    assert!(h.query_by_label("Two").is_some());
    assert_eq!(h.query_all_by_role(Role::Menu).count(), 1);
}

#[test]
fn a_long_label_is_cut_inside_the_window() {
    let long = "a".repeat(600);
    let mut h = Harness::builder()
        .with_max_steps(64)
        .with_size(vec2(400.0, 300.0))
        .build_ui(move |ui| {
            photophore::install(ui.ctx(), Theme::default());
            let r = ui.add(Button::secondary("Open"));
            dropdown(&r, Menu::new().item(MenuItem::new(long.clone())));
        });
    h.run();
    photophore::record::start(&h.ctx);
    h.get_by_label("Open").click();
    h.run();
    let panel = h.get_by_role(Role::Menu).rect();
    assert!(panel.width() <= 384.0 && panel.max.x <= 392.0, "{panel:?}");
    let texts = photophore::record::take(&h.ctx);
    let row = texts
        .iter()
        .find(|t| t.text.starts_with("aaaa"))
        .expect("recorded");
    assert!(row.cut > 0.0, "cut, not spilled: {}", row.cut);
}

#[test]
fn a_menu_whose_anchor_is_gone_closes() {
    let mut h = page(Theme::default(), actions);
    h.run();
    h.get_by_label("Actions").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some());
    h.state_mut().draw_button = false;
    h.run();
    h.state_mut().draw_button = true;
    h.run();
    assert!(
        h.query_by_role(Role::Menu).is_none(),
        "closed, not shown again"
    );
}

#[test]
fn a_right_click_opens_at_the_pointer() {
    #[derive(Default)]
    struct Picked(Option<String>);
    let mut h = Harness::builder()
        .with_max_steps(64)
        .with_size(vec2(600.0, 500.0))
        .build_ui_state(
            |ui: &mut Ui, s: &mut Picked| {
                photophore::install(ui.ctx(), Theme::default());
                let (_, r) = ui.allocate_exact_size(vec2(400.0, 300.0), egui::Sense::click());
                if let Some(id) = context_menu(&r, Menu::new().item(MenuItem::new("Paste"))) {
                    s.0 = Some(id);
                }
            },
            Picked::default(),
        );
    h.run();
    let at = pos2(150.0, 90.0);
    h.event(Event::PointerMoved(at));
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Secondary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Secondary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
    let panel = h.get_by_role(Role::Menu).rect();
    assert!((panel.min - at).length() <= 2.0, "{panel:?}");
    h.get_by_label("Paste").click();
    h.run();
    assert_eq!(h.state().0.as_deref(), Some("Paste"));
    assert!(!is_open(&h.ctx, egui::Id::unique("nothing")));
}

#[test]
fn menus_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "menus_night"),
        (Mode::Light, Direction::Ltr, "menus_day"),
        (Mode::Light, Direction::Rtl, "menus_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_max_steps(64)
            .with_size(vec2(320.0, 330.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let say = |en: &'static str, he: &'static str| if rtl { he } else { en };
                let layout = if rtl {
                    egui::Layout::right_to_left(egui::Align::TOP)
                } else {
                    egui::Layout::left_to_right(egui::Align::TOP)
                };
                let r = ui
                    .with_layout(layout, |ui| {
                        ui.add(Button::secondary(say("Actions", "פעולות")))
                    })
                    .inner;
                dropdown(
                    &r,
                    Menu::new()
                        .item(
                            MenuItem::new(say("Rename", "שינוי שם"))
                                .icon("edit")
                                .shortcut("R"),
                        )
                        .item(
                            MenuItem::new(say("Duplicate", "שכפול"))
                                .icon("copy")
                                .shortcut("D"),
                        )
                        .item(
                            MenuItem::new(say("Share", "שיתוף"))
                                .icon("share")
                                .submenu(Menu::new().item(MenuItem::new("x"))),
                        )
                        .item(MenuItem::new(say("Linear", "ליניארי")).checked(true))
                        .separator()
                        .item(
                            MenuItem::new(say("Lock", "נעילה"))
                                .icon("lock")
                                .enabled(false),
                        )
                        .item(
                            MenuItem::new(say("Delete", "מחיקה"))
                                .icon("trash")
                                .danger(true),
                        ),
                );
            });
        h.run();
        let label = if rtl { "פעולות" } else { "Actions" };
        h.get_by_label(label).click();
        h.run();
        let dup = if rtl { "שכפול" } else { "Duplicate" };
        h.get_by_label(dup).hover();
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
