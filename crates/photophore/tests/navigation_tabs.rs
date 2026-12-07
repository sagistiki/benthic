//! Tabs: the Segmented control (Raised) as tabs over the content of the chosen one.

use egui::accesskit::Role;
use egui::{Key, Ui, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use photophore::navigation::Tabs;
use photophore::text::Text;
use photophore::theme::{Direction, Theme};

#[derive(Clone, Copy, Debug, PartialEq)]
enum View {
    Cues,
    Lights,
    Notes,
    Gone,
}

fn page(theme: Theme, start: View) -> Harness<'static, View> {
    Harness::builder()
        .with_size(vec2(500.0, 300.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, v: &mut View| {
                photophore::install(ui.ctx(), theme);
                Tabs::new(v)
                    .tab(View::Cues, "Cues")
                    .tab(View::Lights, "Lights")
                    .tab(View::Notes, "Notes")
                    .show(ui, |ui, view| {
                        ui.add(Text::new(match view {
                            View::Cues => "All the cues",
                            View::Lights => "All the lights",
                            View::Notes => "All the notes",
                            View::Gone => "Nothing chosen",
                        }));
                    });
            },
            start,
        )
}

#[test]
fn the_tabs_are_tabs_and_the_panel_follows() {
    let mut h = page(Theme::default(), View::Cues);
    h.run();
    assert_eq!(
        h.get_by_role_and_label(Role::Tab, "Cues")
            .accesskit_node()
            .role(),
        Role::Tab
    );
    assert_eq!(
        h.get_by_role_and_label(Role::Tab, "Cues")
            .accesskit_node()
            .is_selected(),
        Some(true)
    );
    assert!(h.query_by_label("All the cues").is_some());
    let panel = h.get_by_role(Role::TabPanel);
    assert_eq!(panel.accesskit_node().label().as_deref(), Some("Cues"));
    h.get_by_role_and_label(Role::Tab, "Lights").click();
    h.run();
    assert_eq!(*h.state(), View::Lights);
    assert!(h.query_by_label("All the lights").is_some());
    assert!(h.query_by_label("All the cues").is_none());
}

#[test]
fn the_arrows_move_between_tabs() {
    for (direction, next) in [
        (Direction::Ltr, Key::ArrowRight),
        (Direction::Rtl, Key::ArrowLeft),
    ] {
        let mut h = page(Theme::default().direction(direction), View::Cues);
        h.run();
        h.get_by_role_and_label(Role::Tab, "Cues").focus();
        h.run();
        h.key_press(next);
        h.run();
        assert_eq!(*h.state(), View::Lights, "{direction:?}");
    }
}

#[test]
fn tabs_with_no_chosen_tab() {
    let mut h = page(Theme::default(), View::Gone);
    h.run();
    for label in ["Cues", "Lights", "Notes"] {
        assert_ne!(
            h.get_by_role_and_label(Role::Tab, label)
                .accesskit_node()
                .is_selected(),
            Some(true)
        );
    }
    assert!(
        h.query_by_label("Nothing chosen").is_some(),
        "its content still shows"
    );
}

fn stepping(theme: Theme, start: View) -> Harness<'static, View> {
    Harness::builder()
        .with_size(vec2(500.0, 300.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, v: &mut View| {
                photophore::install(ui.ctx(), theme);
                Tabs::new(v)
                    .tab(View::Cues, "Cues")
                    .tab(View::Lights, "Lights")
                    .tab(View::Notes, "Notes")
                    .show(ui, |ui, view| {
                        ui.add(Text::new(match view {
                            View::Cues => "All the cues",
                            View::Lights => "All the lights",
                            View::Notes => "All the notes",
                            View::Gone => "Nothing chosen",
                        }));
                    });
            },
            start,
        )
}

#[test]
fn tabs_slide_the_way_the_tab_moved() {
    for (direction, sign) in [(Direction::Ltr, 1.0), (Direction::Rtl, -1.0)] {
        let mut h = stepping(Theme::default().direction(direction), View::Cues);
        h.run();
        let rest = h.get_by_label("All the cues").rect().center().x;
        // To the next tab: its content comes from that side, the whole width.
        h.get_by_label("Lights").click();
        h.step();
        h.step();
        let x = h.get_by_label("All the lights").rect().center().x;
        assert!(
            (x - rest) * sign > 60.0,
            "{direction:?}: from the next tab's side, far: {x} vs {rest}"
        );
        assert!(
            h.query_by_label("All the cues").is_some(),
            "the old content slides out at the same time"
        );
        h.run();
        let rest = h.get_by_label("All the lights").rect().center().x;
        // Back to the first: from the other side.
        h.get_by_label("Cues").click();
        h.step();
        h.step();
        let x = h.get_by_label("All the cues").rect().center().x;
        assert!(
            (x - rest) * sign < -60.0,
            "{direction:?}: back from the other side: {x} vs {rest}"
        );
    }
}

#[test]
fn the_tab_panel_still_has_its_name() {
    let mut h = stepping(Theme::default(), View::Cues);
    h.run();
    h.get_by_label("Notes").click();
    h.run();
    let panel = h.get_by_role(Role::TabPanel);
    assert_eq!(panel.accesskit_node().label().as_deref(), Some("Notes"));
}

#[test]
fn tabs_slide_mid_snapshot() {
    let mut h = Harness::builder()
        .with_size(vec2(420.0, 160.0))
        .with_pixels_per_point(2.0)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .wgpu()
        .build_ui_state(
            |ui: &mut Ui, v: &mut View| {
                photophore::install(ui.ctx(), Theme::default());
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                Tabs::new(v)
                    .tab(View::Cues, "Cues")
                    .tab(View::Lights, "Lights")
                    .tab(View::Notes, "Notes")
                    .show(ui, |ui, view| {
                        ui.add(Text::new(match view {
                            View::Cues => "All the cues",
                            View::Lights => "All the lights",
                            View::Notes => "All the notes",
                            View::Gone => "Nothing chosen",
                        }));
                    });
            },
            View::Cues,
        );
    h.run();
    *h.state_mut() = View::Lights;
    for _ in 0..4 {
        h.step();
    }
    h.snapshot("tabs_slide_mid");
}

#[test]
fn the_tab_panel_holds_its_content() {
    let mut h = stepping(Theme::default(), View::Cues);
    h.run();
    let panel = h.get_by_role(Role::TabPanel);
    assert!(
        panel.query_by_label("All the cues").is_some(),
        "the content is inside the panel"
    );
}

#[test]
fn from_no_tab_the_leaving_page_shows_nothing_new() {
    let mut h = stepping(Theme::default(), View::Gone);
    h.run();
    *h.state_mut() = View::Cues;
    h.step();
    h.step();
    assert_eq!(
        h.query_all_by_label("All the cues").count(),
        1,
        "the new tab's content is drawn once"
    );
}
