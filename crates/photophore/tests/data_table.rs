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

/// A cell's words (the row is read by them too).
fn rect_of(h: &Harness<'_, T>, label: &str) -> Rect {
    h.get_by_role_and_label(Role::Label, label).rect()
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
    assert!(h.query_by_role_and_label(Role::Label, "Row 0").is_some());
    assert!(h.query_by_role_and_label(Role::Label, "Row 9999").is_none());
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
        h.query_by_role_and_label(Role::Label, "Row 0").is_none(),
        "scrolled past the first"
    );
    let shown: Vec<usize> = (0..200)
        .filter(|i| {
            h.query_by_role_and_label(Role::Label, &format!("Row {i}"))
                .is_some()
        })
        .collect();
    assert!(
        !shown.is_empty() && shown[0] > 20,
        "later rows show: {shown:?}"
    );
}

// ---- Choosing and sorting ----

use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::NodeT;
use photophore::data::Order;

struct C {
    rows: usize,
    chosen: Vec<usize>,
    sorted: Option<(usize, Order)>,
}

fn choosing(rows: usize, height: Option<f32>) -> Harness<'static, C> {
    Harness::builder()
        .with_size(vec2(640.0, 440.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, c: &mut C| {
                photophore::install(ui.ctx(), Theme::default());
                let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
                let mut table = Table::new("choose", c.rows)
                    .column(Column::text("Row").grow())
                    .column(Column::number("N").width(80.0))
                    .chosen(&mut c.chosen)
                    .sorted(&mut c.sorted);
                if let Some(h) = height {
                    table = table.max_height(h);
                }
                table.show(&mut child, |cell| {
                    if cell.column == 0 {
                        cell.text(&format!("Row {}", cell.row))
                    } else {
                        cell.number(&format!("{}", cell.row))
                    }
                });
            },
            C {
                rows,
                chosen: Vec::new(),
                sorted: None,
            },
        )
}

fn click(h: &mut Harness<'static, C>, at: Pos2, modifiers: Modifiers) {
    h.event(Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        });
    }
    h.run();
}

fn key(h: &mut Harness<'static, C>, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    h.run();
}

fn row_at(h: &Harness<'_, C>, row: usize) -> Pos2 {
    h.get_by_role_and_label(Role::Label, &format!("Row {row}"))
        .rect()
        .center()
        + vec2(120.0, 0.0)
}

#[test]
fn a_click_chooses_a_row() {
    let mut h = choosing(6, None);
    h.run();
    let at = row_at(&h, 2);
    click(&mut h, at, Modifiers::NONE);
    assert_eq!(h.state().chosen, [2]);
    let at = row_at(&h, 4);
    click(&mut h, at, Modifiers::NONE);
    assert_eq!(h.state().chosen, [4], "a click chooses that row alone");
    let at = row_at(&h, 1);
    click(&mut h, at, Modifiers::COMMAND);
    let mut chosen = h.state().chosen.clone();
    chosen.sort();
    assert_eq!(chosen, [1, 4], "with Cmd it adds");
}

#[test]
fn shift_chooses_a_run() {
    let mut h = choosing(6, None);
    h.run();
    let at = row_at(&h, 1);
    click(&mut h, at, Modifiers::NONE);
    let at = row_at(&h, 4);
    click(&mut h, at, Modifiers::SHIFT);
    let mut chosen = h.state().chosen.clone();
    chosen.sort();
    assert_eq!(chosen, [1, 2, 3, 4]);
}

#[test]
fn the_header_box_chooses_all() {
    let mut h = choosing(6, None);
    h.run();
    let all = h.get_by_label("All").rect().center();
    click(&mut h, all, Modifiers::NONE);
    assert_eq!(h.state().chosen.len(), 6);
    click(&mut h, all, Modifiers::NONE);
    assert!(h.state().chosen.is_empty());
}

#[test]
fn a_title_sorts() {
    let mut h = choosing(6, None);
    h.run();
    let title = h.get_by_label("N").rect().center();
    click(&mut h, title, Modifiers::NONE);
    assert_eq!(h.state().sorted, Some((1, Order::Up)));
    click(&mut h, title, Modifiers::NONE);
    assert_eq!(h.state().sorted, Some((1, Order::Down)));
    click(&mut h, title, Modifiers::NONE);
    assert_eq!(h.state().sorted, None);
}

#[test]
fn arrows_and_space() {
    let mut h = choosing(6, None);
    h.run();
    let at = row_at(&h, 1);
    click(&mut h, at, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(h.state().chosen, [2], "the arrow moves to the next row");
    key(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    let mut chosen = h.state().chosen.clone();
    chosen.sort();
    assert_eq!(chosen, [2, 3], "Shift takes the run");
    key(&mut h, Key::Space, Modifiers::NONE);
    let mut chosen = h.state().chosen.clone();
    chosen.sort();
    assert_eq!(chosen, [2], "Space lets the row go");
    key(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(h.state().chosen, [2]);
}

#[test]
fn select_all() {
    let mut h = choosing(6, None);
    h.run();
    let at = row_at(&h, 0);
    click(&mut h, at, Modifiers::NONE);
    key(&mut h, Key::A, Modifiers::COMMAND);
    assert_eq!(h.state().chosen.len(), 6);
}

#[test]
fn the_moved_to_row_scrolls_into_sight() {
    let mut h = choosing(500, Some(300.0));
    h.run();
    let at = row_at(&h, 0);
    click(&mut h, at, Modifiers::NONE);
    for _ in 0..20 {
        key(&mut h, Key::ArrowDown, Modifiers::NONE);
    }
    assert_eq!(h.state().chosen, [20]);
    let row = h.get_by_role_and_label(Role::Label, "Row 20").rect();
    assert!(
        row.top() >= AREA.top() && row.bottom() <= AREA.top() + 300.0 + 1.0,
        "{row:?}"
    );
}

#[test]
fn rows_going_away() {
    let mut h = choosing(10, None);
    h.run();
    let at = row_at(&h, 8);
    click(&mut h, at, Modifiers::NONE);
    h.state_mut().rows = 3;
    h.run();
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    key(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert!(
        h.state().chosen.iter().all(|r| *r < 3),
        "{:?}",
        h.state().chosen
    );
}

#[test]
fn the_table_is_read_as_a_table() {
    let mut h = choosing(6, None);
    h.run();
    let at = row_at(&h, 2);
    click(&mut h, at, Modifiers::NONE);
    assert!(h.query_by_role(Role::Table).is_some());
    let row = h.get_by_role_and_label(Role::Row, "Row 2");
    assert_eq!(row.accesskit_node().is_selected(), Some(true));
    assert_eq!(
        h.get_by_role_and_label(Role::Row, "Row 3")
            .accesskit_node()
            .is_selected(),
        Some(false)
    );
}

// ---- After the review of 4b ----

/// Items "Item 0".. shown in `order` (display → item), choosing items.
struct O {
    order: Vec<usize>,
    chosen: Vec<usize>,
    opened: Option<usize>,
}

fn ordered(rows: usize) -> Harness<'static, O> {
    Harness::builder()
        .with_size(vec2(640.0, 440.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, o: &mut O| {
                photophore::install(ui.ctx(), Theme::default());
                let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
                let order = o.order.clone();
                let r = Table::new("ordered", order.len())
                    .column(Column::text("Item").grow())
                    .column(Column::number("N").width(80.0))
                    .order(&order)
                    .chosen(&mut o.chosen)
                    .show(&mut child, |cell| {
                        if cell.column == 0 {
                            cell.text(&format!("Item {}", cell.item))
                        } else {
                            cell.number(&format!("{}", cell.item))
                        }
                    });
                if let Some(item) = r.opened_row {
                    o.opened = Some(item);
                }
            },
            O {
                order: (0..rows).collect(),
                chosen: Vec::new(),
                opened: None,
            },
        )
}

fn press_key<S>(h: &mut Harness<'static, S>, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    h.run();
}

fn click_at<S>(h: &mut Harness<'static, S>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    h.run();
}

fn item_at(h: &Harness<'_, O>, item: usize) -> Pos2 {
    h.get_by_role_and_label(Role::Label, &format!("Item {item}"))
        .rect()
        .center()
        + vec2(120.0, 0.0)
}

#[test]
fn the_choice_follows_the_data_through_a_sort() {
    let mut h = ordered(6);
    h.run();
    let at = item_at(&h, 2);
    click_at(&mut h, at);
    assert_eq!(h.state().chosen, [2]);
    h.state_mut().order = (0..6).rev().collect();
    h.run();
    assert_eq!(h.state().chosen, [2], "still the same item");
    let row = h.get_by_role_and_label(Role::Row, "Item 2");
    assert_eq!(row.accesskit_node().is_selected(), Some(true));
    // The keyboard goes on from where that item is now shown.
    press_key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(h.state().chosen, [1], "the next shown is item 1");
}

#[test]
fn the_table_is_one_tab_stop_and_shows_where_it_is() {
    let mut h = ordered(4);
    h.run();
    // The stops: the table, the box that chooses all, and the four rows' boxes; the rows
    // themselves are not stops (the table is, and says which row it is on).
    let mut stops = std::collections::HashSet::new();
    for _ in 0..20 {
        press_key(&mut h, Key::Tab, Modifiers::NONE);
        if let Some(id) = h.ctx.memory(|m| m.focused()) {
            stops.insert(id);
        }
    }
    assert_eq!(stops.len(), 6, "rows are not tab stops of their own");
    // Tab into the table, then the arrows choose from the first row.
    let mut h = ordered(4);
    h.run();
    press_key(&mut h, Key::Tab, Modifiers::NONE);
    press_key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(h.state().chosen, [1], "from the first row, the next");
}

#[test]
fn enter_and_a_double_click_open_a_row() {
    let mut h = ordered(4);
    h.run();
    let at = item_at(&h, 2);
    click_at(&mut h, at);
    press_key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(h.state().opened, Some(2));
    h.state_mut().opened = None;
    // (Clicks within 0.3 s of the last are counted on: wait, so these two are a double.)
    for _ in 0..30 {
        h.step();
    }
    let at = item_at(&h, 3);
    h.event(Event::PointerMoved(at));
    h.step();
    for _ in 0..2 {
        for pressed in [true, false] {
            h.event(Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            h.step();
        }
    }
    h.run();
    assert_eq!(h.state().opened, Some(3));
}

#[test]
fn keys_that_go_far() {
    let mut h = ordered(200);
    h.run();
    let at = item_at(&h, 0);
    click_at(&mut h, at);
    press_key(&mut h, Key::End, Modifiers::NONE);
    assert_eq!(h.state().chosen, [199]);
    press_key(&mut h, Key::Home, Modifiers::NONE);
    assert_eq!(h.state().chosen, [0]);
    press_key(&mut h, Key::PageDown, Modifiers::NONE);
    assert!(
        h.state().chosen[0] >= 5,
        "a page down: {:?}",
        h.state().chosen
    );
    // Left and Right stay in the table: the arrows still choose after them.
    press_key(&mut h, Key::ArrowRight, Modifiers::NONE);
    press_key(&mut h, Key::ArrowLeft, Modifiers::NONE);
    let before = h.state().chosen[0];
    press_key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(h.state().chosen, [before + 1]);
}

#[test]
fn cut_words_are_told_to_the_check() {
    let mut h = Harness::builder()
        .with_size(vec2(320.0, 300.0))
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            let mut chosen = Vec::new();
            Table::new("narrow", 2)
                .column(Column::text("Name of the show").grow().width(60.0))
                .column(Column::badge("Status").width(110.0))
                .column(Column::number("BPM").width(70.0))
                .chosen(&mut chosen)
                .show(ui, |cell| match cell.column {
                    0 => cell.text("A very long name of a show that will not fit"),
                    1 => cell.badge("Paused", Tone::Care),
                    _ => cell.number("12345678901234"),
                });
        });
    h.run();
    photophore::record::start(&h.ctx);
    h.run();
    let lines = photophore::record::take(&h.ctx);
    let name = lines
        .iter()
        .find(|l| l.text.starts_with("A very long"))
        .expect("the name is recorded");
    assert!(name.cut > 0.0, "the check is told the name is cut");
    let number = lines
        .iter()
        .find(|l| l.text == "12345678901234")
        .expect("the number, whole");
    assert!(number.cut > 0.0, "and the number");
    assert!(
        lines
            .iter()
            .all(|l| l.text.len() > 1 || !l.text.chars().all(|c| c.is_ascii_digit())),
        "a number is recorded whole, not digit by digit"
    );
}

#[test]
fn a_narrow_table_keeps_its_names() {
    let mut h = table(Theme::default());
    h.state_mut().area = Rect::from_min_size(pos2(20.0, 20.0), vec2(300.0, 300.0));
    h.run();
    let name = rect_of(&h, "Friday night");
    assert!(name.width() > 40.0, "the names keep room: {name:?}");
}

#[test]
fn the_sort_mark_stays_in_its_column() {
    let mut h = Harness::builder()
        .with_size(vec2(640.0, 300.0))
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            let mut sorted = Some((1, Order::Up));
            let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
            Table::new("sorted", 2)
                .column(Column::text("Show").grow())
                .column(Column::number("BPM").width(70.0))
                .column(Column::text("Key").width(80.0))
                .sorted(&mut sorted)
                .show(&mut child, |cell| cell.text("x"));
        });
    h.run();
    let bpm = h.get_by_role_and_label(Role::ColumnHeader, "BPM").rect();
    // The mark is an image in the header's band; it stays inside BPM's column.
    let marks: Vec<Rect> = h
        .output()
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Mesh(m) if m.texture_id != egui::TextureId::default() => {
                Some(m.calc_bounds())
            }
            _ => None,
        })
        .filter(|r| (r.center().y - bpm.center().y).abs() < 4.0)
        .collect();
    assert_eq!(marks.len(), 1, "one sort mark");
    assert!(
        marks[0].left() >= bpm.left() - 0.5 && marks[0].right() <= bpm.right() + 0.5,
        "{:?} inside {bpm:?}",
        marks[0]
    );
}

#[test]
fn all_counts_only_its_rows() {
    let mut h = Harness::builder()
        .with_size(vec2(640.0, 300.0))
        .build_ui_state(
            |ui: &mut Ui, chosen: &mut Vec<usize>| {
                photophore::install(ui.ctx(), Theme::default());
                Table::new("few", 3)
                    .column(Column::text("Show").grow())
                    .chosen(chosen)
                    .show(ui, |cell| cell.text(["a", "b", "c"][cell.row]));
            },
            vec![0, 0, 0, 7],
        );
    h.run();
    let all = h.get_by_label("All");
    assert_ne!(
        all.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True),
        "one row of three is not all"
    );
}

#[test]
fn the_table_tells_its_size_and_sort() {
    let mut h = Harness::builder()
        .with_size(vec2(640.0, 300.0))
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            let mut sorted = Some((0, Order::Down));
            Table::new("told", 3)
                .column(Column::text("Show").grow())
                .sorted(&mut sorted)
                .show(ui, |cell| cell.text(["a", "b", "c"][cell.row]));
        });
    h.run();
    let table = h.get_by_role(Role::Table);
    assert_eq!(table.accesskit_node().data().row_count(), Some(3));
    let row = h.get_by_role_and_label(Role::Row, "b");
    assert_eq!(row.accesskit_node().data().row_index(), Some(1));
    assert_eq!(
        row.accesskit_node().is_selected(),
        None,
        "nothing can be chosen here"
    );
    let header = h.get_by_role_and_label(Role::ColumnHeader, "Show");
    assert_eq!(
        header.accesskit_node().data().sort_direction(),
        Some(egui::accesskit::SortDirection::Descending)
    );
}

#[test]
fn an_icon_before_the_words() {
    let mut h = Harness::builder()
        .with_size(vec2(640.0, 300.0))
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
            Table::new("icons", 1)
                .column(Column::text("Show").grow())
                .show(&mut child, |cell| cell.icon_text("music", "Friday night"));
        });
    h.run();
    let words = h.get_by_role_and_label(Role::Label, "Friday night").rect();
    assert!(
        (words.left() - (AREA.left() + 16.0 + 24.0)).abs() < 1.0,
        "{words:?}"
    );
}

#[test]
fn a_table_says_how_tall_it_is() {
    for (look, most) in [
        (TableLook::Lines, None),
        (TableLook::Hollow, None),
        (TableLook::Lines, Some(200.0)),
        (TableLook::Hollow, Some(200.0)),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(640.0, 600.0))
            .build_ui_state(
                move |ui: &mut Ui, drawn: &mut (f32, f32)| {
                    photophore::install(ui.ctx(), Theme::default());
                    let mut table = Table::new("tall", 7)
                        .look(look)
                        .column(Column::text("Name").grow());
                    if let Some(most) = most {
                        table = table.max_height(most);
                    }
                    let said = table.height();
                    let r = table.show(ui, |cell| cell.text("x"));
                    *drawn = (said, r.response.rect.height());
                },
                (0.0, 0.0),
            );
        h.run();
        let (said, drawn) = *h.state();
        assert_eq!(said, drawn, "{look:?} at most {most:?}");
        if most.is_some() {
            assert!(drawn <= 200.0);
        }
    }
}
