//! The shortcut recorder, as Keycaps: the keys as small raised keycaps in a Well.

use egui::accesskit::Role;
use egui::{Key, KeyboardShortcut, Modifiers, Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::ShortcutField;
use photophore::theme::{Direction, Mode, Theme};

type S = (Option<KeyboardShortcut>, usize);

fn page(theme: Theme, start: Option<KeyboardShortcut>) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(400.0, 140.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                if ui
                    .add(
                        ShortcutField::new(&mut s.0)
                            .label("Play and pause")
                            .listening("Press keys…"),
                    )
                    .changed()
                {
                    s.1 += 1;
                }
            },
            (start, 0),
        )
}

fn field<'a>(h: &'a Harness<'_, S>) -> egui_kittest::Node<'a> {
    h.get_by_label("Play and pause")
}

fn cmd(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

#[test]
fn it_records_the_next_combination() {
    let mut h = page(Theme::default(), None);
    h.run();
    field(&h).click();
    h.run();
    assert_eq!(
        field(&h).accesskit_node().value().as_deref(),
        Some("Press keys…"),
        "listening"
    );
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::P);
    h.run();
    assert_eq!(
        h.state().0,
        Some(KeyboardShortcut::new(
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::P
        ))
    );
    assert_eq!(h.state().1, 1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run();
    assert_eq!(h.state().1, 1, "listening stopped");
}

#[test]
fn a_bare_letter_is_not_a_shortcut() {
    let mut h = page(Theme::default(), None);
    h.run();
    field(&h).click();
    h.run();
    h.key_press(Key::P);
    h.run();
    h.key_press_modifiers(Modifiers::SHIFT, Key::P);
    h.run();
    assert_eq!(
        h.state().0,
        None,
        "a letter, or Shift and a letter, is typing"
    );
    h.key_press(Key::F5);
    h.run();
    assert_eq!(
        h.state().0,
        Some(KeyboardShortcut::new(Modifiers::NONE, Key::F5)),
        "a function key alone is"
    );
}

#[test]
fn escape_keeps_the_old() {
    let mut h = page(Theme::default(), Some(cmd(Key::S)));
    h.run();
    field(&h).click();
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().0, Some(cmd(Key::S)));
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run();
    assert_eq!(h.state().0, Some(cmd(Key::S)), "no longer listening");
    assert_eq!(h.state().1, 0);
}

#[test]
fn the_clear_mark_clears() {
    let mut h = page(Theme::default(), Some(cmd(Key::S)));
    h.run();
    let clear = h.get_by_role_and_label(Role::Button, "Clear");
    assert!(clear.rect().width() >= 24.0 && clear.rect().height() >= 24.0);
    clear.click();
    h.run();
    assert_eq!(h.state().0, None);
    assert!(h.query_by_label("Clear").is_none(), "nothing to clear");
}

#[test]
fn keys_read_left_to_right_in_hebrew() {
    let mut h = page(
        Theme::default().direction(Direction::Rtl),
        Some(cmd(Key::S)),
    );
    h.run();
    let f = field(&h).rect();
    let clear = h.get_by_role_and_label(Role::Button, "Clear").rect();
    assert!(
        clear.center().x < f.center().x,
        "clear at the far end: the left"
    );
    let said = field(&h).accesskit_node().value().unwrap_or_default();
    assert!(said.ends_with('S'), "the keys, left to right: {said}");
}

#[test]
fn shortcut_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, listening, name) in [
        (Mode::Dark, Direction::Ltr, false, "shortcut_night"),
        (Mode::Light, Direction::Rtl, false, "shortcut_day_rtl"),
        (
            Mode::Light,
            Direction::Rtl,
            true,
            "shortcut_day_rtl_listening",
        ),
    ] {
        let rtl = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 80.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut Option<KeyboardShortcut>| {
                    let theme = Theme::default().mode(mode).direction(direction);
                    photophore::install(ui.ctx(), theme);
                    // (The board's case: a Mac, with its command sign.)
                    ui.ctx().set_os(egui::os::OperatingSystem::Mac);
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    ui.add(
                        ShortcutField::new(s)
                            .label(if rtl {
                                "ניגון והשהיה"
                            } else {
                                "Play and pause"
                            })
                            .listening(if rtl {
                                "הקישו צירוף מקשים…"
                            } else {
                                "Press keys…"
                            }),
                    );
                },
                Some(KeyboardShortcut::new(
                    Modifiers::COMMAND | Modifiers::SHIFT,
                    Key::P,
                )),
            );
        h.run();
        if listening {
            h.get_by_label("ניגון והשהיה").click();
            h.run();
        }
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
