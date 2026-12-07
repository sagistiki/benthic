//! The tag field, as Solid: chips in the accent inside the Well, the typing after them.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Ui, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::TagField;
use photophore::theme::{Direction, Mode, Theme};

fn page(theme: Theme, tags: &[&str]) -> Harness<'static, (Vec<String>, usize)> {
    Harness::builder()
        .with_size(vec2(500.0, 300.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut (Vec<String>, usize)| {
                photophore::install(ui.ctx(), theme);
                if ui
                    .add(TagField::new(&mut s.0).label("Genres").hint("Add a genre"))
                    .changed()
                {
                    s.1 += 1;
                }
            },
            (tags.iter().map(|t| t.to_string()).collect(), 0),
        )
}

/// A click in the empty end of the field, where one clicks to type.
fn click_end(h: &Harness<'_, impl Sized>, rtl: bool) {
    let r = h.get_by_role(Role::TextInput).rect();
    let at: Pos2 = if rtl {
        pos2(r.left() + 10.0, r.bottom() - 12.0)
    } else {
        pos2(r.right() - 10.0, r.bottom() - 12.0)
    };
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

fn typed(h: &mut Harness<'_, (Vec<String>, usize)>, words: &str) {
    h.event(Event::Text(words.into()));
    h.run();
}

fn focused(tags: &[&str]) -> Harness<'static, (Vec<String>, usize)> {
    let mut h = page(Theme::default(), tags);
    h.run();
    click_end(&h, false);
    h.run();
    h
}

#[test]
fn enter_and_comma_add() {
    let mut h = focused(&[]);
    typed(&mut h, "Techno");
    h.key_press(Key::Enter);
    h.run();
    typed(&mut h, "House,");
    assert_eq!(h.state().0, vec!["Techno".to_string(), "House".to_string()]);
    assert_eq!(h.state().1, 2);
    assert!(h.query_by_label("Remove House").is_some());
}

#[test]
fn blank_and_repeated_add_nothing() {
    let mut h = focused(&["Techno"]);
    typed(&mut h, "   ");
    h.key_press(Key::Enter);
    h.run();
    typed(&mut h, " Techno ");
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, vec!["Techno".to_string()]);
    assert_eq!(h.state().1, 0);
}

#[test]
fn backspace_takes_the_last() {
    let mut h = focused(&["Techno", "House"]);
    typed(&mut h, "Am");
    h.key_press(Key::Backspace);
    h.run();
    h.key_press(Key::Backspace);
    h.run();
    assert_eq!(h.state().0.len(), 2, "first the typing goes");
    h.key_press(Key::Backspace);
    h.run();
    assert_eq!(h.state().0, vec!["Techno".to_string()]);
}

#[test]
fn a_chip_is_removed_by_its_button() {
    let mut h = page(Theme::default(), &["Techno", "House", "Ambient"]);
    h.run();
    h.get_by_label("Remove House").click();
    h.run();
    assert_eq!(
        h.state().0,
        vec!["Techno".to_string(), "Ambient".to_string()]
    );
    assert_eq!(h.state().1, 1);
}

#[test]
fn hebrew_chips_run_from_the_right() {
    let mut h = page(
        Theme::default().direction(Direction::Rtl),
        &["טכנו", "האוס"],
    );
    h.run();
    let field = h.get_by_role_and_label(Role::TextInput, "Genres").rect();
    let (a, b) = (h.get_by_label("טכנו").rect(), h.get_by_label("האוס").rect());
    assert!(
        (a.right() - (field.right() - 8.0)).abs() < 0.5,
        "8 in from the right"
    );
    assert!(b.right() < a.left(), "the next to its left");
    assert!((a.left() - b.right() - 8.0).abs() < 0.5, "8 apart");
}

#[test]
fn chips_wrap_and_the_well_grows() {
    let mut h = page(Theme::default(), &[]);
    h.run();
    let field = h.get_by_role_and_label(Role::TextInput, "Genres").rect();
    assert!((field.height() - 44.0).abs() < 0.5, "one line: 44");
    assert!((field.width() - 320.0).abs() < 0.5);
    let many = ["Techno", "House", "Ambient", "Minimal", "Electro", "Drill"];
    let mut h = page(Theme::default(), &many);
    h.run();
    let field = h.get_by_role_and_label(Role::TextInput, "Genres").rect();
    assert!(field.height() > 44.0 + 35.0, "more lines: {field:?}");
    let first = h.get_by_label("Techno").rect();
    assert!((first.top() - (field.top() + 8.0)).abs() < 0.5);
    for t in many {
        assert!(field.contains_rect(h.get_by_label(t).rect()), "{t} inside");
    }
}

#[test]
fn tags_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "tags_night"),
        (Mode::Light, Direction::Rtl, "tags_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(420.0, 90.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, tags: &mut Vec<String>| {
                    let theme = Theme::default().mode(mode).direction(direction);
                    photophore::install(ui.ctx(), theme);
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    ui.add(TagField::new(tags).label("Genres").width(380.0));
                },
                if rtl {
                    vec!["טכנו".into(), "האוס".into(), "אמביינט".into()]
                } else {
                    vec!["Techno".into(), "House".into(), "Ambient".into()]
                },
            );
        h.run();
        click_end(&h, rtl);
        h.run();
        h.event(Event::Text(if rtl { "דיס" } else { "Dis" }.into()));
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn paste_adds_tags() {
    let mut h = focused(&[]);
    h.event(Event::Paste("Techno, House".into()));
    h.run();
    assert_eq!(
        h.state().0,
        vec!["Techno".to_string()],
        "what ends with a comma is added"
    );
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, vec!["Techno".to_string(), "House".to_string()]);
}
