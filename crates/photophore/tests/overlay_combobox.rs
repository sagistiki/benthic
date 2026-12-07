//! The combobox, as Search in the list: closed it is a Select; open, the list has a search
//! field at its top.

use egui::accesskit::Role;
use egui::{Event, Key, Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::overlay::Combobox;
use photophore::theme::{Direction, Mode, Theme};

const FONTS: [&str; 5] = ["Manrope", "Mandali", "Manjari", "Inter", "Assistant"];
const HEBREW: [&str; 4] = ["אסיסטנט", "אלף", "אמטיקה", "רובוטו"];

fn page(theme: Theme, names: &'static [&'static str]) -> Harness<'static, (usize, usize)> {
    Harness::builder()
        .with_size(vec2(500.0, 420.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut (usize, usize)| {
                photophore::install(ui.ctx(), theme);
                let mut c = Combobox::new(&mut s.0).label("Font").hint("Search");
                for (i, n) in names.iter().enumerate() {
                    c = c.option(i, *n);
                }
                if ui.add(c).changed() {
                    s.1 += 1;
                }
            },
            (0, 0),
        )
}

fn field<'a>(h: &'a Harness<'_, (usize, usize)>) -> egui_kittest::Node<'a> {
    h.get_by_role_and_label(Role::ComboBox, "Font")
}

fn rows(h: &Harness<'_, (usize, usize)>) -> usize {
    h.query_all_by_role(Role::MenuItem).count()
        + h.query_all_by_role(Role::MenuItemCheckBox).count()
}

#[test]
fn typing_filters_and_enter_chooses() {
    let mut h = page(Theme::default(), &FONTS);
    h.run();
    field(&h).click();
    h.run();
    assert_eq!(rows(&h), 5, "all, before typing");
    let search = h.get_by_role(Role::SearchInput);
    assert!((search.rect().height() - 32.0).abs() < 0.5);
    h.event(Event::Text("Man".into()));
    h.run();
    assert_eq!(rows(&h), 3, "Manrope, Mandali, Manjari");
    assert_eq!(
        h.get_by_role(Role::SearchInput)
            .accesskit_node()
            .value()
            .as_deref(),
        Some("Man")
    );
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), (1, 1), "the second of the three: Mandali");
    assert_eq!(rows(&h), 0, "closed");
    assert!(field(&h).is_focused(), "the focus is back");
}

#[test]
fn hebrew_filters_hebrew() {
    let mut h = page(Theme::default().direction(Direction::Rtl), &HEBREW);
    h.run();
    field(&h).click();
    h.run();
    h.event(Event::Text("א".into()));
    h.run();
    assert_eq!(rows(&h), 3);
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, 0);
}

#[test]
fn nothing_found_shows_one_line_and_enter_picks_nothing() {
    let mut h = page(Theme::default(), &FONTS);
    h.run();
    field(&h).click();
    h.run();
    h.event(Event::Text("zzz".into()));
    h.run();
    assert_eq!(rows(&h), 0);
    assert!(h.query_by_label("Nothing found").is_some());
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), (0, 0));
}

#[test]
fn escape_clears_then_closes() {
    let mut h = page(Theme::default(), &FONTS);
    h.run();
    field(&h).click();
    h.run();
    h.event(Event::Text("Man".into()));
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(rows(&h), 5, "cleared, still open");
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(rows(&h), 0, "closed");
    assert!(field(&h).is_focused());
    field(&h).click();
    h.run();
    assert_eq!(rows(&h), 5, "opens again with no search");
}

#[test]
fn combobox_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "combobox_night"),
        (Mode::Light, Direction::Rtl, "combobox_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(360.0, 280.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, v: &mut usize| {
                    let theme = Theme::default().mode(mode).direction(direction);
                    photophore::install(ui.ctx(), theme);
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let names: &[&str] = if rtl { &HEBREW } else { &FONTS };
                    let mut c = Combobox::new(v).label("Font").width(300.0);
                    for (i, n) in names.iter().enumerate() {
                        c = c.option(i, *n);
                    }
                    ui.add(c);
                },
                0,
            );
        h.run();
        h.get_by_role(Role::ComboBox).click();
        h.run();
        h.event(Event::Text(if rtl { "א" } else { "Man" }.into()));
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn paste_searches() {
    let mut h = page(Theme::default(), &FONTS);
    h.run();
    field(&h).click();
    h.run();
    h.event(Event::Paste("Man".into()));
    h.run();
    assert_eq!(rows(&h), 3);
}
