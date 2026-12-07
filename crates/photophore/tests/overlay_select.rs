//! The select field: a Well that opens a Wash list, a check beside what is chosen.

use egui::accesskit::Role;
use egui::{Key, Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::overlay::Select;
use photophore::theme::{Direction, Mode, Theme};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Gradient {
    Mesh,
    Linear,
    Aurora,
}

struct S {
    value: Gradient,
    changes: usize,
}

fn page(theme: Theme, width: f32) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(500.0, 400.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let layout = if photophore::look(ui).rtl {
                    egui::Layout::right_to_left(egui::Align::TOP)
                } else {
                    egui::Layout::left_to_right(egui::Align::TOP)
                };
                ui.with_layout(layout, |ui| {
                    let r = ui.add(
                        Select::new(&mut s.value)
                            .option(Gradient::Mesh, "Mesh")
                            .option(Gradient::Linear, "Linear")
                            .option(Gradient::Aurora, "Aurora")
                            .label("Gradient")
                            .width(width),
                    );
                    if r.changed() {
                        s.changes += 1;
                    }
                });
            },
            S {
                value: Gradient::Linear,
                changes: 0,
            },
        )
}

#[test]
fn picking_changes_the_value() {
    let mut h = page(Theme::default(), 240.0);
    h.run();
    h.get_by_label("Gradient").click();
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some());
    h.get_by_label("Aurora").click();
    h.run();
    assert_eq!(h.state().value, Gradient::Aurora);
    assert_eq!(h.state().changes, 1);
    assert!(h.query_by_role(Role::Menu).is_none());
}

#[test]
fn the_keyboard_opens_it_at_the_chosen_row() {
    let mut h = page(Theme::default(), 240.0);
    h.run();
    h.get_by_label("Gradient").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(h.query_by_role(Role::Menu).is_some(), "Down opens it");
    // Linear is active: Down goes to Aurora.
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().value, Gradient::Aurora);
    assert!(
        h.get_by_label("Gradient").is_focused(),
        "focus back on the field"
    );
}

#[test]
fn the_list_is_as_wide_as_the_field() {
    let mut h = page(Theme::default(), 300.0);
    h.run();
    let field = h.get_by_label("Gradient").rect();
    assert_eq!(field.width(), 300.0);
    h.get_by_label("Gradient").click();
    h.run();
    let list = h.get_by_role(Role::Menu).rect();
    assert_eq!(list.width(), 300.0);
    assert!(
        (list.top() - field.bottom() - 8.0).abs() < 0.5,
        "8 under it"
    );
}

#[test]
fn it_reads_from_the_right() {
    let mut h = page(Theme::default().direction(Direction::Rtl), 240.0);
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let field = h.get_by_label("Gradient").rect();
    let texts = photophore::record::take(&h.ctx);
    let chosen = texts
        .iter()
        .find(|t| t.text == "Linear")
        .expect("the chosen label");
    assert!(
        (chosen.rect.right() - (field.right() - 14.0)).abs() < 1.0,
        "{:?} in {field:?}",
        chosen.rect
    );
}

#[test]
fn select_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "select_night"),
        (Mode::Light, Direction::Rtl, "select_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(300.0, 230.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, v: &mut usize| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let rtl = look.rtl;
                    let say = |en: &'static str, he: &'static str| if rtl { he } else { en };
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::TOP)
                    } else {
                        egui::Layout::left_to_right(egui::Align::TOP)
                    };
                    ui.with_layout(layout, |ui| {
                        ui.add(
                            Select::new(v)
                                .option(0, say("Mesh", "רשת"))
                                .option(1, say("Linear", "ליניארי"))
                                .option(2, say("Aurora", "זוהר"))
                                .label("Gradient")
                                .width(260.0),
                        );
                    });
                },
                1usize,
            );
        h.run();
        h.get_by_label("Gradient").click();
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
