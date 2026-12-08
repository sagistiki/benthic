//! The hex field (row 37's colour section): a Well 32 high with a disc of the colour, its hex,
//! and an eyedropper button when the app gives it one. Typing a valid hex sets the colour;
//! an invalid one is shown as it is and marked.

use egui::accesskit::{Invalid, Role};
use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::HexField;
use photophore::theme::{Direction, Mode, Theme};

const AREA: Rect = Rect {
    min: pos2(20.0, 20.0),
    max: pos2(264.0, 52.0),
};

struct S {
    colour: Color32,
    eyedropper: bool,
    picked: usize,
    changed: usize,
}

fn field(theme: Theme, eyedropper: bool) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(300.0, 80.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let look = photophore::look(ui);
                ui.painter()
                    .with_clip_rect(ui.ctx().content_rect())
                    .rect_filled(ui.ctx().content_rect(), 0.0, look.tokens.bg);
                let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
                let mut hex = HexField::new(&mut s.colour).label("Colour");
                if s.eyedropper {
                    hex = hex.eyedropper("Pick from the screen");
                }
                let r = hex.show(&mut child);
                if r.response.changed() {
                    s.changed += 1;
                }
                if r.eyedropper {
                    s.picked += 1;
                }
            },
            S {
                colour: Color32::from_rgb(0x3e, 0x7d, 0xa0),
                eyedropper,
                picked: 0,
                changed: 0,
            },
        )
}

fn click_at(h: &mut Harness<'static, S>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run();
}

fn press_key(h: &mut Harness<'static, S>, key: Key) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    h.run();
}

fn type_in(h: &mut Harness<'static, S>, words: &str) {
    let at = AREA.center();
    click_at(h, at);
    h.event(Event::Text(words.to_owned()));
    h.run();
}

fn value(h: &Harness<'_, S>) -> String {
    h.get_by_role_and_label(Role::TextInput, "Colour")
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

fn marked(h: &Harness<'_, S>) -> bool {
    h.get_by_role_and_label(Role::TextInput, "Colour")
        .accesskit_node()
        .data()
        .invalid()
        == Some(Invalid::True)
}

#[test]
fn typing_a_hex_sets_the_colour() {
    let mut h = field(Theme::default(), false);
    h.run();
    assert_eq!(value(&h), "#3E7DA0");
    type_in(&mut h, "#ee6055");
    press_key(&mut h, Key::Enter);
    assert_eq!(h.state().colour, Color32::from_rgb(0xee, 0x60, 0x55));
    assert!(h.state().changed >= 1);
    assert_eq!(value(&h), "#EE6055");
    assert!(!marked(&h));
}

#[test]
fn hex_of_any_kind() {
    // With or without `#`, small letters, three digits: set. Too short, or letters that are not
    // hex: shown as typed and marked, the colour kept. Never a panic.
    for (typed, colour) in [
        ("3e7da0", Some(0x3e7da0)),
        ("#ABC", Some(0xaabbcc)),
        ("abc", Some(0xaabbcc)),
        ("#12", None),
        ("zz", None),
        ("#1234567890", None),
        ("", None),
    ] {
        let mut h = field(Theme::default(), false);
        h.run();
        type_in(&mut h, typed);
        press_key(&mut h, Key::Enter);
        match colour {
            Some(hex) => {
                let c = Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
                assert_eq!(h.state().colour, c, "{typed:?}");
                assert!(!marked(&h), "{typed:?}");
            }
            None => {
                assert_eq!(
                    h.state().colour,
                    Color32::from_rgb(0x3e, 0x7d, 0xa0),
                    "{typed:?} keeps the colour"
                );
                if !typed.is_empty() {
                    assert!(marked(&h), "{typed:?} is marked");
                }
                if typed == "#12" || typed == "zz" {
                    assert_eq!(value(&h), typed.to_uppercase(), "shown as typed");
                }
            }
        }
    }
    // Escape gives back the colour's own hex.
    let mut h = field(Theme::default(), false);
    h.run();
    type_in(&mut h, "#12");
    press_key(&mut h, Key::Escape);
    assert_eq!(value(&h), "#3E7DA0");
    assert!(!marked(&h));
}

#[test]
fn the_disc_shows_the_colour() {
    for (mode, direction) in [(Mode::Light, Direction::Ltr), (Mode::Dark, Direction::Rtl)] {
        let mut h = field(Theme::default().mode(mode).direction(direction), false);
        h.state_mut().colour = Color32::from_rgb(0xff, 0xd9, 0x7d);
        h.run();
        let image = h.render().expect("rendered");
        let x = if direction == Direction::Rtl {
            AREA.right() - 16.0
        } else {
            AREA.left() + 16.0
        };
        let scale = image.width() as f32 / 300.0;
        let p = image.get_pixel((x * scale) as u32, (AREA.center().y * scale) as u32);
        assert!(
            (p[0] as i32 - 0xff).abs() < 6
                && (p[1] as i32 - 0xd9).abs() < 6
                && (p[2] as i32 - 0x7d).abs() < 6,
            "{mode:?}: {p:?}"
        );
    }
}

#[test]
fn the_eyedropper_is_a_button() {
    let mut h = field(Theme::default(), false);
    h.run();
    assert!(
        h.query_by_role_and_label(Role::Button, "Pick from the screen")
            .is_none()
    );
    let mut h = field(Theme::default(), true);
    h.run();
    let button = h
        .get_by_role_and_label(Role::Button, "Pick from the screen")
        .rect();
    assert!(
        (button.center().x - (AREA.right() - 15.0)).abs() < 1.0,
        "{button:?}"
    );
    click_at(&mut h, button.center());
    assert_eq!(h.state().picked, 1);
    assert_eq!(h.state().colour, Color32::from_rgb(0x3e, 0x7d, 0xa0));
}

#[test]
fn hex_fields_look_like_this() {
    let mut results = SnapshotResults::new();
    let mut h = field(Theme::default().mode(Mode::Dark), true);
    h.run();
    results.add(h.try_snapshot("hex_night"));
    // In Hebrew, with a hex that is not one: shown as typed, marked.
    let mut h = field(
        Theme::default().mode(Mode::Light).direction(Direction::Rtl),
        true,
    );
    h.run();
    type_in(&mut h, "#12");
    press_key(&mut h, Key::Enter);
    h.event(Event::PointerGone);
    h.run();
    results.add(h.try_snapshot("hex_day_rtl_wrong"));
}

// ---- After the review of 4c ----

fn type_keys(h: &mut Harness<'static, S>, keys: &str) {
    for c in keys.chars() {
        h.event(Event::Text(c.to_string()));
        h.run();
    }
}

#[test]
fn typing_key_by_key_never_passes_through_a_short_hex() {
    // Typing #EE6055 a key at a time: the colour stays until six digits are there (a light must
    // not flash #EE6 on the way), and Backspace does not pass through three digits either.
    let start = Color32::from_rgb(0x3e, 0x7d, 0xa0);
    let mut h = field(Theme::default(), false);
    h.run();
    click_at(&mut h, AREA.center());
    type_keys(&mut h, "#EE6");
    assert_eq!(
        h.state().colour,
        start,
        "three digits are not set while typing"
    );
    type_keys(&mut h, "055");
    assert_eq!(
        h.state().colour,
        Color32::from_rgb(0xee, 0x60, 0x55),
        "six are"
    );
    for _ in 0..3 {
        press_key(&mut h, Key::Backspace);
    }
    assert_eq!(
        h.state().colour,
        Color32::from_rgb(0xee, 0x60, 0x55),
        "nor on the way back"
    );
    // Three digits are set on Enter.
    press_key(&mut h, Key::Enter);
    assert_eq!(h.state().colour, Color32::from_rgb(0xee, 0xee, 0x66));
}

#[test]
fn escape_gives_back_the_colour_before() {
    let mut h = field(Theme::default(), false);
    h.run();
    type_in(&mut h, "#ee6055");
    assert_eq!(
        h.state().colour,
        Color32::from_rgb(0xee, 0x60, 0x55),
        "set as typed"
    );
    press_key(&mut h, Key::Escape);
    assert_eq!(
        h.state().colour,
        Color32::from_rgb(0x3e, 0x7d, 0xa0),
        "given back"
    );
    assert_eq!(value(&h), "#3E7DA0");
}

#[test]
fn a_wrong_entry_gives_way_to_a_colour_from_elsewhere() {
    let mut h = field(Theme::default(), false);
    h.run();
    type_in(&mut h, "#12");
    press_key(&mut h, Key::Enter);
    assert!(marked(&h));
    h.state_mut().colour = Color32::from_rgb(0xee, 0x60, 0x55);
    h.run();
    assert_eq!(value(&h), "#EE6055");
    assert!(!marked(&h));
}

#[test]
fn the_hex_is_copied() {
    let mut h = field(Theme::default(), false);
    h.run();
    click_at(&mut h, AREA.center());
    h.event(Event::Copy);
    h.step();
    let copied = h
        .output()
        .platform_output
        .commands
        .iter()
        .any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t == "#3E7DA0"));
    assert!(copied, "{:?}", h.output().platform_output.commands);
}
