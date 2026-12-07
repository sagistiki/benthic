//! Moving between pages, as Shared axis: both move a short way along the reading direction
//! as they cross-fade; back runs the other way.

use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::motion::Pages;
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Button;

const NAMES: [&str; 3] = ["One", "Two", "Three"];
const AT: Rect = Rect {
    min: pos2(100.0, 100.0),
    max: pos2(500.0, 400.0),
};

struct S {
    page: usize,
    clicked: Vec<&'static str>,
    same: bool,
}

fn page(theme: Theme, same: bool) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let mut child = ui.new_child(UiBuilder::new().max_rect(AT));
                let (page, clicked, same) = (s.page, &mut s.clicked, s.same);
                Pages::new(&page)
                    .order(|k| *k as i64)
                    .show(&mut child, |ui, k| {
                        let name = if same { "Same" } else { NAMES[*k] };
                        if ui.add(Button::secondary(name).min_width(160.0)).clicked() {
                            clicked.push(NAMES[*k]);
                        }
                    });
            },
            S {
                page: 0,
                clicked: Vec::new(),
                same,
            },
        )
}

fn left(h: &Harness<'_, S>, name: &str) -> f32 {
    h.get_by_label(name).rect().left()
}

fn click_at(h: &Harness<'_, impl Sized>, at: Pos2) {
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

#[test]
fn a_new_page_moves_in_from_the_reading_end() {
    let mut h = page(Theme::default(), false);
    h.run();
    let rest = left(&h, "One");
    h.state_mut().page = 1;
    h.step();
    h.step();
    assert!(
        left(&h, "Two") > rest + 5.0,
        "from the right: {}",
        left(&h, "Two")
    );
    h.run();
    assert!((left(&h, "Two") - rest).abs() < 0.5, "at its place");
}

#[test]
fn in_hebrew_forward_comes_from_the_left() {
    let mut h = page(Theme::default().direction(Direction::Rtl), false);
    h.run();
    let rest = left(&h, "One");
    h.state_mut().page = 1;
    h.step();
    h.step();
    assert!(
        left(&h, "Two") < rest - 5.0,
        "from the left: {}",
        left(&h, "Two")
    );
}

#[test]
fn going_back_runs_the_other_way() {
    let mut h = page(Theme::default(), false);
    h.state_mut().page = 1;
    h.run();
    let rest = left(&h, "Two");
    h.state_mut().page = 0;
    h.step();
    h.step();
    assert!(
        left(&h, "One") < rest - 5.0,
        "back comes from the left: {}",
        left(&h, "One")
    );
}

#[test]
fn only_the_new_page_takes_clicks() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.state_mut().page = 1;
    // (Early in the move: the old page fades out in its first half.)
    h.step();
    h.step();
    // A press where only the old page's button is (it moved back, the new one forward).
    let old = h.get_by_label("One").rect();
    let new = h.get_by_label("Two").rect();
    let only_old = pos2((old.left() + new.left()) / 2.0, old.center().y);
    assert!(old.contains(only_old) && !new.contains(only_old));
    click_at(&h, only_old);
    h.step();
    h.step();
    assert!(h.state().clicked.is_empty(), "the old page takes nothing");
    let at = h.get_by_label("Two").rect().center();
    click_at(&h, at);
    h.step();
    h.step();
    assert_eq!(
        h.state().clicked,
        vec!["Two"],
        "the new page takes clicks at once"
    );
}

#[test]
fn after_the_move_only_the_new_page_is_drawn() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.state_mut().page = 1;
    h.step();
    assert!(h.query_by_label("One").is_some(), "both while it moves");
    h.run();
    assert!(h.query_by_label("One").is_none());
    assert!(h.query_by_label("Two").is_some());
}

#[test]
fn a_change_mid_move_starts_from_there() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.state_mut().page = 1;
    h.step();
    h.step();
    // Early in the move (One still mostly in sight), a third page: One stays the old one.
    h.state_mut().page = 2;
    h.step();
    assert!(h.query_by_label("One").is_some(), "the page in sight stays");
    assert!(
        h.query_by_label("Two").is_none(),
        "the half-arrived one goes"
    );
    assert!(h.query_by_label("Three").is_some());
    h.run();
    assert!(h.query_by_label("One").is_none());
}

#[test]
fn the_same_page_twice_does_not_clash() {
    let mut h = page(Theme::default(), true);
    h.run();
    h.state_mut().page = 1;
    // (Early in the move: the old page fades out in its first half.)
    h.step();
    h.step();
    let both: Vec<Rect> = h.query_all_by_label("Same").map(|n| n.rect()).collect();
    assert_eq!(both.len(), 2, "two buttons, one per page");
    assert!((both[0].left() - both[1].left()).abs() > 1.0);
}

#[test]
fn reduced_motion_only_fades() {
    let mut h = page(Theme::default().reduced_motion(true), false);
    h.run();
    let rest = left(&h, "One");
    h.state_mut().page = 1;
    h.step();
    assert!((left(&h, "Two") - rest).abs() < 0.5, "no offset");
}

#[test]
fn pages_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "pages_mid_night"),
        (Mode::Light, Direction::Rtl, "pages_mid_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(360.0, 160.0))
            .with_pixels_per_point(2.0)
            .with_step_dt(1.0 / 60.0)
            .with_max_steps(120)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, page: &mut usize| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let current = *page;
                    Pages::new(&current).show(ui, |ui, k| {
                        ui.add(
                            photophore::text::Text::new(NAMES[*k])
                                .style(photophore::text::TextStyle::Title),
                        );
                        ui.add(Button::secondary("Open"));
                    });
                },
                0usize,
            );
        h.run();
        *h.state_mut() = 1;
        for _ in 0..3 {
            h.step();
        }
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---- After the review of 3a ----

use egui::{Align, Layout, Shape};
use photophore::motion::PagesLook;
use photophore::text::Text;

/// Every text shape painted last frame: its words, its left edge, its opacity.
fn painted(h: &Harness<'_, impl Sized>) -> Vec<(String, f32, f32)> {
    fn walk(shape: &Shape, out: &mut Vec<(String, f32, f32)>) {
        match shape {
            Shape::Text(t) => {
                // (A layer's opacity reaches text as its factor or in its colours.)
                let ink = t
                    .galley
                    .rows
                    .iter()
                    .flat_map(|r| r.visuals.mesh.vertices.iter())
                    .map(|v| v.color.a() as f32 / 255.0)
                    .fold(None, |m: Option<f32>, a| Some(m.map_or(a, |m| m.max(a))))
                    .unwrap_or(1.0);
                out.push((
                    t.galley.text().to_owned(),
                    t.pos.x + t.galley.rect.left(),
                    t.opacity_factor * ink,
                ));
            }
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

struct P {
    page: usize,
    /// Each page's Ui id, every time it is drawn.
    ids: Vec<(usize, egui::Id)>,
}

fn slide(look: PagesLook, theme: Theme, layout: Layout) -> Harness<'static, P> {
    Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, p: &mut P| {
                photophore::install(ui.ctx(), theme);
                // As in an app: egui's own fade of new areas is on.
                ui.ctx().all_styles_mut(|s| s.animation_time = 0.2);
                let mut child = ui.new_child(UiBuilder::new().max_rect(AT).layout(layout));
                let (page, ids) = (p.page, &mut p.ids);
                Pages::new(&page)
                    .look(look)
                    .order(|k| *k as i64)
                    .show(&mut child, |ui, k| {
                        ids.push((*k, ui.scope_id()));
                        ui.add(Text::new(NAMES[*k]));
                    });
            },
            P {
                page: 0,
                ids: Vec::new(),
            },
        )
}

#[test]
fn the_old_page_is_seen_from_the_first_frame() {
    // (Shared axis: on the first frame the old page has hardly moved and is nearly opaque.)
    let mut h = slide(PagesLook::SharedAxis, Theme::default(), Layout::default());
    h.run();
    h.state_mut().page = 1;
    h.step();
    let old = painted(&h)
        .into_iter()
        .find(|(t, ..)| t == "One")
        .expect("the old page is painted on the move's first frame");
    assert!(old.2 > 0.7, "no fade in of the leaving page: {}", old.2);
}

#[test]
fn the_old_page_leaves_past_the_window_edge() {
    let mut h = slide(PagesLook::Slide, Theme::default(), Layout::default());
    h.run();
    let rest = h.get_by_label("One").rect().left();
    h.state_mut().page = 1;
    for _ in 0..6 {
        h.step();
    }
    let x = h.get_by_label("One").rect().left();
    assert!(
        x < rest - 150.0,
        "it slides out, even past x 0: {x} vs {rest}"
    );
}

#[test]
fn the_old_page_keeps_the_parent_layout() {
    let theme = Theme::default().reduced_motion(true);
    let mut h = slide(
        PagesLook::SharedAxis,
        theme,
        Layout::top_down(Align::Center),
    );
    h.run();
    let before = h.get_by_label("One").rect().center().x;
    h.state_mut().page = 1;
    h.step();
    h.step();
    let during = h.get_by_label("One").rect().center().x;
    assert!(
        (during - before).abs() < 0.5,
        "still centred: {during} vs {before}"
    );
}

#[test]
fn the_old_page_keeps_its_state() {
    let mut h = slide(PagesLook::Slide, Theme::default(), Layout::default());
    h.run();
    h.state_mut().page = 1;
    h.step();
    h.step();
    let ids: Vec<egui::Id> = h
        .state()
        .ids
        .iter()
        .filter(|(k, _)| *k == 0)
        .map(|(_, id)| *id)
        .collect();
    assert!(ids.len() > 2);
    assert!(
        ids.iter().all(|id| *id == ids[0]),
        "the leaving page keeps its Ui id, so its widgets keep their state"
    );
}

#[test]
fn going_back_mid_move_turns_around() {
    let mut h = slide(PagesLook::Slide, Theme::default(), Layout::default());
    h.run();
    let rest = h.get_by_label("One").rect().left();
    h.state_mut().page = 1;
    h.step();
    h.step();
    h.step();
    let away = h.get_by_label("One").rect().left();
    assert!(away < rest - 20.0, "on its way out: {away}");
    h.state_mut().page = 0;
    h.step();
    let ones = h.query_all_by_label("One").count();
    assert_eq!(ones, 1, "the page that comes back is drawn once");
    let back = h.get_by_label("One").rect().left();
    assert!(
        back < rest - 5.0 && back >= away - 1.0,
        "it turns around from where it was: {back} (away {away}, rest {rest})"
    );
    h.run();
    assert!((h.get_by_label("One").rect().left() - rest).abs() < 0.5);
    assert!(h.query_by_label("Two").is_none(), "the other page is gone");
}

#[test]
fn two_pages_without_a_salt_keep_apart() {
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, pages: &mut (usize, usize)| {
                photophore::install(ui.ctx(), Theme::default());
                let (a, b) = *pages;
                Pages::new(&a).show(ui, |ui, k| {
                    ui.add(Text::new(["A0", "A1"][*k]));
                });
                Pages::new(&b).show(ui, |ui, k| {
                    ui.add(Text::new(["B0", "B1", "B2"][*k]));
                });
            },
            (0usize, 2usize),
        );
    assert!(h.try_run().is_ok(), "both settle");
    h.state_mut().0 = 1;
    h.step();
    assert!(h.query_by_label("B2").is_some());
    assert!(h.try_run().is_ok(), "the move ends");
    assert!(h.query_by_label("A0").is_none() && h.query_by_label("A1").is_some());
}

// ---- The 3a leftovers ----

use egui::Key;
use egui_kittest::kittest::NodeT;

fn key(h: &Harness<'_, impl Sized>, key: Key) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
}

#[test]
fn the_old_page_takes_no_keyboard_focus() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.state_mut().page = 1;
    key(&h, Key::Tab);
    h.step();
    h.step();
    assert!(h.query_by_label("One").is_some(), "still moving");
    assert!(
        !h.get_by_label("One").accesskit_node().is_focused(),
        "Tab does not land on the leaving page"
    );
    assert!(
        h.get_by_label("Two").accesskit_node().is_focused(),
        "it lands on the new one"
    );
}

#[test]
fn screen_readers_do_not_read_the_old_page() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.state_mut().page = 1;
    h.step();
    h.step();
    let hidden = |label: &str| {
        let mut node = Some(h.get_by_label(label).accesskit_node());
        while let Some(n) = node {
            if n.is_hidden() {
                return true;
            }
            node = n.parent();
        }
        false
    };
    assert!(
        hidden("One"),
        "the leaving page is hidden from screen readers"
    );
    assert!(!hidden("Two"), "the new page is read");
}

#[test]
fn a_shortcut_read_in_a_page_fires_once() {
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, s: &mut (usize, Vec<usize>)| {
                photophore::install(ui.ctx(), Theme::default());
                let (page, fired) = (s.0, &mut s.1);
                Pages::new(&page).show(ui, |ui, k| {
                    ui.add(Text::new(NAMES[*k]));
                    if ui.input(|i| i.key_pressed(Key::A)) {
                        fired.push(*k);
                    }
                });
            },
            (0usize, Vec::new()),
        );
    h.run();
    h.state_mut().0 = 1;
    h.step();
    key(&h, Key::A);
    h.step();
    assert!(h.query_by_label("One").is_some(), "still moving");
    assert_eq!(h.state().1, vec![1], "only the new page hears it");
}

#[test]
fn pages_in_a_row_take_only_their_width() {
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 200.0))
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            ui.horizontal(|ui| {
                Pages::new(&0usize).show(ui, |ui, k| {
                    ui.add(Text::new(NAMES[*k]));
                });
                ui.add(Text::new("After"));
            });
        });
    h.run();
    let one = h.get_by_label("One").rect();
    let after = h.get_by_label("After").rect();
    assert!(
        after.left() < one.right() + 40.0,
        "the next thing in the row follows the page: {} vs {}",
        after.left(),
        one.right()
    );
}

#[test]
fn two_copies_of_one_page_raise_no_id_warning() {
    let mut h = page(Theme::default(), true);
    h.run();
    h.state_mut().page = 1;
    h.step();
    h.step();
    let ids: Vec<_> = h
        .query_all_by_label("Same")
        .map(|n| n.accesskit_node().id())
        .collect();
    assert_eq!(ids.len(), 2, "both copies drawn");
    assert_ne!(ids[0], ids[1], "each copy has its own ids");
    let warnings: Vec<String> = painted(&h)
        .into_iter()
        .map(|(t, ..)| t)
        .filter(|t| t.contains('🔥'))
        .collect();
    assert!(warnings.is_empty(), "no id clash: {warnings:?}");
    let new = h
        .query_all_by_label("Same")
        .map(|n| n.rect())
        .max_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap();
    // (The pointer comes first, then the press: as a hand does.)
    h.event(Event::PointerMoved(new.center()));
    h.step();
    click_at(&h, new.center());
    h.step();
    h.step();
    assert_eq!(h.state().clicked, vec!["Two"], "the new copy answers");
}

// ---- 3b: a page's history ----

/// Pages with a history, each page a numbered label.
fn history() -> Harness<'static, usize> {
    Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, page: &mut usize| {
                photophore::install(ui.ctx(), Theme::default());
                let mut child = ui.new_child(UiBuilder::new().max_rect(AT));
                Pages::with_history(page).show(&mut child, |ui, k| {
                    ui.add(Text::new(&format!("Page {k}")));
                });
            },
            0usize,
        )
}

fn go(h: &mut Harness<'static, usize>, to: usize) {
    *h.state_mut() = to;
    h.run();
}

/// Two frames into a move to `to`: does the page come from the right (+1) or the left (-1)?
fn comes_from(h: &mut Harness<'static, usize>, to: usize) -> f32 {
    let rest = h.get_by_label(&format!("Page {}", h.state())).rect().left();
    *h.state_mut() = to;
    h.step();
    h.step();
    let x = h.get_by_label(&format!("Page {to}")).rect().left();
    h.run();
    (x - rest).signum()
}

#[test]
fn going_to_the_previous_page_runs_back() {
    let mut h = history();
    h.run();
    assert_eq!(
        comes_from(&mut h, 1),
        1.0,
        "a new page comes from the right"
    );
    assert_eq!(
        comes_from(&mut h, 0),
        -1.0,
        "the page before comes from the left"
    );
    assert_eq!(
        comes_from(&mut h, 1),
        1.0,
        "and the one after it from the right"
    );
}

#[test]
fn a_new_page_clears_what_was_ahead() {
    let mut h = history();
    h.run();
    go(&mut h, 1);
    go(&mut h, 2);
    go(&mut h, 1); // back: 2 is ahead
    go(&mut h, 5); // a new page: nothing ahead any more
    assert_eq!(comes_from(&mut h, 1), -1.0, "1 is behind");
    assert_eq!(
        comes_from(&mut h, 2),
        1.0,
        "2 is a new page now, not one ahead"
    );
    assert_eq!(comes_from(&mut h, 1), -1.0);
}

#[test]
fn history_keeps_sixteen() {
    let mut h = history();
    h.run();
    for p in 1..=20 {
        go(&mut h, p);
    }
    // Behind 20: 4 to 19 (sixteen); back down to 4, each a move back.
    for p in (4..=19).rev() {
        assert_eq!(comes_from(&mut h, p), -1.0, "{p} is behind");
    }
    assert_eq!(comes_from(&mut h, 3), 1.0, "3 was let go");
}

// ---- 3b: swiping between pages (Follow) ----

use egui::{MouseWheelSource, MouseWheelUnit, ScrollArea, TouchPhase};

/// What a swipe test keeps: the page, and the horizontal scroll left after the pages.
struct W {
    page: usize,
    left_over: f32,
    left_over_y: f32,
}

/// Pages with a history; page `wide` holds a horizontal scroll area, page `tall` a vertical
/// one, every other page a button and its name.
fn swiping(theme: Theme, wide: Option<usize>, tall: Option<usize>) -> Harness<'static, W> {
    Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, w: &mut W| {
                photophore::install(ui.ctx(), theme);
                let mut child = ui.new_child(UiBuilder::new().max_rect(AT));
                Pages::with_history(&mut w.page).show(&mut child, |ui, k| {
                    ui.add(Text::new(&format!("Page {k}")));
                    if Some(*k) == wide {
                        ScrollArea::horizontal().id_salt("wide").show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for i in 0..30 {
                                    ui.add(Text::new(&format!("Cell {i}")));
                                }
                            });
                        });
                    } else if Some(*k) == tall {
                        ScrollArea::vertical()
                            .id_salt("tall")
                            .max_height(120.0)
                            .show(ui, |ui| {
                                for i in 0..30 {
                                    ui.add(Text::new(&format!("Row {i}")));
                                }
                            });
                    } else {
                        ui.add(Button::secondary(&format!("Open {k}")));
                    }
                });
                w.left_over = ui.input(|i| i.smooth_scroll_delta.x);
                w.left_over_y = ui.input(|i| i.smooth_scroll_delta.y);
            },
            W {
                page: 0,
                left_over: 0.0,
                left_over_y: 0.0,
            },
        )
}

fn wheel(h: &Harness<'_, W>, delta: egui::Vec2, phase: TouchPhase, source: MouseWheelSource) {
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase,
        source,
        modifiers: Modifiers::NONE,
    });
}

/// Fingers down over the pages, moving `dx` a frame for `frames` frames (still down).
fn fingers(h: &mut Harness<'static, W>, dx: f32, frames: usize) {
    // On the page's content (its name and button, at the top of the area).
    fingers_at(h, AT.min + vec2(40.0, 20.0), dx, frames);
}

fn fingers_at(h: &mut Harness<'static, W>, at: Pos2, dx: f32, frames: usize) {
    h.event(Event::PointerMoved(at));
    wheel(
        h,
        egui::Vec2::ZERO,
        TouchPhase::Start,
        MouseWheelSource::Trackpad,
    );
    h.step();
    more(h, dx, frames);
}

/// The same fingers, moving on.
fn more(h: &mut Harness<'static, W>, dx: f32, frames: usize) {
    for _ in 0..frames {
        wheel(
            h,
            vec2(dx, 0.0),
            TouchPhase::Move,
            MouseWheelSource::Trackpad,
        );
        h.step();
    }
    h.step();
}

fn lift(h: &mut Harness<'static, W>) {
    wheel(
        h,
        egui::Vec2::ZERO,
        TouchPhase::End,
        MouseWheelSource::Trackpad,
    );
    h.step();
}

fn on(h: &mut Harness<'static, W>, page: usize) {
    h.state_mut().page = page;
    h.run();
}

fn x_of(h: &Harness<'_, W>, label: &str) -> f32 {
    h.get_by_label(label).rect().left()
}

#[test]
fn two_fingers_pull_the_page_back() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    let rest = x_of(&h, "Page 0");
    on(&mut h, 1);
    fingers(&mut h, 10.0, 12);
    let x = x_of(&h, "Page 1");
    assert!((x - (rest + 120.0)).abs() < 1.0, "with the fingers: {x}");
    assert!(h.query_by_label("Page 0").is_some(), "the page under shows");
    wheel(
        &h,
        vec2(10.0, 0.0),
        TouchPhase::Move,
        MouseWheelSource::Trackpad,
    );
    h.step();
    assert_eq!(h.state().left_over, 0.0, "the swipe takes the scroll");
}

#[test]
fn in_hebrew_back_is_to_the_left() {
    let mut h = swiping(Theme::default().direction(Direction::Rtl), None, None);
    h.run();
    on(&mut h, 1);
    let rest = x_of(&h, "Page 1");
    fingers(&mut h, -10.0, 12);
    assert!((x_of(&h, "Page 1") - (rest - 120.0)).abs() < 1.0);
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 1, "not past half");
}

#[test]
fn letting_go_past_half_goes_back() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    let rest = x_of(&h, "Page 0");
    on(&mut h, 1);
    fingers(&mut h, 10.0, 24);
    lift(&mut h);
    assert_eq!(h.state().page, 0, "the app's page is the one before");
    let x = x_of(&h, "Page 1");
    assert!(
        x > rest + 240.0,
        "the move goes on from where it was let go: {x}"
    );
    h.run();
    assert!(h.query_by_label("Page 1").is_none());
    assert!((x_of(&h, "Page 0") - rest).abs() < 0.5);
}

#[test]
fn letting_go_before_half_springs_back() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    let rest = x_of(&h, "Page 0");
    on(&mut h, 1);
    fingers(&mut h, 10.0, 12);
    lift(&mut h);
    h.step();
    assert!(x_of(&h, "Page 1") > rest + 10.0, "on its way back");
    h.run();
    assert_eq!(h.state().page, 1);
    assert!((x_of(&h, "Page 1") - rest).abs() < 0.5);
    assert!(
        h.query_by_label("Page 0").is_none(),
        "the page under is gone"
    );
}

#[test]
fn a_quick_throw_goes_back() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    fingers(&mut h, 30.0, 4);
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 0, "120 at 1800 a second is a throw");
}

#[test]
fn swiping_forward_again() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    fingers(&mut h, 10.0, 24);
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 0);
    let rest = x_of(&h, "Page 0");
    fingers(&mut h, -10.0, 12);
    let x = x_of(&h, "Page 1");
    assert!(
        (x - (rest + 400.0 - 120.0)).abs() < 1.0,
        "the page ahead comes in from the right with the fingers: {x}"
    );
    more(&mut h, -10.0, 12);
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 1);
}

#[test]
fn a_vertical_scroll_is_not_a_swipe() {
    let mut h = swiping(Theme::default(), None, Some(1));
    h.run();
    on(&mut h, 1);
    let rest = x_of(&h, "Page 1");
    let over = h.get_by_label("Row 1").rect().center();
    // Mostly down: never a swipe, however it goes on.
    h.event(Event::PointerMoved(over));
    wheel(
        &h,
        egui::Vec2::ZERO,
        TouchPhase::Start,
        MouseWheelSource::Trackpad,
    );
    h.step();
    wheel(
        &h,
        vec2(4.0, -20.0),
        TouchPhase::Move,
        MouseWheelSource::Trackpad,
    );
    h.step();
    for _ in 0..20 {
        wheel(
            &h,
            vec2(15.0, 0.0),
            TouchPhase::Move,
            MouseWheelSource::Trackpad,
        );
        h.step();
    }
    assert!((x_of(&h, "Page 1") - rest).abs() < 0.5, "the page stays");
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 1);
    // Once a swipe runs, up and down scroll nothing.
    let row = h.get_by_label("Row 0").rect().top();
    fingers_at(&mut h, over, 10.0, 6);
    for _ in 0..6 {
        wheel(
            &h,
            vec2(10.0, -15.0),
            TouchPhase::Move,
            MouseWheelSource::Trackpad,
        );
        h.step();
    }
    h.step();
    assert!(
        (h.get_by_label("Row 0").rect().top() - row).abs() < 0.5,
        "the rows do not scroll under a swipe"
    );
}

#[test]
fn momentum_after_letting_go_moves_nothing() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    let rest = x_of(&h, "Page 0");
    on(&mut h, 1);
    fingers(&mut h, 10.0, 12);
    lift(&mut h);
    let mut left_over = 0.0_f32;
    for _ in 0..30 {
        wheel(
            &h,
            vec2(20.0, 0.0),
            TouchPhase::Move,
            MouseWheelSource::Momentum,
        );
        h.step();
        left_over = left_over.max(h.state().left_over.abs());
    }
    assert_eq!(left_over, 0.0, "nothing around the pages scrolls on it");
    h.run();
    assert_eq!(h.state().page, 1, "it sprang back and stayed");
    assert!((x_of(&h, "Page 1") - rest).abs() < 0.5);
}

#[test]
fn an_inner_scroll_area_scrolls_first() {
    let mut h = swiping(Theme::default(), Some(1), None);
    h.run();
    on(&mut h, 1);
    on(&mut h, 2);
    on(&mut h, 1); // 2 is ahead
    let rest = x_of(&h, "Page 1");
    let cell = x_of(&h, "Cell 0");
    // Fingers to the left: the cells scroll; the page does not come.
    let over = h.get_by_label("Cell 2").rect().center();
    fingers_at(&mut h, over, -10.0, 12);
    assert!(x_of(&h, "Cell 0") < cell - 100.0, "the cells scrolled");
    assert!((x_of(&h, "Page 1") - rest).abs() < 0.5, "the page stays");
    assert!(h.query_by_label("Page 2").is_none());
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 1);
}

#[test]
fn no_swipe_without_history_or_a_page_back() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    let rest = x_of(&h, "Page 0");
    fingers(&mut h, 10.0, 12);
    assert!(
        (x_of(&h, "Page 0") - rest).abs() < 0.5,
        "nothing behind the first page"
    );
    wheel(
        &h,
        vec2(10.0, 0.0),
        TouchPhase::Move,
        MouseWheelSource::Trackpad,
    );
    h.step();
    assert!(h.state().left_over != 0.0, "the scroll is left for others");
    lift(&mut h);
    h.run();
    // Without a history: never.
    let mut plain = page(Theme::default(), false);
    plain.run();
    plain.state_mut().page = 1;
    plain.run();
    let rest = plain.get_by_label("Two").rect().left();
    plain.event(Event::PointerMoved(AT.center()));
    plain.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: egui::Vec2::ZERO,
        phase: TouchPhase::Start,
        source: MouseWheelSource::Trackpad,
        modifiers: Modifiers::NONE,
    });
    for _ in 0..12 {
        plain.event(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(10.0, 0.0),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Trackpad,
            modifiers: Modifiers::NONE,
        });
        plain.step();
    }
    assert!((plain.get_by_label("Two").rect().left() - rest).abs() < 0.5);
}

#[test]
fn the_page_under_takes_nothing() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    fingers(&mut h, 10.0, 12);
    let mut node = Some(h.get_by_label("Open 0").accesskit_node());
    let mut hidden = false;
    while let Some(n) = node {
        hidden |= n.is_hidden();
        node = n.parent();
    }
    assert!(hidden, "the page under is not read");
}

#[test]
fn reduced_motion_swipes_fade() {
    let mut h = swiping(Theme::default().reduced_motion(true), None, None);
    h.run();
    on(&mut h, 1);
    let rest = x_of(&h, "Page 1");
    fingers(&mut h, 10.0, 12);
    assert!((x_of(&h, "Page 1") - rest).abs() < 0.5, "no slide");
    assert!((x_of(&h, "Page 0") - rest).abs() < 0.5);
    more(&mut h, 10.0, 12);
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 0, "the gesture still works");
}

#[test]
fn pages_swipe_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "pages_swipe_night"),
        (Mode::Light, Direction::Rtl, "pages_swipe_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(360.0, 160.0))
            .with_pixels_per_point(2.0)
            .with_step_dt(1.0 / 60.0)
            .with_max_steps(120)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, w: &mut W| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let align = if look.rtl { Align::Max } else { Align::Min };
                    ui.with_layout(Layout::top_down(align), |ui| {
                        Pages::with_history(&mut w.page).show(ui, |ui, k| {
                            ui.add(
                                Text::new(["Shows", "Friday night"][*k])
                                    .style(photophore::text::TextStyle::Title),
                            );
                            ui.add(Button::secondary(["Open", "Play"][*k]));
                        });
                    });
                },
                W {
                    page: 0,
                    left_over: 0.0,
                    left_over_y: 0.0,
                },
            );
        h.run();
        on(&mut h, 1);
        let dx = if direction == Direction::Rtl {
            -9.0
        } else {
            9.0
        };
        h.event(Event::PointerMoved(pos2(180.0, 30.0)));
        wheel(
            &h,
            egui::Vec2::ZERO,
            TouchPhase::Start,
            MouseWheelSource::Trackpad,
        );
        h.step();
        more(&mut h, dx, 16);
        h.event(Event::PointerGone);
        h.step();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---- After the review of 3b ----

/// Pages with a history in `place` (a plain area, or a vertical scroll area), and a line of
/// text under them.
fn placed(in_scroll: bool) -> Harness<'static, W> {
    Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, w: &mut W| {
                photophore::install(ui.ctx(), Theme::default());
                let mut child = ui.new_child(UiBuilder::new().max_rect(AT));
                let mut body = |ui: &mut Ui| {
                    Pages::with_history(&mut w.page).show(ui, |ui, k| {
                        ui.add(Text::new(&format!("Page {k}")));
                    });
                    ui.add(Text::new("Below"));
                };
                if in_scroll {
                    // Far down a long page, scrolled to.
                    ScrollArea::vertical()
                        .vertical_scroll_offset(2000.0)
                        .show(&mut child, |ui| {
                            ui.add_space(2000.0);
                            body(ui);
                            ui.add_space(400.0);
                        });
                } else {
                    body(&mut child);
                }
            },
            W {
                page: 0,
                left_over: 0.0,
                left_over_y: 0.0,
            },
        )
}

#[test]
fn a_swipe_over_what_is_below_the_pages_is_not_one() {
    let mut h = placed(false);
    h.run();
    on(&mut h, 1);
    let rest = x_of(&h, "Page 1");
    let below = h.get_by_label("Below").rect().center();
    fingers_at(&mut h, below, 10.0, 12);
    assert!((x_of(&h, "Page 1") - rest).abs() < 0.5, "the pages stay");
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 1);
}

#[test]
fn pages_in_a_scroll_area_swipe_and_cover() {
    let mut h = placed(true);
    h.run();
    on(&mut h, 1);
    let rest = x_of(&h, "Page 1");
    let over = h.get_by_label("Page 1").rect().center();
    fingers_at(&mut h, over, 10.0, 12);
    assert!(
        (x_of(&h, "Page 1") - (rest + 120.0)).abs() < 1.0,
        "the page goes with the fingers"
    );
    // The sheet behind the top page covers the page under it, as tall as the pages.
    let page = h.get_by_label("Page 1").rect();
    let mut sheet = false;
    for clipped in &h.output().shapes {
        if let Shape::Rect(r) = &clipped.shape {
            sheet |= r.rect.height() >= page.height() && r.rect.left() > rest + 100.0;
        }
    }
    assert!(sheet, "a sheet behind the top page");
    lift(&mut h);
    h.run();
}

#[test]
fn a_swipe_back_over_an_inner_area_at_its_start() {
    let mut h = swiping(Theme::default(), Some(1), None);
    h.run();
    on(&mut h, 1);
    let over = h.get_by_label("Cell 2").rect().center();
    // The cells rest at their start: back is not theirs to take.
    fingers_at(&mut h, over, 10.0, 24);
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 0);
}

#[test]
fn a_wheel_of_unknown_source_is_not_a_swipe() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    let rest = x_of(&h, "Page 1");
    h.event(Event::PointerMoved(AT.center()));
    for _ in 0..12 {
        wheel(
            &h,
            vec2(10.0, 0.0),
            TouchPhase::Move,
            MouseWheelSource::Unknown,
        );
        h.step();
    }
    assert!((x_of(&h, "Page 1") - rest).abs() < 0.5);
    h.run();
    assert_eq!(h.state().page, 1);
}

#[test]
fn a_swipe_takes_up_and_down_from_its_first_frame() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    h.event(Event::PointerMoved(AT.min + vec2(40.0, 20.0)));
    wheel(
        &h,
        egui::Vec2::ZERO,
        TouchPhase::Start,
        MouseWheelSource::Trackpad,
    );
    h.step();
    wheel(
        &h,
        vec2(12.0, 4.0),
        TouchPhase::Move,
        MouseWheelSource::Trackpad,
    );
    h.step();
    assert_eq!(h.state().left_over, 0.0);
    assert_eq!(
        h.state().left_over_y,
        0.0,
        "nothing around scrolls up or down"
    );
    lift(&mut h);
    h.run();
}

#[test]
fn momentum_after_a_page_change_mid_swipe_moves_nothing() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    fingers(&mut h, 10.0, 12);
    h.state_mut().page = 2;
    h.step();
    lift(&mut h);
    let mut left_over = 0.0_f32;
    for _ in 0..20 {
        wheel(
            &h,
            vec2(20.0, 0.0),
            TouchPhase::Move,
            MouseWheelSource::Momentum,
        );
        h.step();
        left_over = left_over.max(h.state().left_over.abs());
    }
    assert_eq!(left_over, 0.0);
    h.run();
}

// ---- The 3b leftovers ----

#[test]
fn the_old_page_hears_no_clicks() {
    // (page, pages that heard a click or Shift, pages drawn this frame)
    type Heard = (usize, Vec<usize>, Vec<usize>);
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, s: &mut Heard| {
                photophore::install(ui.ctx(), Theme::default());
                s.2.clear();
                let (page, heard, drawn) = (s.0, &mut s.1, &mut s.2);
                Pages::new(&page).show(ui, |ui, k| {
                    drawn.push(*k);
                    ui.add(Text::new(NAMES[*k]));
                    if ui.input(|i| i.pointer.primary_clicked() || i.modifiers.shift) {
                        heard.push(*k);
                    }
                });
            },
            (0usize, Vec::new(), Vec::new()),
        );
    h.run();
    h.state_mut().0 = 1;
    click_at(&h, pos2(500.0, 450.0));
    h.step();
    assert_eq!(
        h.state().2,
        vec![1, 0],
        "both pages drawn as the click comes"
    );
    assert_eq!(h.state().1, vec![1], "only the new page hears the click");
}

#[test]
fn what_the_app_disabled_stays_disabled_as_its_page_leaves() {
    // (page, each control's page, name and whether it looks enabled, last frame)
    type Seen = (usize, Vec<(usize, &'static str, bool)>);
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, s: &mut Seen| {
                photophore::install(ui.ctx(), Theme::default());
                s.1.clear();
                let (k, seen) = (s.0, &mut s.1);
                Pages::new(&k).show(ui, |ui, k| {
                    let mut look = |ui: &mut Ui, name: &'static str| {
                        let id = ui.scope_id().with(name);
                        let rect = ui.allocate_space(vec2(80.0, 30.0)).1;
                        let (_, state) = photophore::widgets::control(ui, id, rect, true);
                        seen.push((*k, name, state.enabled));
                    };
                    look(ui, "on");
                    ui.add_enabled_ui(false, |ui| look(ui, "off"));
                });
            },
            (0usize, Vec::new()),
        );
    h.run();
    h.state_mut().0 = 1;
    h.step();
    let leaving: Vec<_> = h.state().1.iter().filter(|(k, ..)| *k == 0).collect();
    assert_eq!(
        leaving.len(),
        2,
        "the leaving page drawn: {:?}",
        h.state().1
    );
    assert!(
        leaving.iter().any(|(_, n, enabled)| *n == "on" && *enabled),
        "the leaving page keeps its look"
    );
    assert!(
        leaving
            .iter()
            .any(|(_, n, enabled)| *n == "off" && !*enabled),
        "what the app disabled stays so"
    );
}

#[test]
fn a_shaky_first_touch_still_swipes() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    let rest = x_of(&h, "Page 1");
    h.event(Event::PointerMoved(AT.min + vec2(40.0, 20.0)));
    wheel(
        &h,
        egui::Vec2::ZERO,
        TouchPhase::Start,
        MouseWheelSource::Trackpad,
    );
    h.step();
    wheel(
        &h,
        vec2(0.4, 0.5),
        TouchPhase::Move,
        MouseWheelSource::Trackpad,
    );
    h.step();
    more(&mut h, 10.0, 12);
    let x = x_of(&h, "Page 1");
    assert!((x - (rest + 120.4)).abs() < 1.5, "with the fingers: {x}");
    lift(&mut h);
    h.run();
}

#[test]
fn a_second_swipe_right_after_the_first() {
    let mut h = swiping(Theme::default(), None, None);
    h.run();
    on(&mut h, 1);
    on(&mut h, 2);
    fingers(&mut h, 10.0, 24);
    lift(&mut h);
    assert_eq!(h.state().page, 1);
    // At once, while the first move still runs.
    fingers(&mut h, 10.0, 60);
    lift(&mut h);
    h.run();
    assert_eq!(h.state().page, 0, "the second swipe is not lost");
}

// ---- After the review of 3c ----

#[test]
fn a_leaving_page_keeps_its_look_whatever_the_disabled_fade() {
    // An app whose disabled things do not fade at all (egui's disabled_alpha at 1).
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, s: &mut (usize, Vec<(usize, bool)>)| {
                photophore::install(ui.ctx(), Theme::default());
                ui.ctx()
                    .all_styles_mut(|st| st.visuals.disabled_alpha = 1.0);
                s.1.clear();
                let (k, seen) = (s.0, &mut s.1);
                Pages::new(&k).show(ui, |ui, k| {
                    let id = ui.scope_id().with("on");
                    let rect = ui.allocate_space(vec2(80.0, 30.0)).1;
                    let (_, state) = photophore::widgets::control(ui, id, rect, true);
                    seen.push((*k, state.enabled));
                });
            },
            (0usize, Vec::new()),
        );
    h.run();
    h.state_mut().0 = 1;
    h.step();
    assert!(
        h.state().1.contains(&(0, true)),
        "the leaving page's control looks enabled: {:?}",
        h.state().1
    );
}
