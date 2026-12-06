//! Toasts: Card.

mod common;

use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, vec2};
use egui_kittest::{Harness, SnapshotResults};
use photophore::feedback::{Toast, Toasts};
use photophore::text::install_fonts;
use photophore::theme::{Direction, Mode, Theme};

const SCREEN: Rect = Rect {
    min: Pos2::ZERO,
    max: Pos2::new(800.0, 600.0),
};

struct Page {
    ctx: Context,
}

impl Page {
    fn new(theme: Theme) -> Self {
        let ctx = Context::default();
        install_fonts(&ctx);
        photophore::install(&ctx, theme);
        Self { ctx }
    }
    /// A frame at `time`; returns the texts painted with their rects, and the actions taken.
    fn at(
        &self,
        time: f64,
        events: Vec<Event>,
    ) -> (
        Vec<(String, Rect)>,
        Vec<u64>,
        Vec<egui::epaint::ClippedShape>,
    ) {
        let input = RawInput {
            screen_rect: Some(SCREEN),
            time: Some(time),
            events,
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut taken = Vec::new();
        let mut out = self.ctx.run_ui(input, |ui| taken = Toasts::show(ui.ctx()));
        out.textures_delta.clear();
        let texts = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((
                    t.galley.text().to_owned(),
                    Rect::from_min_size(t.pos, t.galley.size()),
                )),
                _ => None,
            })
            .collect();
        (texts, taken, out.shapes)
    }
    /// Frames from `from` to `to` seconds, 30 a second; returns the last.
    fn run(&self, from: f64, to: f64) -> Vec<(String, Rect)> {
        let mut last = Vec::new();
        let mut t = from;
        while t <= to {
            last = self.at(t, vec![]).0;
            t += 1.0 / 30.0;
        }
        last
    }
}

fn shows(texts: &[(String, Rect)], title: &str) -> bool {
    texts.iter().any(|(t, _)| t == title)
}

#[test]
fn a_toast_shows_and_leaves_on_time() {
    let p = Page::new(Theme::default());
    Toasts::push(&p.ctx, Toast::good("Show saved"));
    assert!(shows(&p.run(0.0, 1.0), "Show saved"));
    assert!(shows(&p.run(1.0, 3.5), "Show saved"));
    assert!(!shows(&p.run(3.5, 5.0), "Show saved"), "gone after 4 s");
}

#[test]
fn hovering_holds_them() {
    let p = Page::new(Theme::default());
    Toasts::push(&p.ctx, Toast::good("Show saved"));
    let texts = p.run(0.0, 1.0);
    let at = texts
        .iter()
        .find(|(t, _)| t == "Show saved")
        .unwrap()
        .1
        .center();
    p.at(1.0, vec![Event::PointerMoved(at)]);
    assert!(shows(&p.run(1.0, 8.0), "Show saved"), "held while hovered");
    p.at(8.0, vec![Event::PointerMoved(Pos2::new(10.0, 10.0))]);
    assert!(!shows(&p.run(8.0, 13.0), "Show saved"), "and then it goes");
}

#[test]
fn at_most_four_and_the_rest_wait() {
    let p = Page::new(Theme::default());
    for i in 0..6 {
        Toasts::push(&p.ctx, Toast::info(format!("Toast {i}")));
    }
    let texts = p.run(0.0, 0.5);
    let showing: Vec<_> = (0..6)
        .filter(|i| shows(&texts, &format!("Toast {i}")))
        .collect();
    assert_eq!(showing, [0, 1, 2, 3]);
    let texts = p.run(0.5, 5.5);
    assert!(
        shows(&texts, "Toast 4") && shows(&texts, "Toast 5"),
        "the waiting ones come in"
    );
}

#[test]
fn from_the_right_they_stand_at_the_bottom_left() {
    for (direction, left) in [(Direction::Ltr, false), (Direction::Rtl, true)] {
        let p = Page::new(Theme::default().direction(direction));
        Toasts::push(&p.ctx, Toast::good("המופע נשמר"));
        let texts = p.run(0.0, 1.0);
        // (A Hebrew line is laid as runs, a word each: find one of its words.)
        let r = texts.iter().find(|(t, _)| t.contains("נשמר")).unwrap().1;
        assert_eq!(
            r.center().x < SCREEN.center().x,
            left,
            "{direction:?}: {r:?}"
        );
        assert!(r.center().y > SCREEN.center().y, "at the bottom: {r:?}");
    }
}

#[test]
fn close_and_action_by_keyboard() {
    let p = Page::new(Theme::default());
    let id = Toasts::push(&p.ctx, Toast::info("Cue 12 moved").action("Undo"));
    p.run(0.0, 0.5);
    let key = |k, pressed| Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    p.at(0.6, vec![key(Key::Tab, true)]);
    p.at(0.62, vec![key(Key::Tab, false)]);
    let (_, a, _) = p.at(0.64, vec![key(Key::Enter, true)]);
    let (_, b, _) = p.at(0.66, vec![key(Key::Enter, false)]);
    assert!(a.contains(&id) || b.contains(&id), "Undo by the keyboard");
    // a click on the close mark sends it away
    let id2 = Toasts::push(
        &p.ctx,
        Toast::care("Two lights did not answer").seconds(0.0),
    );
    let texts = p.run(1.0, 1.5);
    let r = texts
        .iter()
        .find(|(t, _)| t == "Two lights did not answer")
        .unwrap()
        .1;
    let close = Pos2::new(SCREEN.right() - 16.0 - 20.0, r.center().y);
    let button = |pressed| Event::PointerButton {
        pos: close,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    p.at(1.6, vec![Event::PointerMoved(close)]);
    p.at(1.62, vec![button(true)]);
    p.at(1.64, vec![button(false)]);
    assert!(
        !shows(&p.run(1.7, 2.5), "Two lights did not answer"),
        "closed"
    );
    let _ = id2;
}

#[test]
fn a_long_hebrew_toast_stays_on_screen() {
    let p = Page::new(Theme::default().direction(Direction::Rtl));
    Toasts::push(
        &p.ctx,
        Toast::bad("לא ניתן לייצא").text("הדיסק מלא ".repeat(300)),
    );
    let (_, _, shapes) = {
        p.run(0.0, 1.0);
        p.at(1.0, vec![])
    };
    for s in &shapes {
        let seen = s.shape.visual_bounding_rect().intersect(s.clip_rect);
        if seen.is_positive() {
            assert!(SCREEN.expand(1.0).contains_rect(seen), "{seen:?}");
        }
    }
}

#[test]
fn twenty_at_once_do_not_fall_over() {
    let p = Page::new(Theme::default());
    for i in 0..20 {
        Toasts::push(&p.ctx, Toast::info(format!("n{i}")).done(i as f32 / 20.0));
    }
    p.run(0.0, 2.0);
    let (_, _, shapes) = p.at(2.0, vec![]);
    assert!(common::bad_points(&shapes).is_empty());
}

#[test]
fn toasts_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [(Mode::Dark, "toasts_night"), (Mode::Light, "toasts_day")] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 340.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                Toasts::show(ui.ctx());
            });
        Toasts::push(&harness.ctx, Toast::good("Show saved").seconds(0.0));
        Toasts::push(
            &harness.ctx,
            Toast::info("Cue 12 moved")
                .text("It now starts at 01:24")
                .action("Undo")
                .seconds(0.0),
        );
        Toasts::push(
            &harness.ctx,
            Toast::bad("Could not export")
                .text("The disk is full")
                .seconds(0.0),
        );
        Toasts::push(
            &harness.ctx,
            Toast::info("Exporting show")
                .text("About a minute left")
                .done(0.62),
        );
        harness.run_steps(40);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
