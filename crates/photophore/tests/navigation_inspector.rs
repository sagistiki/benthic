//! The inspector (row 37, Plain): the properties of what is chosen, part of the page, a fine
//! line between it and the work and between its sections, which fold.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::navigation::Inspector;
use photophore::text::{NumberField, Text};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::{Button, Segmented, Slider, Toggle};

const PANEL: Rect = Rect {
    min: pos2(300.0, 0.0),
    max: pos2(576.0, 600.0),
};

struct S {
    x: f64,
    y: f64,
    level: f32,
    sync: bool,
    strobe: bool,
    fill: u8,
    folded: bool,
}

fn panel(theme: Theme) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(600.0, 600.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let mut child = ui.new_child(UiBuilder::new().max_rect(PANEL));
                let folded = s.folded;
                let mut inspector = Inspector::new("light")
                    .head("spotlight", "Light 12", "Moving head")
                    .section("Position", |ui| {
                        ui.horizontal(|ui| {
                            ui.add(NumberField::new(&mut s.x).label("X"));
                            ui.add(NumberField::new(&mut s.y).label("Y"));
                        });
                    })
                    .section("Intensity", |ui| {
                        ui.add(Slider::new(&mut s.level, 0.0..=1.0).label("Intensity"));
                    })
                    .section("Behaviour", |ui| {
                        ui.add(Toggle::new(&mut s.sync).label("Sync to the music"));
                        ui.add(Toggle::new(&mut s.strobe).label("Strobe"));
                        ui.add(
                            Segmented::new(&mut s.fill)
                                .item(0, "Mesh")
                                .item(1, "Linear")
                                .item(2, "Aurora"),
                        );
                    });
                if folded {
                    inspector = inspector.section_folded("Advanced", |ui| {
                        ui.add(Button::secondary("Hidden"));
                    });
                }
                inspector.show(&mut child);
            },
            S {
                x: 248.0,
                y: 96.0,
                level: 0.62,
                sync: true,
                strobe: false,
                fill: 1,
                folded: false,
            },
        )
}

fn rect_of(h: &Harness<'_, S>, label: &str) -> Rect {
    h.get_by_role_and_label(Role::Label, label).rect()
}

#[test]
fn the_head_and_sections_are_where_the_board_has_them() {
    let mut h = panel(Theme::default());
    h.run();
    let title = rect_of(&h, "Light 12");
    assert!(
        (title.left() - (PANEL.left() + 16.0 + 32.0 + 10.0)).abs() < 1.0,
        "the title after the tile: {title:?}"
    );
    assert!((title.center().y - (PANEL.top() + 14.0 + 8.0)).abs() < 2.0);
    let detail = rect_of(&h, "Moving head");
    assert!(detail.top() > title.top());
    let first = rect_of(&h, "Position");
    assert!(
        (first.center().y - (PANEL.top() + 14.0 + 32.0 + 14.0 + 18.0)).abs() < 2.0,
        "the first section's title: {first:?}"
    );
    assert!((first.left() - (PANEL.left() + 16.0)).abs() < 1.0);
}

fn press(h: &mut Harness<'static, S>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).click();
    h.run();
}

#[test]
fn a_chevron_folds_its_section() {
    let mut h = panel(Theme::default());
    h.run();
    assert!(h.query_by_label("Strobe").is_some());
    press(&mut h, "Behaviour");
    assert!(h.query_by_label("Strobe").is_none(), "folded");
    press(&mut h, "Behaviour");
    assert!(h.query_by_label("Strobe").is_some(), "open again");
}

#[test]
fn a_folded_section_takes_nothing() {
    let mut h = panel(Theme::default());
    h.state_mut().folded = true;
    h.run();
    assert!(
        h.query_by_label("Hidden").is_none(),
        "not drawn while folded"
    );
    // The keyboard reaches the chevron, and Space opens it.
    for _ in 0..40 {
        h.event(Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        h.step();
        let advanced = h.get_by_role_and_label(Role::Button, "Advanced");
        if egui_kittest::kittest::NodeT::accesskit_node(&advanced).is_focused() {
            break;
        }
    }
    for pressed in [true, false] {
        h.event(Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    h.run();
    assert!(h.query_by_label("Hidden").is_some(), "Space opens it");
}

#[test]
fn in_hebrew_the_inspector_turns_over() {
    let mut h = panel(Theme::default().direction(Direction::Rtl));
    h.run();
    let title = rect_of(&h, "Light 12");
    assert!(
        (title.right() - (PANEL.right() - 16.0 - 32.0 - 10.0)).abs() < 1.0,
        "the title before the tile, from the right: {title:?}"
    );
    let first = rect_of(&h, "Position");
    assert!((first.right() - (PANEL.right() - 16.0)).abs() < 1.0);
}

#[test]
fn inspectors_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "inspector_night"),
        (Mode::Light, Direction::Rtl, "inspector_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(276.0, 420.0))
            .with_step_dt(1.0 / 60.0)
            .with_max_steps(120)
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut S| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    Inspector::new("light")
                        .head("spotlight", "Light 12", "Moving head")
                        .section("Position", |ui| {
                            ui.horizontal(|ui| {
                                ui.add(NumberField::new(&mut s.x).label("X"));
                                ui.add(NumberField::new(&mut s.y).label("Y"));
                            });
                        })
                        .section("Intensity", |ui| {
                            ui.add(Slider::new(&mut s.level, 0.0..=1.0).label("Intensity"));
                        })
                        .section("Behaviour", |ui| {
                            ui.add(Toggle::new(&mut s.sync).label("Sync to the music"));
                            ui.add(Toggle::new(&mut s.strobe).label("Strobe"));
                        })
                        .show(ui);
                    let _ = Text::new("");
                },
                S {
                    x: 248.0,
                    y: 96.0,
                    level: 0.62,
                    sync: true,
                    strobe: false,
                    fill: 1,
                    folded: false,
                },
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---- After the review of 4c ----

#[test]
fn a_chevron_says_if_its_section_is_open() {
    let mut h = panel(Theme::default());
    h.run();
    let expanded = |h: &Harness<'_, S>| {
        h.get_by_role_and_label(Role::Button, "Behaviour")
            .accesskit_node()
            .data()
            .is_expanded()
    };
    assert_eq!(expanded(&h), Some(true));
    press(&mut h, "Behaviour");
    assert_eq!(expanded(&h), Some(false));
}

#[test]
fn the_chevrons_and_more_are_where_the_board_has_them() {
    // The chevron's middle 23 in from the end, the "more" button's 24; a target of 24 or more.
    let mut h = panel(Theme::default());
    h.run();
    let chevron = h.get_by_role_and_label(Role::Button, "Position").rect();
    assert!(
        (chevron.center().x - (PANEL.right() - 23.0)).abs() < 1.0,
        "{chevron:?}"
    );
    assert!(chevron.width() >= 24.0 && chevron.height() >= 24.0);
    let mut h = long(Theme::default(), true);
    h.run();
    let more = h.get_by_role_and_label(Role::Button, "More").rect();
    assert!(
        (more.center().x - (PANEL.right() - 24.0)).abs() < 1.0,
        "{more:?}"
    );
}

struct L {
    with_position: bool,
}

fn long(theme: Theme, with_position: bool) -> Harness<'static, L> {
    Harness::builder()
        .with_size(vec2(600.0, 600.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, l: &mut L| {
                photophore::install(ui.ctx(), theme);
                let mut child = ui.new_child(UiBuilder::new().max_rect(PANEL));
                let mut inspector = Inspector::new("long")
                    .head(
                        "spotlight",
                        "A light with a name far too long for the panel it is in",
                        "Moving head",
                    )
                    .more("More");
                if l.with_position {
                    inspector = inspector.section("Position", |ui| {
                        ui.add(Button::secondary("Here"));
                    });
                }
                inspector
                    .section(
                        "A section title far too long to fit beside its chevron",
                        |ui| {
                            ui.add(Button::secondary("Inside"));
                        },
                    )
                    .show(&mut child);
            },
            L { with_position },
        )
}

#[test]
fn long_titles_are_cut_and_told() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut h = long(Theme::default().direction(direction), true);
        h.run();
        photophore::record::start(&h.ctx);
        h.run();
        let lines = photophore::record::take(&h.ctx);
        for start in ["A light with", "A section title"] {
            let line = lines
                .iter()
                .find(|l| l.text.starts_with(start))
                .unwrap_or_else(|| panic!("{start} recorded"));
            assert!(line.cut > 0.0, "{direction:?}: {start} is cut");
        }
        // The words stop before the buttons at the end.
        let more = h.get_by_role_and_label(Role::Button, "More").rect();
        let title = h
            .get_by_role_and_label(
                Role::Label,
                "A light with a name far too long for the panel it is in",
            )
            .rect();
        assert!(
            title.intersect(more).width() <= 0.0 || !title.intersects(more),
            "{direction:?}: {title:?} under {more:?}"
        );
    }
}

#[test]
fn folds_stay_with_their_section() {
    // A section that comes and goes before another does not move the other's fold to it.
    let mut h = long(Theme::default(), true);
    h.run();
    h.get_by_role_and_label(
        Role::Button,
        "A section title far too long to fit beside its chevron",
    )
    .click();
    h.run();
    assert!(h.query_by_label("Inside").is_none(), "folded");
    assert!(h.query_by_label("Here").is_some());
    h.state_mut().with_position = false;
    h.run();
    assert!(h.query_by_label("Inside").is_none(), "still folded");
    h.state_mut().with_position = true;
    h.run();
    assert!(h.query_by_label("Here").is_some(), "Position still open");
    assert!(h.query_by_label("Inside").is_none());
}
