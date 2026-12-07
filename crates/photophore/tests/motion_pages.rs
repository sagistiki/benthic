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

fn click_at(h: &Harness<'_, S>, at: Pos2) {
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
