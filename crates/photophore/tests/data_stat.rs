//! Number tiles (row 42): the figure, what it is, how it moved, the last days as a small line.

mod common;

use egui::accesskit::Role;
use egui::{Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photophore::data::Stat;
use photophore::theme::{Direction, Theme};
use photophore::widgets::Tone;

const AREA: Rect = Rect {
    min: pos2(20.0, 20.0),
    max: pos2(220.0, 200.0),
};

struct S {
    moved: bool,
    trend: Vec<f32>,
    used: Rect,
}

fn tile(theme: Theme) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(240.0, 220.0))
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
                let mut stat = Stat::new("Plays", "12,480").trend(&s.trend);
                if s.moved {
                    stat = stat.moved("+8%", Tone::Good);
                }
                s.used = child.add(stat).rect;
            },
            S {
                moved: true,
                trend: vec![30.0, 42.0, 38.0, 55.0, 50.0, 72.0, 86.0],
                used: Rect::NOTHING,
            },
        )
}

fn at(h: &Harness<'_, S>, label: &str) -> Rect {
    h.get_by_role_and_label(Role::Label, label).rect()
}

#[test]
fn the_words_are_where_the_board_has_them() {
    let mut h = tile(Theme::default());
    h.run();
    let (what, figure, moved) = (at(&h, "Plays"), at(&h, "12,480"), at(&h, "+8%"));
    assert!((what.left() - (AREA.left() + 16.0)).abs() < 0.5, "{what:?}");
    assert!(
        (what.center().y - (AREA.top() + 22.0)).abs() < 1.0,
        "{what:?}"
    );
    assert!(
        (figure.left() - (AREA.left() + 16.0)).abs() < 1.5,
        "{figure:?}"
    );
    assert!(
        (figure.center().y - (AREA.top() + 52.0)).abs() < 1.5,
        "{figure:?}"
    );
    assert!(
        (moved.left() - (AREA.left() + 16.0)).abs() < 0.5,
        "{moved:?}"
    );
    assert!(
        (moved.center().y - (AREA.top() + 82.0)).abs() < 0.5,
        "{moved:?}"
    );
    assert!((moved.height() - 20.0).abs() < 0.5, "a badge 20 high");
    let used = h.state().used;
    assert!((used.height() - 104.0).abs() < 0.5, "104 high: {used:?}");
    assert!(
        (used.width() - AREA.width()).abs() < 0.5,
        "across the width: {used:?}"
    );
}

#[test]
fn in_hebrew_the_tile_turns_over() {
    let mut h = tile(Theme::default().direction(Direction::Rtl));
    h.run();
    let (what, figure, moved) = (at(&h, "Plays"), at(&h, "12,480"), at(&h, "+8%"));
    for r in [what, figure, moved] {
        assert!((r.right() - (AREA.right() - 16.0)).abs() < 1.5, "{r:?}");
    }
}

#[test]
fn the_trend_stays_in_the_tile() {
    for (moved, trend) in [
        (true, vec![30.0, 42.0, 86.0]),
        (false, vec![1.0, 2.0]),
        (true, vec![]),
        (true, vec![f32::NAN, 3.0]),
        (false, vec![4.0]),
        (true, vec![2.0, 2.0, 2.0]),
    ] {
        let mut h = tile(Theme::default());
        h.state_mut().moved = moved;
        h.state_mut().trend = trend.clone();
        h.run();
        let shapes = h.output().shapes.clone();
        assert!(common::bad_points(&shapes).is_empty(), "{trend:?}");
        // The line (the only path on the tile besides the card's outline) within the tile's
        // inner room.
        let inner = AREA.shrink2(vec2(16.0, 0.0)).expand(0.5);
        for c in &shapes {
            if let egui::Shape::Path(p) = &c.shape
                && !p.closed
            {
                for q in &p.points {
                    assert!(inner.contains(*q), "{trend:?}: {q:?}");
                }
            }
        }
    }
}

#[test]
fn without_a_badge_the_words_are_read() {
    let mut h = tile(Theme::default());
    h.state_mut().moved = false;
    h.run();
    let _ = at(&h, "Plays");
    let _ = at(&h, "12,480");
    assert!(h.query_by_role_and_label(Role::Label, "+8%").is_none());
}

#[test]
fn the_words_are_recorded_on_the_card() {
    let mut h = tile(Theme::default());
    h.run();
    photophore::record::start(&h.ctx);
    h.run();
    let lines = photophore::record::take(&h.ctx);
    for text in ["Plays", "12,480", "+8%"] {
        let l = lines.iter().find(|l| l.text == text).expect(text);
        assert!(l.under.is_some(), "{text} on a known ground");
    }
    let what = lines.iter().find(|l| l.text == "Plays").unwrap();
    assert!(what.strong && (what.size - 12.0).abs() < 0.01);
    let figure = lines.iter().find(|l| l.text == "12,480").unwrap();
    assert!(figure.strong && (figure.size - 26.0).abs() < 0.01);
}

#[test]
fn the_trend_stands_from_zero() {
    let mut h = tile(Theme::default());
    h.state_mut().trend = vec![50.0, 100.0];
    h.run();
    let line: Vec<egui::Pos2> = h
        .output()
        .shapes
        .iter()
        .find_map(|c| match &c.shape {
            egui::Shape::Path(p) if p.points.len() == 2 => Some(p.points.clone()),
            _ => None,
        })
        .expect("the trend's line");
    let (top, bottom) = (AREA.top() + 68.0, AREA.top() + 92.0);
    let high = bottom - (bottom - top) * 0.92;
    assert!(
        (line[1].y - high).abs() < 0.1,
        "the highest at 92%: {line:?}"
    );
    let half = bottom - (bottom - top) * 0.46;
    assert!(
        (line[0].y - half).abs() < 0.1,
        "half of it at half: {line:?}"
    );
    assert!(
        (line[1].x - (AREA.right() - 16.0)).abs() < 0.1,
        "to 16 from the end"
    );
}

#[test]
fn no_room_no_trend() {
    let mut h = Harness::builder()
        .with_size(vec2(240.0, 220.0))
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(pos2(20.0, 20.0), vec2(120.0, 104.0))),
            );
            child.add(
                Stat::new("Plays", "12")
                    .moved("Up a long way this week", Tone::Good)
                    .trend(&[1.0, 2.0, 3.0]),
            );
        });
    h.run();
    for c in h.output().shapes.iter() {
        if let egui::Shape::Path(p) = &c.shape
            && !p.closed
        {
            for q in &p.points {
                assert!(q.x <= 140.0 - 16.0 + 0.5, "the trend in the padding: {q:?}");
            }
        }
    }
}
