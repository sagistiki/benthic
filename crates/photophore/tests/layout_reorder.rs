//! Dragging to reorder, as Lift (row 62): the held row rises off the list and follows the
//! pointer; the others slide aside on the spring; letting go settles it in its place.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::layout::Reorder;
use photophore::text::Text;
use photophore::theme::{Direction, Mode, Theme};

const AREA: Rect = Rect {
    min: pos2(100.0, 100.0),
    max: pos2(400.0, 400.0),
};
const CUES: [&str; 4] = ["Opening", "Lights up", "Drop", "Encore"];

struct L {
    items: Vec<&'static str>,
    changed: bool,
    whole: bool,
    /// Something the app does to the list in the next frame.
    then: Option<fn(&mut Vec<&'static str>)>,
    /// The app's own words for the grips and the move.
    words: bool,
    /// Escape was left for whatever comes after the list.
    escape_left: bool,
}

fn list(theme: Theme, items: &[&'static str]) -> Harness<'static, L> {
    Harness::builder()
        .with_size(vec2(500.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, l: &mut L| {
                photophore::install(ui.ctx(), theme);
                if let Some(then) = l.then.take() {
                    then(&mut l.items);
                }
                let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
                let mut list = Reorder::new(&mut l.items).whole_row(l.whole);
                if l.words {
                    list = list
                        .announce(|place, count| format!("עבר למקום {place} מתוך {count}"))
                        .grip_label(|cue| format!("Move {cue}"));
                }
                let response = list.show(&mut child, |ui, item| {
                    ui.add(Text::new(item));
                });
                l.changed |= response.changed();
                l.escape_left |= ui.input(|i| i.key_pressed(Key::Escape));
            },
            L {
                items: items.to_vec(),
                changed: false,
                whole: false,
                then: None,
                words: false,
                escape_left: false,
            },
        )
}

fn grip(h: &Harness<'_, L>, name: &str) -> Pos2 {
    pos2(AREA.left() + 16.0, h.get_by_label(name).rect().center().y)
}

fn top(h: &Harness<'_, L>, name: &str) -> f32 {
    h.get_by_label(name).rect().top()
}

fn press(h: &mut Harness<'static, L>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
}

/// The pointer, still pressed, moving `dy` a frame for `frames` frames.
fn carry(h: &mut Harness<'static, L>, from: Pos2, dy: f32, frames: usize) -> Pos2 {
    let mut at = from;
    for _ in 0..frames {
        at.y += dy;
        h.event(Event::PointerMoved(at));
        h.step();
    }
    at
}

fn release(h: &mut Harness<'static, L>, at: Pos2) {
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.step();
}

#[test]
fn dragging_a_row_down_reorders() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    let at = grip(&h, "Opening");
    press(&mut h, at);
    // Two places down: its middle past "Drop"'s, short of "Encore"'s.
    let at = carry(&mut h, at, 3.5, 20);
    release(&mut h, at);
    h.run();
    assert_eq!(h.state().items, ["Lights up", "Drop", "Opening", "Encore"]);
    assert!(h.state().changed);
    let rows: Vec<f32> = CUES.iter().map(|n| top(&h, n)).collect();
    assert!(
        rows[1] < rows[2] && rows[2] < rows[0] && rows[0] < rows[3],
        "{rows:?}"
    );
}

#[test]
fn the_others_slide_aside() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    let before = top(&h, "Lights up");
    let at = grip(&h, "Opening");
    press(&mut h, at);
    // Past the middle of "Lights up": it goes up a place, on the spring.
    carry(&mut h, at, 6.0, 5);
    let at = carry(&mut h, at + vec2(0.0, 30.0), 0.0, 1);
    let mid = top(&h, "Lights up");
    assert!(
        mid < before - 1.0 && mid > before - 37.0,
        "on its way up: {mid} (from {before})"
    );
    h.run();
    assert!((top(&h, "Lights up") - (before - 38.0)).abs() < 0.5);
    release(&mut h, at);
}

#[test]
fn the_held_row_rises() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    let rest = h.get_by_label("Drop").rect();
    let at = grip(&h, "Drop");
    press(&mut h, at);
    let at = carry(&mut h, at, 1.0, 8);
    let at = carry(&mut h, at, -1.0, 8);
    h.run();
    // The held card, as painted (its layer scaled): 3% wider, its top higher.
    let card = held_card(&h).expect("a lifted card");
    assert!(
        (card.width() - 1.03 * AREA.width()).abs() < 1.0,
        "a touch larger: {card:?}"
    );
    let rest_top = AREA.top() + 2.0 * 38.0;
    assert!(card.top() < rest_top - 3.0, "it rises: {card:?}");
    release(&mut h, at);
    h.run();
    assert!(held_card(&h).is_none(), "it settles");
    let settled = h.get_by_label("Drop").rect();
    assert!(
        (settled.top() - rest.top()).abs() < 0.5,
        "{settled:?} vs {rest:?} {:?}",
        h.state().items
    );
}

/// The narrowest painted outline wider than a resting row (the shadow is wider still).
fn held_card(h: &Harness<'_, L>) -> Option<Rect> {
    fn walk(shape: &egui::Shape, out: &mut Vec<Rect>) {
        match shape {
            egui::Shape::Path(p) if p.points.len() > 8 => {
                out.push(Rect::from_points(&p.points));
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut rects = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut rects);
    }
    rects
        .into_iter()
        .filter(|r| r.width() > AREA.width() + 1.0)
        .min_by(|a, b| a.width().total_cmp(&b.width()))
}

#[test]
fn escape_puts_it_back() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    let rest = top(&h, "Opening");
    let at = grip(&h, "Opening");
    press(&mut h, at);
    let at = carry(&mut h, at, 4.0, 20);
    h.event(Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.step();
    let at = carry(&mut h, at, 4.0, 4);
    release(&mut h, at);
    h.run();
    assert_eq!(h.state().items, CUES);
    assert!(!h.state().changed);
    assert!(!h.state().escape_left, "the drag took the Escape");
    assert!((top(&h, "Opening") - rest).abs() < 0.5);
}

#[test]
fn the_grip_is_at_the_start() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    let name = h.get_by_label("Opening").rect();
    assert!((name.left() - (AREA.left() + 34.0)).abs() < 1.0, "{name:?}");
    let mut h = list(Theme::default().direction(Direction::Rtl), &CUES);
    h.run();
    let name = h.get_by_label("Opening").rect();
    assert!(
        (name.right() - (AREA.right() - 34.0)).abs() < 1.0,
        "{name:?}"
    );
    // In Hebrew the grip is on the right.
    let at = pos2(AREA.right() - 16.0, name.center().y);
    press(&mut h, at);
    let at = carry(&mut h, at, 3.5, 20);
    release(&mut h, at);
    h.run();
    assert_eq!(h.state().items[2], "Opening");
}

#[test]
fn whole_row_drags_from_anywhere() {
    for whole in [false, true] {
        let mut h = list(Theme::default(), &CUES);
        h.state_mut().whole = whole;
        h.run();
        let at = pos2(
            AREA.center().x + 60.0,
            h.get_by_label("Opening").rect().center().y,
        );
        press(&mut h, at);
        let at = carry(&mut h, at, 4.0, 20);
        release(&mut h, at);
        h.run();
        assert_eq!(h.state().changed, whole, "whole row: {whole}");
    }
}

#[test]
fn the_list_changing_under_a_drag() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    let at = grip(&h, "Opening");
    press(&mut h, at);
    let at = carry(&mut h, at, 2.0, 10);
    // A row comes in at the top while "Opening" is held.
    h.state_mut().then = Some(|items| items.insert(0, "Doors"));
    let at = carry(&mut h, at, 2.0, 10);
    release(&mut h, at);
    h.run();
    let items = &h.state().items;
    assert_eq!(items.len(), 5);
    assert_eq!(items[0], "Doors");
    assert!(items.contains(&"Opening"));
    // The held row taken away: the drag ends, nothing breaks.
    let at = grip(&h, "Drop");
    press(&mut h, at);
    let at = carry(&mut h, at, 2.0, 10);
    h.state_mut().then = Some(|items| items.retain(|i| *i != "Drop"));
    let at = carry(&mut h, at, 2.0, 10);
    release(&mut h, at);
    h.run();
    assert_eq!(h.state().items.len(), 4);
}

#[test]
fn equal_rows_keep_apart() {
    let mut h = list(Theme::default(), &["Cue", "Cue", "Drop"]);
    h.run();
    let tops: Vec<f32> = h
        .query_all_by_label("Cue")
        .map(|n| n.rect().top())
        .collect();
    assert_eq!(tops.len(), 2);
    assert!((tops[0] - tops[1]).abs() > 30.0, "{tops:?}");
    let at = pos2(AREA.left() + 16.0, tops[0].max(tops[1]) + 8.0);
    press(&mut h, at);
    let at = carry(&mut h, at, 4.0, 12);
    let moved: Vec<f32> = h
        .query_all_by_label("Cue")
        .map(|n| n.rect().top())
        .collect();
    let low = tops[0].min(tops[1]);
    assert!(
        moved.iter().any(|t| (t - low).abs() < 0.5),
        "the other one stays: {moved:?}"
    );
    release(&mut h, at);
    h.run();
}

#[test]
fn reorder_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "reorder_mid_night"),
        (Mode::Light, Direction::Rtl, "reorder_mid_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 180.0))
            .with_pixels_per_point(2.0)
            .with_step_dt(1.0 / 60.0)
            .with_max_steps(120)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, items: &mut Vec<&'static str>| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let names = if look.rtl {
                        ["פתיחה", "האורות עולים", "הדרופ", "הדרן"]
                    } else {
                        CUES
                    };
                    let mut child = ui.new_child(
                        UiBuilder::new().max_rect(ui.max_rect().shrink2(vec2(16.0, 12.0))),
                    );
                    Reorder::new(items).show(&mut child, |ui, i| {
                        let i = CUES.iter().position(|c| c == i).unwrap_or(0);
                        ui.add(Text::new(names[i]));
                    });
                },
                CUES.to_vec(),
            );
        h.run();
        let x = if direction == Direction::Rtl {
            320.0 - 16.0 - 16.0
        } else {
            16.0 + 16.0
        };
        let at = pos2(x, 12.0 + 16.0);
        h.event(Event::PointerMoved(at));
        h.step();
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.step();
        let mut p = at;
        for _ in 0..10 {
            p.y += 5.0;
            h.event(Event::PointerMoved(p));
            h.step();
        }
        for _ in 0..8 {
            h.step();
        }
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---- The keyboard, and screen readers ----

use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

fn key(h: &mut Harness<'static, L>, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    h.step();
}

#[test]
fn alt_arrows_move_the_focused_row() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    key(&mut h, Key::Tab, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    assert_eq!(h.state().items, ["Lights up", "Opening", "Drop", "Encore"]);
    assert!(h.state().changed);
    // The focus stays with the row it moved.
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    assert_eq!(h.state().items, ["Lights up", "Drop", "Encore", "Opening"]);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    assert_eq!(h.state().items[3], "Opening", "nowhere further down");
    key(&mut h, Key::ArrowUp, Modifiers::ALT);
    assert_eq!(h.state().items, ["Lights up", "Drop", "Opening", "Encore"]);
    // Without Alt the arrows are not a move.
    key(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(h.state().items[2], "Opening");
    h.run();
}

#[test]
fn the_move_is_read_aloud() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    key(&mut h, Key::Tab, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    assert!(
        h.query_by_role_and_label(Role::Alert, "Moved to place 2 of 4")
            .is_some()
    );
    let mut h = list(Theme::default(), &CUES);
    h.state_mut().words = true;
    h.run();
    key(&mut h, Key::Tab, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    assert!(
        h.query_by_role_and_label(Role::Alert, "עבר למקום 3 מתוך 4")
            .is_some(),
        "in the app's words"
    );
    h.run();
}

#[test]
fn the_grip_has_a_name() {
    let mut h = list(Theme::default(), &CUES);
    h.run();
    assert_eq!(
        h.query_all_by_role_and_label(Role::Button, "Move").count(),
        4
    );
    let mut h = list(Theme::default(), &CUES);
    h.state_mut().words = true;
    h.run();
    let grip = h.get_by_role_and_label(Role::Button, "Move Drop");
    assert!(grip.rect().left() < AREA.left() + 32.0);
    key(&mut h, Key::Tab, Modifiers::NONE);
    assert!(
        h.get_by_role_and_label(Role::Button, "Move Opening")
            .accesskit_node()
            .is_focused()
    );
}

// ---- After the review of 3b ----

#[test]
fn a_drop_past_an_equal_row_stays_where_it_was_let_go() {
    let mut h = list(Theme::default(), &["Cue", "Cue", "Drop"]);
    h.run();
    let first = h
        .query_all_by_label("Cue")
        .map(|n| n.rect().top())
        .fold(f32::MAX, f32::min);
    let at = pos2(AREA.left() + 16.0, first + 8.0);
    press(&mut h, at);
    let at = carry(&mut h, at, 4.0, 12);
    h.run();
    release(&mut h, at);
    // The row let go settles from where it was; its twin stays at the top.
    for _ in 0..6 {
        h.step();
        let tops: Vec<f32> = h
            .query_all_by_label("Cue")
            .map(|n| n.rect().top())
            .collect();
        assert!(
            tops.iter().any(|t| (t - first).abs() < 0.5),
            "one stays at the top: {tops:?}"
        );
        assert!(
            tops.iter()
                .all(|t| (t - first).abs() < 0.5 || *t > first + 30.0),
            "the other comes down to its place, not up past it: {tops:?}"
        );
    }
    h.run();
}

#[test]
fn alt_arrows_carry_a_row_past_its_twin() {
    let mut h = list(Theme::default(), &["Cue", "Cue", "Drop"]);
    h.run();
    key(&mut h, Key::Tab, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    key(&mut h, Key::ArrowDown, Modifiers::ALT);
    assert_eq!(h.state().items, ["Cue", "Drop", "Cue"]);
    h.run();
}

#[test]
fn reduced_motion_reorders_without_gliding() {
    let mut h = list(Theme::default().reduced_motion(true), &CUES);
    h.run();
    let before = top(&h, "Lights up");
    let at = grip(&h, "Opening");
    press(&mut h, at);
    let at = carry(&mut h, at, 6.0, 5);
    let at = carry(&mut h, at + vec2(0.0, 30.0), 0.0, 1);
    assert!(
        (top(&h, "Lights up") - (before - 38.0)).abs() < 0.5,
        "at its new place at once"
    );
    h.run();
    assert!(
        held_card(&h).is_none_or(|r| r.width() < AREA.width() + 5.0),
        "the held row does not grow (only its shadow shows)"
    );
    release(&mut h, at);
    h.run();
}
