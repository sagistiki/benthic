//! The toolbar: Plain by default, Floating as the option; tools as icons, the one in use tinted.

use egui::accesskit::Role;
use egui::{Rect, Ui, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::layout::{Space, Spacer};
use photophore::navigation::{ToolButton, ToolSeparator, Toolbar, ToolbarLook};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Button;

#[test]
fn a_tool_button_is_a_named_button_with_its_state() {
    let mut h = Harness::builder()
        .with_max_steps(64)
        .with_size(vec2(300.0, 200.0))
        .build_ui_state(
            |ui: &mut Ui, clicks: &mut usize| {
                photophore::install(ui.ctx(), Theme::default());
                if ui
                    .add(ToolButton::new("cursor", "Select").chosen(true))
                    .clicked()
                {
                    *clicks += 1;
                }
                ui.add(ToolButton::new("text", "Text"));
            },
            0usize,
        );
    h.run();
    let select = h.get_by_label("Select");
    assert_eq!(select.accesskit_node().role(), Role::Button);
    assert_eq!(
        select.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    assert_ne!(
        h.get_by_label("Text").accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    assert_eq!(select.rect().size(), vec2(32.0, 32.0));
    h.get_by_label("Select").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

fn bar<'a>() -> Toolbar<'a> {
    Toolbar::new()
        .look(ToolbarLook::Floating)
        .add(ToolButton::new("cursor", "A").chosen(true))
        .add(ToolButton::new("text", "B"))
        .add(ToolSeparator)
        .add(ToolButton::new("ruler", "C"))
        .add(Spacer::grow())
        .add(Button::new("Publish").size(photophore::widgets::ControlSize::Medium))
}

#[test]
fn pieces_start_from_the_reading_side_and_sit_on_its_middle_line() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut h = Harness::builder()
            .with_max_steps(64)
            .with_size(vec2(500.0, 120.0))
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().direction(direction));
                bar().show(ui, Rect::from_min_size(pos2(20.0, 20.0), vec2(460.0, 48.0)));
            });
        h.run();
        let (a, b, c) = (
            h.get_by_label("A").rect(),
            h.get_by_label("B").rect(),
            h.get_by_label("C").rect(),
        );
        let publish = h.get_by_label("Publish").rect();
        assert!(
            (a.center().y - 44.0).abs() < 0.5,
            "centred on the bar: {a:?}"
        );
        assert!((publish.center().y - 44.0).abs() < 0.5);
        // Tool buttons touch: 32 apart, drawn 30 wide.
        let touching = if direction == Direction::Rtl {
            a.left() - b.right()
        } else {
            b.left() - a.right()
        };
        assert!(touching.abs() < 0.5, "{touching}");
        if direction == Direction::Rtl {
            assert!(
                a.right() > b.right() && b.right() > c.right(),
                "from the right"
            );
            assert!(publish.left() < c.left(), "the end is the left");
            assert!(
                (a.right() - (480.0 - 8.0)).abs() < 0.5,
                "8 in from the right: {a:?}"
            );
            assert!(
                (b.left() - c.right() - 12.0).abs() < 0.5,
                "the separator is 12 wide"
            );
        } else {
            assert!(a.left() < b.left() && b.left() < c.left());
            assert!((a.left() - 28.0).abs() < 0.5, "8 in: {a:?}");
            assert!(
                (c.left() - b.right() - 12.0).abs() < 0.5,
                "the separator is 12 wide"
            );
            assert!(
                (publish.right() - 472.0).abs() < 0.5,
                "8 from the end: {publish:?}"
            );
        }
    }
}

#[test]
fn toolbar_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "toolbar_night"),
        (Mode::Light, Direction::Rtl, "toolbar_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_max_steps(64)
            .with_size(vec2(560.0, 140.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let rtl = look.rtl;
                let say = |en: &'static str, he: &'static str| if rtl { he } else { en };
                Toolbar::new()
                    .look(ToolbarLook::Floating)
                    .add(Spacer::fixed(Space::S8))
                    .add(photophore::text::Text::new(say(
                        "Shows › Friday night",
                        "מופעים › ערב שישי",
                    )))
                    .add(Spacer::grow())
                    .add(ToolButton::new("undo", say("Undo", "ביטול")))
                    .add(ToolButton::new("redo", say("Redo", "חזרה")))
                    .add(ToolButton::new("share", say("Share", "שיתוף")))
                    .add(Spacer::fixed(Space::S8))
                    .add(
                        Button::new(say("Publish", "פרסום"))
                            .size(photophore::widgets::ControlSize::Medium),
                    )
                    .show(ui, Rect::from_min_size(pos2(12.0, 12.0), vec2(536.0, 48.0)));
                Toolbar::new()
                    .look(ToolbarLook::Floating)
                    .height(46.0)
                    .add(ToolButton::new("cursor", say("Select", "בחירה")).chosen(true))
                    .add(ToolButton::new("text", say("Text", "טקסט")))
                    .add(ToolButton::new("shapes", say("Shapes", "צורות")))
                    .add(ToolButton::new("bezier", say("Curve", "עקומה")))
                    .add(ToolSeparator)
                    .add(ToolButton::new(
                        "eyedropper",
                        say("Pick colour", "דוגם צבע"),
                    ))
                    .add(ToolButton::new("ruler", say("Measure", "מדידה")))
                    .show(
                        ui,
                        Rect::from_center_size(pos2(280.0, 96.0), vec2(250.0, 46.0)),
                    );
            });
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn the_default_toolbar_is_plain_part_of_the_page() {
    assert_eq!(ToolbarLook::default(), ToolbarLook::Plain);
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut h = Harness::builder()
            .with_max_steps(64)
            .with_size(vec2(500.0, 120.0))
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().direction(direction));
                Toolbar::new()
                    .height(52.0)
                    .add(ToolButton::new("cursor", "A"))
                    .add(Spacer::grow())
                    .add(ToolButton::new("ruler", "B"))
                    .show(ui, Rect::from_min_size(pos2(0.0, 20.0), vec2(500.0, 52.0)));
            });
        h.run();
        let (a, b) = (h.get_by_label("A").rect(), h.get_by_label("B").rect());
        if direction == Direction::Rtl {
            assert!(
                (a.right() - 476.0).abs() < 0.5,
                "24 in from the right: {a:?}"
            );
            assert!((b.left() - 24.0).abs() < 0.5, "{b:?}");
        } else {
            assert!((a.left() - 24.0).abs() < 0.5, "24 in: {a:?}");
            assert!((b.right() - 476.0).abs() < 0.5, "{b:?}");
        }
        assert!((a.center().y - 46.0).abs() < 0.5, "on its middle line");
    }
}

#[test]
fn the_plain_toolbar_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "toolbar_plain_night"),
        (Mode::Light, Direction::Rtl, "toolbar_plain_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_max_steps(64)
            .with_size(vec2(560.0, 120.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let rtl = look.rtl;
                let say = |en: &'static str, he: &'static str| if rtl { he } else { en };
                let full = ui.max_rect();
                Toolbar::new()
                    .height(52.0)
                    .add(photophore::navigation::Breadcrumbs::new(&[
                        "Shows",
                        "Friday night",
                    ]))
                    .add(Spacer::grow())
                    .add(ToolButton::new("undo", say("Undo", "ביטול")))
                    .add(ToolButton::new("redo", say("Redo", "חזרה")))
                    .add(ToolButton::new("share", say("Share", "שיתוף")))
                    .add(Spacer::fixed(Space::S8))
                    .add(
                        Button::new(say("Publish", "פרסום"))
                            .size(photophore::widgets::ControlSize::Medium),
                    )
                    .show(ui, Rect::from_min_size(full.min, vec2(full.width(), 52.0)));
                Toolbar::new()
                    .height(46.0)
                    .add(ToolButton::new("cursor", say("Select", "בחירה")).chosen(true))
                    .add(ToolButton::new("text", say("Text", "טקסט")))
                    .add(ToolSeparator)
                    .add(ToolButton::new("ruler", say("Measure", "מדידה")))
                    .show(
                        ui,
                        Rect::from_min_size(full.min + vec2(0.0, 52.0), vec2(full.width(), 46.0)),
                    );
            });
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
