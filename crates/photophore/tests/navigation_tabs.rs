//! Tabs: the Segmented control (Raised) as tabs over the content of the chosen one.

use egui::accesskit::{Role, Toggled};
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
            .toggled(),
        Some(Toggled::True)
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
                .toggled(),
            Some(Toggled::True)
        );
    }
    assert!(
        h.query_by_label("Nothing chosen").is_some(),
        "its content still shows"
    );
}
