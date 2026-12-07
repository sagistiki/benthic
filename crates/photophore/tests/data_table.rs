//! The table (row 34): Lines as the main one, Hollow for short lists in a card or panel.

use egui::accesskit::Role;
use egui::{Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::data::{Column, Table, TableLook};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Tone;

const AREA: Rect = Rect {
    min: pos2(20.0, 20.0),
    max: pos2(620.0, 420.0),
};

const SHOWS: [(&str, &str, Tone, &str); 6] = [
    ("Friday night", "Live", Tone::Good, "128"),
    ("Warehouse set", "Draft", Tone::Plain, "132"),
    ("Sunrise", "Live", Tone::Good, "122"),
    ("Rehearsal 3", "Paused", Tone::Care, "96"),
    ("Open air", "Failed", Tone::Bad, "130"),
    ("ליל שישי", "Beta", Tone::Accent, "1028"),
];

struct T {
    chosen: Vec<usize>,
    look: TableLook,
    area: Rect,
}

fn table(theme: Theme) -> Harness<'static, T> {
    Harness::builder()
        .with_size(vec2(640.0, 440.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, t: &mut T| {
                photophore::install(ui.ctx(), theme);
                let mut child = ui.new_child(UiBuilder::new().max_rect(t.area));
                Table::new("shows", SHOWS.len())
                    .look(t.look)
                    .column(Column::text("Show").grow())
                    .column(Column::badge("Status").width(110.0))
                    .column(Column::number("BPM").width(70.0))
                    .column(Column::action())
                    .chosen(&mut t.chosen)
                    .show(&mut child, |cell| {
                        let (name, status, tone, bpm) = SHOWS[cell.row];
                        match cell.column {
                            0 => cell.text(name),
                            1 => cell.badge(status, tone),
                            2 => cell.number(bpm),
                            _ => cell.icon("more", "More"),
                        }
                    });
            },
            T {
                chosen: vec![1],
                look: TableLook::Lines,
                area: AREA,
            },
        )
}

fn rect_of(h: &Harness<'_, T>, label: &str) -> Rect {
    h.get_by_label(label).rect()
}

#[test]
fn the_cells_are_where_their_columns_are() {
    let mut h = table(Theme::default());
    h.run();
    let name = rect_of(&h, "Friday night");
    let bpm = rect_of(&h, "128");
    assert!(
        (name.left() - (AREA.left() + 42.0)).abs() < 1.5,
        "the first words after the box: {name:?}"
    );
    assert!(
        (bpm.right() - (AREA.right() - 44.0)).abs() < 1.5,
        "numbers end before the action: {bpm:?}"
    );
    assert!(
        rect_of(&h, "Warehouse set").top() > name.bottom(),
        "rows one under the other"
    );
    assert!(h.query_all_by_role(Role::CheckBox).count() >= SHOWS.len());
}

#[test]
fn numbers_line_up_by_their_digits() {
    let mut h = table(Theme::default());
    h.run();
    // "96" and "128" end at one line, and a digit takes the same room in both.
    let (a, b) = (rect_of(&h, "96"), rect_of(&h, "128"));
    assert!((a.right() - b.right()).abs() < 0.5);
    let digit = b.width() / 3.0;
    assert!((a.width() - 2.0 * digit).abs() < 0.5, "{a:?} {b:?}");
}

#[test]
fn in_hebrew_the_columns_turn_over() {
    let mut h = table(Theme::default().direction(Direction::Rtl));
    h.run();
    let name = rect_of(&h, "Friday night");
    let bpm = rect_of(&h, "128");
    assert!(
        (name.right() - (AREA.right() - 42.0)).abs() < 1.5,
        "words from the right: {name:?}"
    );
    assert!(
        (bpm.left() - (AREA.left() + 44.0)).abs() < 1.5,
        "numbers at the left end: {bpm:?}"
    );
}

#[test]
fn a_narrow_table() {
    let mut h = table(Theme::default());
    h.state_mut().area = Rect::from_min_size(pos2(20.0, 20.0), vec2(150.0, 300.0));
    h.run();
    let bpm = rect_of(&h, "128");
    assert!(
        bpm.right() <= 170.0 + 0.5,
        "nothing past the table's end: {bpm:?}"
    );
}

#[test]
fn tables_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, look, name) in [
        (
            Mode::Dark,
            Direction::Ltr,
            TableLook::Lines,
            "table_lines_night",
        ),
        (
            Mode::Light,
            Direction::Rtl,
            TableLook::Lines,
            "table_lines_day_rtl",
        ),
        (
            Mode::Dark,
            Direction::Ltr,
            TableLook::Hollow,
            "table_hollow_night",
        ),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(560.0, 360.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, chosen: &mut Vec<usize>| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let lk = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, lk.tokens.bg);
                    let mut child =
                        ui.new_child(UiBuilder::new().max_rect(ui.max_rect().shrink(16.0)));
                    Table::new("shows", SHOWS.len())
                        .look(look)
                        .column(Column::text("Show").grow())
                        .column(Column::badge("Status").width(110.0))
                        .column(Column::number("BPM").width(70.0))
                        .column(Column::action())
                        .chosen(chosen)
                        .show(&mut child, |cell| {
                            let (name, status, tone, bpm) = SHOWS[cell.row];
                            match cell.column {
                                0 => cell.text(name),
                                1 => cell.badge(status, tone),
                                2 => cell.number(bpm),
                                _ => cell.icon("more", "More"),
                            }
                        });
                },
                vec![1],
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---- The long list ----

/// A table of `rows` rows, at most 300 high, counting the cells asked for in the last frame.
fn long(rows: usize) -> Harness<'static, (usize, Vec<usize>)> {
    Harness::builder()
        .with_size(vec2(640.0, 440.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut (usize, Vec<usize>)| {
                photophore::install(ui.ctx(), Theme::default());
                s.0 = 0;
                let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
                let asked = &mut s.0;
                Table::new("long", rows)
                    .column(Column::text("Row").grow())
                    .column(Column::number("N").width(80.0))
                    .chosen(&mut s.1)
                    .max_height(300.0)
                    .show(&mut child, |cell| {
                        *asked += 1;
                        if cell.column == 0 {
                            cell.text(&format!("Row {}", cell.row))
                        } else {
                            cell.number(&format!("{}", cell.row * 7))
                        }
                    });
            },
            (0, Vec::new()),
        )
}

#[test]
fn ten_thousand_rows_draw_what_shows() {
    let mut h = long(10_000);
    h.run();
    let fit = ((300.0 - 36.0) / 44.0) as usize + 2;
    assert!(
        h.state().0 <= fit * 2,
        "{} cells asked for, at most {} rows show",
        h.state().0,
        fit
    );
    assert!(h.query_by_label("Row 0").is_some());
    assert!(h.query_by_label("Row 9999").is_none());
}

#[test]
fn scrolling_shows_later_rows() {
    let mut h = long(10_000);
    h.run();
    h.event(egui::Event::PointerMoved(pos2(200.0, 200.0)));
    for _ in 0..10 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert!(
        h.query_by_label("Row 0").is_none(),
        "scrolled past the first"
    );
    let shown: Vec<usize> = (0..200)
        .filter(|i| h.query_by_label(&format!("Row {i}")).is_some())
        .collect();
    assert!(
        !shown.is_empty() && shown[0] > 20,
        "later rows show: {shown:?}"
    );
}
