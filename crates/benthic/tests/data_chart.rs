//! Charts (row 42): Solid for bars, Soft for lines.

mod common;

use benthic::data::{BarChart, LineChart, Stat, series_colour};
use benthic::palette::{Scheme, to_oklch};
use benthic::theme::{Direction, Mode, Theme};
use benthic::widgets::Tone;
use egui::accesskit::Role;
use egui::{Event, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};

const AREA: Rect = Rect {
    min: pos2(20.0, 20.0),
    max: pos2(460.0, 420.0),
};

const DAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
const PLAYS: [f32; 7] = [1050.0, 1450.0, 1250.0, 1850.0, 2310.0, 1650.0, 900.0];

/// The app's way of writing a number: thousands with a comma.
fn grouped(v: f32) -> String {
    let n = v.round() as i64;
    let digits = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

struct B {
    /// The text colour this frame (the tooltip's plate).
    text: egui::Color32,
    values: Vec<f32>,
    labels: Vec<&'static str>,
    area: Rect,
}

fn bars(theme: Theme) -> Harness<'static, B> {
    Harness::builder()
        .with_size(vec2(480.0, 440.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, b: &mut B| {
                benthic::install(ui.ctx(), theme);
                b.text = benthic::look(ui).tokens.text;
                let mut child = ui.new_child(UiBuilder::new().max_rect(b.area));
                child.add(
                    BarChart::new(&b.values)
                        .labels(&b.labels)
                        .title("Plays this week")
                        .format(grouped),
                );
            },
            B {
                text: egui::Color32::TRANSPARENT,
                values: PLAYS.to_vec(),
                labels: DAYS.to_vec(),
                area: AREA,
            },
        )
}

fn bar(h: &Harness<'_, B>, day: usize) -> Rect {
    h.get_by_role_and_label(Role::Image, DAYS[day]).rect()
}

fn hover(h: &mut Harness<'_, impl Sized>, at: egui::Pos2) {
    h.event(Event::PointerMoved(at));
    h.run();
}

#[test]
fn each_bar_is_read_with_its_label_and_value() {
    let mut h = bars(Theme::default());
    h.run();
    for day in 0..7 {
        let _ = bar(&h, day);
    }
    let figure = h.get_by_role(Role::Figure);
    assert_eq!(
        figure.accesskit_node().label().as_deref(),
        Some("Plays this week")
    );
}

#[test]
fn bars_run_from_the_reading_start() {
    let mut h = bars(Theme::default());
    h.run();
    let slot = (AREA.width() - 32.0) / 7.0;
    let (mo, su) = (bar(&h, 0), bar(&h, 6));
    assert!(
        (mo.center().x - (AREA.left() + 16.0 + slot / 2.0)).abs() < 0.5,
        "Monday first from the left: {mo:?}"
    );
    assert!(su.center().x > mo.center().x);
    assert!((mo.width() - 24.0).abs() < 0.5, "24 wide: {mo:?}");

    let mut h = bars(Theme::default().direction(Direction::Rtl));
    h.run();
    let (mo, su) = (bar(&h, 0), bar(&h, 6));
    assert!(
        (mo.center().x - (AREA.right() - 16.0 - slot / 2.0)).abs() < 0.5,
        "Monday first from the right: {mo:?}"
    );
    assert!(su.center().x < mo.center().x);
}

#[test]
fn heights_are_in_proportion() {
    let mut h = bars(Theme::default());
    h.run();
    let plot = 210.0 - 52.0 - 34.0;
    let fr = bar(&h, 4);
    assert!(
        (fr.height() - plot * 0.92).abs() < 0.5,
        "the tallest at 92%: {fr:?}"
    );
    assert!(
        (fr.bottom() - (AREA.top() + 210.0 - 34.0)).abs() < 0.5,
        "standing on the plot's bottom: {fr:?}"
    );
    let su = bar(&h, 6);
    assert!((su.height() / fr.height() - 900.0 / 2310.0).abs() < 0.01);
    assert!((su.bottom() - fr.bottom()).abs() < 0.01);
}

#[test]
fn the_pointer_shows_the_value_above_the_bar() {
    let mut h = bars(Theme::default());
    h.run();
    benthic::record::start(&h.ctx);
    h.run();
    let before = benthic::record::take(&h.ctx);
    assert!(
        !before.iter().any(|l| l.text == "2,310"),
        "no value while nothing is under the pointer"
    );
    let fr = bar(&h, 4);
    hover(&mut h, fr.center());
    let _ = benthic::record::take(&h.ctx);
    h.run();
    let lines = benthic::record::take(&h.ctx);
    let tip = lines
        .iter()
        .find(|l| l.text == "2,310")
        .expect("the value is shown and recorded");
    assert_eq!(tip.under, Some(h.state().text), "on the ink plate");
    assert!(
        tip.rect.bottom() < fr.top(),
        "above the bar: {tip:?} {fr:?}"
    );
    assert!((tip.rect.center().x - fr.center().x).abs() < 1.0);
    assert!(tip.strong, "12 Strong");
    let day = lines.iter().find(|l| l.text == "Fr").expect("its day");
    assert!(day.strong, "the hot day is Strong");
    let other = lines.iter().find(|l| l.text == "Mo").expect("another day");
    assert!(!other.strong);
}

#[test]
fn odd_values_draw_nothing_wrong() {
    for (values, labels) in [
        (vec![], vec![]),
        (vec![f32::NAN, 1.0], vec!["a", "b"]),
        (vec![-3.0, 2.0], vec!["a"]),
        (vec![0.0, 0.0, 0.0], vec!["a", "b", "c", "d"]),
        (vec![5.0], vec!["a"]),
        (vec![f32::INFINITY, 2.0], vec!["a", "b"]),
    ] {
        let mut h = bars(Theme::default());
        h.state_mut().values = values.clone();
        h.state_mut().labels = labels;
        h.run();
        let bad = common::bad_points(&h.output().shapes);
        assert!(bad.is_empty(), "{values:?}: {bad:?}");
    }
}

#[test]
fn a_missing_value_is_not_written() {
    for v in [f32::NAN, f32::INFINITY] {
        let mut h = bars(Theme::default());
        h.state_mut().values = vec![v, 1000.0];
        h.state_mut().labels = vec!["a", "b"];
        h.run();
        assert_eq!(
            h.query_all_by_role(Role::Image).count(),
            1,
            "only the bar with a value is read"
        );
        // The pointer over the missing bar's slot.
        let slot = (AREA.width() - 32.0) / 2.0;
        hover(
            &mut h,
            pos2(AREA.left() + 16.0 + slot / 2.0, AREA.top() + 150.0),
        );
        benthic::record::start(&h.ctx);
        h.run();
        let lines = benthic::record::take(&h.ctx);
        assert!(
            lines
                .iter()
                .all(|l| l.text == "a" || l.text == "b" || l.text == "Plays this week"),
            "{v}: nothing written for it: {:?}",
            lines.iter().map(|l| &l.text).collect::<Vec<_>>()
        );
        assert!(
            !lines.iter().any(|l| l.text == "a" && l.strong),
            "{v}: its slot is not hot"
        );
    }
}

#[test]
fn the_tip_stays_on_the_screen() {
    let mut h = bars(Theme::default());
    h.state_mut().area = Rect::from_min_size(pos2(20.0, -40.0), vec2(440.0, 300.0));
    h.run();
    let fr = bar(&h, 4);
    hover(&mut h, fr.center());
    benthic::record::start(&h.ctx);
    h.run();
    let lines = benthic::record::take(&h.ctx);
    let tip = lines.iter().find(|l| l.text == "2,310").expect("the value");
    assert!(tip.rect.top() >= 0.0, "{tip:?}");
}

#[test]
fn off_the_card_on_the_apps_ground() {
    let panel = egui::Color32::from_rgb(40, 44, 52);
    let mut h = Harness::builder()
        .with_size(vec2(480.0, 700.0))
        .build_ui(move |ui: &mut Ui| {
            benthic::install(ui.ctx(), Theme::default());
            ui.add(
                BarChart::new(&PLAYS)
                    .labels(&DAYS)
                    .title("Plays")
                    .card(false)
                    .on(panel),
            );
            ui.add(
                LineChart::new()
                    .title("Month")
                    .series("Shows", &SHOWS)
                    .card(false)
                    .on(panel),
            );
            ui.add(Stat::new("Plays", "12").card(false).on(panel));
        });
    h.run();
    benthic::record::start(&h.ctx);
    h.run();
    let lines = benthic::record::take(&h.ctx);
    assert!(lines.len() >= 3 + 7 + 2);
    for l in &lines {
        assert_eq!(l.under, Some(panel), "{}", l.text);
    }
}

#[test]
fn a_narrow_chart_keeps_its_bars_inside() {
    let mut h = bars(Theme::default());
    let narrow = Rect::from_min_size(pos2(20.0, 20.0), vec2(120.0, 300.0));
    h.state_mut().area = narrow;
    h.run();
    for day in 0..7 {
        let b = bar(&h, day);
        assert!(
            b.left() >= narrow.left() + 16.0 - 0.5 && b.right() <= narrow.right() - 16.0 + 0.5,
            "{b:?}"
        );
    }
    assert!(bar(&h, 1).left() > bar(&h, 0).right(), "bars apart");
}

// ---- Lines ----

const WEEKS: [&str; 12] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
];
const SHOWS: [f32; 12] = [
    20.0, 28.0, 24.0, 40.0, 46.0, 42.0, 60.0, 56.0, 70.0, 78.0, 74.0, 90.0,
];
const LIGHTS: [f32; 12] = [
    50.0, 44.0, 52.0, 48.0, 36.0, 42.0, 30.0, 38.0, 34.0, 26.0, 32.0, 22.0,
];

struct L {
    series: Vec<(&'static str, Vec<f32>)>,
    area: Rect,
}

fn lines(theme: Theme) -> Harness<'static, L> {
    Harness::builder()
        .with_size(vec2(480.0, 440.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, l: &mut L| {
                benthic::install(ui.ctx(), theme);
                let mut child = ui.new_child(UiBuilder::new().max_rect(l.area));
                let mut chart = LineChart::new().title("This month").labels(&WEEKS);
                for (name, values) in &l.series {
                    chart = chart.series(name, values);
                }
                child.add(chart);
            },
            L {
                series: vec![("Shows", SHOWS.to_vec()), ("Lights", LIGHTS.to_vec())],
                area: AREA,
            },
        )
}

fn point(h: &Harness<'_, L>, series: &str, week: usize) -> Rect {
    let label = format!("{series}, {}", WEEKS[week]);
    let node = h.get_by_role_and_label(Role::Image, &label);
    let value = if series == "Shows" { SHOWS } else { LIGHTS }[week];
    assert_eq!(
        node.accesskit_node().value().as_deref(),
        Some(value.to_string().as_str())
    );
    node.rect()
}

#[test]
fn each_point_is_read() {
    let mut h = lines(Theme::default());
    h.run();
    for week in 0..12 {
        let _ = point(&h, "Shows", week);
        let _ = point(&h, "Lights", week);
    }
    let figure = h.get_by_role(Role::Figure);
    assert_eq!(
        figure.accesskit_node().label().as_deref(),
        Some("This month")
    );
}

#[test]
fn points_run_from_the_reading_start() {
    let plot = (AREA.top() + 50.0, AREA.top() + 190.0 - 18.0);
    let mut h = lines(Theme::default());
    h.run();
    let first = point(&h, "Shows", 0).center();
    let last = point(&h, "Shows", 11).center();
    assert!((first.x - (AREA.left() + 16.0)).abs() < 0.5, "{first:?}");
    assert!((last.x - (AREA.right() - 16.0)).abs() < 0.5, "{last:?}");
    let top = plot.1 - (plot.1 - plot.0) * 0.92;
    assert!((last.y - top).abs() < 0.5, "the highest at 92%: {last:?}");

    let mut h = lines(Theme::default().direction(Direction::Rtl));
    h.run();
    let first = point(&h, "Shows", 0).center();
    assert!((first.x - (AREA.right() - 16.0)).abs() < 0.5, "{first:?}");
}

#[test]
fn the_legend_reads_in_order() {
    let mut h = lines(Theme::default());
    h.run();
    let shows = h.get_by_role_and_label(Role::Label, "Shows").rect();
    let lights = h.get_by_role_and_label(Role::Label, "Lights").rect();
    assert!(shows.right() < lights.left(), "{shows:?} {lights:?}");
    assert!((lights.right() - (AREA.right() - 16.0)).abs() < 0.5);
    assert!((shows.center().y - (AREA.top() + 24.0)).abs() < 1.0);

    let mut h = lines(Theme::default().direction(Direction::Rtl));
    h.run();
    let shows = h.get_by_role_and_label(Role::Label, "Shows").rect();
    let lights = h.get_by_role_and_label(Role::Label, "Lights").rect();
    assert!(lights.right() < shows.left(), "{shows:?} {lights:?}");
    assert!((lights.left() - (AREA.left() + 16.0)).abs() < 0.5);
}

#[test]
fn a_long_legend_stays_in_the_card() {
    for rtl in [false, true] {
        let theme = if rtl {
            Theme::default().direction(Direction::Rtl)
        } else {
            Theme::default()
        };
        let mut h = lines(theme);
        let card = Rect::from_min_size(pos2(20.0, 20.0), vec2(240.0, 190.0));
        h.state_mut().area = card;
        h.state_mut().series = vec![
            ("Returning listeners", SHOWS.to_vec()),
            ("Monthly listeners", LIGHTS.to_vec()),
        ];
        h.run();
        benthic::record::start(&h.ctx);
        h.run();
        let recorded = benthic::record::take(&h.ctx);
        let inner = card.shrink2(vec2(16.0, 0.0));
        for l in &recorded {
            let seen = l.rect.intersect(l.clip);
            assert!(
                seen.width() <= 0.0 || inner.expand(0.5).contains_rect(seen),
                "rtl {rtl}: {} seen at {seen:?}",
                l.text
            );
            if !inner.expand(0.5).contains_rect(l.rect) {
                assert!(l.cut > 0.0, "rtl {rtl}: {} cut and told", l.text);
            }
        }
        let title = recorded
            .iter()
            .find(|l| l.text == "This month")
            .expect("the title");
        assert!(
            title.rect.intersect(title.clip).width() >= title.rect.width() - 0.5,
            "rtl {rtl}: the title keeps its room: {title:?}"
        );
        // Nothing painted past the card's sides.
        for c in h.output().shapes.iter() {
            if let egui::Shape::Circle(dot) = &c.shape
                && (dot.radius - 4.0).abs() < 0.01
            {
                assert!(
                    c.clip_rect
                        .intersect(Rect::from_center_size(dot.center, vec2(8.0, 8.0)))
                        .is_negative()
                        || inner.expand(0.5).contains(dot.center),
                    "rtl {rtl}: a legend dot outside: {:?}",
                    dot.center
                );
            }
        }
    }
}

/// How far apart two colours are, in OKLab.
fn apart(a: egui::Color32, b: egui::Color32) -> f32 {
    let lab = |c| {
        let [l, ch, h] = to_oklch(c);
        let h = h.to_radians();
        [l, ch * h.cos(), ch * h.sin()]
    };
    let (a, b) = (lab(a), lab(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[test]
fn series_are_told_apart() {
    for (name, scheme) in Scheme::ALL {
        for mode in [Mode::Dark, Mode::Light] {
            let mut h = Harness::builder()
                .with_size(vec2(100.0, 100.0))
                .build_ui_state(
                    move |ui: &mut Ui, c: &mut Vec<egui::Color32>| {
                        benthic::install(ui.ctx(), Theme::new(scheme).mode(mode));
                        let look = benthic::look(ui);
                        *c = (0..4).map(|k| series_colour(&look, k)).collect();
                    },
                    Vec::new(),
                );
            h.run();
            let c = h.state().clone();
            for i in 0..c.len() {
                for j in 0..i {
                    assert!(
                        apart(c[i], c[j]) >= 0.08,
                        "{name} {mode:?}: series {j} and {i} too close: {:?} {:?}",
                        c[j],
                        c[i]
                    );
                }
            }
        }
    }
}

#[test]
fn the_first_colours_are_the_boards() {
    let mut h = Harness::builder()
        .with_size(vec2(100.0, 100.0))
        .build_ui_state(
            |ui: &mut Ui, c: &mut Vec<egui::Color32>| {
                benthic::install(ui.ctx(), Theme::default().mode(Mode::Dark));
                let look = benthic::look(ui);
                *c = (0..2).map(|k| series_colour(&look, k)).collect();
            },
            Vec::new(),
        );
    h.run();
    let c = h.state().clone();
    assert_eq!(
        c[1],
        egui::Color32::from_rgb(0xa9, 0x9a, 0xd6),
        "the board's second by night"
    );
    let accent = benthic::palette::mix(
        egui::Color32::from_rgb(0x3e, 0x7d, 0xa0),
        egui::Color32::WHITE,
        0.16,
    );
    assert_eq!(
        c[0], accent,
        "the accent lifted as the board has it by night"
    );
}

#[test]
fn later_colours_are_the_palette_as_shown() {
    let mut h = Harness::builder()
        .with_size(vec2(100.0, 100.0))
        .build_ui_state(
            |ui: &mut Ui, c: &mut egui::Color32| {
                benthic::install(ui.ctx(), Theme::default().mode(Mode::Dark));
                *c = series_colour(&benthic::look(ui), 2);
            },
            egui::Color32::TRANSPARENT,
        );
    h.run();
    let lilac = Scheme::LILAC.tokens(true).accent;
    assert_eq!(
        *h.state(),
        lilac,
        "the third as the theme shows Lilac, not lifted"
    );
}

#[test]
fn the_pointer_shows_the_nearest_point() {
    let mut h = lines(Theme::default());
    h.run();
    let at = point(&h, "Shows", 6).center();
    hover(&mut h, at + vec2(3.0, 2.0));
    benthic::record::start(&h.ctx);
    h.run();
    let recorded = benthic::record::take(&h.ctx);
    let tip = recorded
        .iter()
        .find(|l| l.text == "60")
        .expect("the nearest point's value is shown");
    assert!(tip.rect.bottom() < at.y, "above the point: {tip:?}");
    assert!(
        !recorded.iter().any(|l| l.text == "30"),
        "not the other series' value"
    );
}

#[test]
fn odd_series_draw_nothing_wrong() {
    for series in [
        vec![],
        vec![("A", vec![])],
        vec![("A", vec![3.0])],
        vec![("A", vec![f32::NAN, 2.0, 4.0])],
        vec![("A", vec![5.0, 5.0, 5.0])],
        vec![("A", vec![-4.0, 2.0]), ("B", vec![1.0, 2.0, 3.0, 4.0])],
        vec![("A", vec![0.0, 0.0])],
    ] {
        let mut h = lines(Theme::default());
        h.state_mut().series = series.clone();
        h.run();
        let bad = common::bad_points(&h.output().shapes);
        assert!(bad.is_empty(), "{series:?}: {bad:?}");
    }
}

// ---- The pictures, against the board ----

const TILES: [(&str, &str, &str, Tone, [f32; 7]); 2] = [
    (
        "Plays",
        "12,480",
        "+8%",
        Tone::Good,
        [30.0, 42.0, 38.0, 55.0, 50.0, 72.0, 86.0],
    ),
    (
        "Errors",
        "3",
        "-2",
        Tone::Bad,
        [80.0, 60.0, 66.0, 40.0, 46.0, 28.0, 20.0],
    ),
];
const TILES_HE: [(&str, &str, &str, Tone, [f32; 7]); 2] = [
    ("השמעות", "12,480", "+8%", Tone::Good, TILES[0].4),
    ("שגיאות", "3", "-2", Tone::Bad, TILES[1].4),
];
const DAYS_HE: [&str; 7] = ["א׳", "ב׳", "ג׳", "ד׳", "ה׳", "ו׳", "ש׳"];

/// The board's page: two tiles, the bars, the lines; 26 in from the sides as the board.
fn board(ui: &mut Ui, hebrew: bool) {
    let lk = benthic::look(ui);
    ui.painter().rect_filled(ui.max_rect(), 0.0, lk.tokens.bg);
    let full = ui.max_rect().shrink2(vec2(26.0, 24.0));
    let half = (full.width() - 14.0) / 2.0;
    let tiles = if hebrew { TILES_HE } else { TILES };
    for (i, (what, figure, moved, tone, trend)) in tiles.into_iter().enumerate() {
        // The first tile at the reading start.
        let k = if hebrew { 1 - i } else { i } as f32;
        let rect = Rect::from_min_size(
            pos2(full.left() + k * (half + 14.0), full.top()),
            vec2(half, 104.0),
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
        child.add(
            Stat::new(what, figure)
                .moved(moved, tone)
                .trend(&trend)
                .colour(i),
        );
    }
    let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(
        pos2(full.left(), full.top() + 120.0),
        vec2(full.width(), 210.0),
    )));
    let days: &[&str] = if hebrew { &DAYS_HE } else { &DAYS };
    child.add(
        // The board's bars (0.42 to 0.92 of the plot), as plays.
        BarChart::new(&[1055.0, 1456.0, 1255.0, 1858.0, 2310.0, 1657.0, 904.0])
            .labels(days)
            .title(if hebrew {
                "השמעות השבוע"
            } else {
                "Plays this week"
            })
            .format(grouped),
    );
    let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(
        pos2(full.left(), full.top() + 346.0),
        vec2(full.width(), 190.0),
    )));
    let (shows, lights) = if hebrew {
        ("מופעים", "תאורה")
    } else {
        ("Shows", "Lights")
    };
    child.add(
        LineChart::new()
            .title(if hebrew { "החודש" } else { "This month" })
            .series(shows, &SHOWS.map(|v| v / 100.0))
            .series(lights, &LIGHTS.map(|v| v / 100.0)),
    );
}

#[test]
fn charts_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "charts_night"),
        (Mode::Light, Direction::Rtl, "charts_day_rtl"),
    ] {
        let hebrew = direction == Direction::Rtl;
        let mut h = Harness::builder()
            .with_size(vec2(440.0, 610.0))
            .with_pixels_per_point(2.0)
            .with_render_cursor(false)
            .wgpu()
            .build_ui(move |ui: &mut Ui| {
                benthic::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                board(ui, hebrew);
            });
        h.run();
        // The pointer on the fifth day, as the board has it.
        let fifth = h
            .query_all_by_role(Role::Image)
            .nth(4)
            .expect("the fifth bar")
            .rect()
            .center();
        h.event(Event::PointerMoved(fifth));
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn a_bar_can_be_shown_as_hot_without_a_pointer() {
    // For showcases and films: the app names the hot bar; it looks as under the pointer.
    let mut h = Harness::builder()
        .with_size(vec2(480.0, 440.0))
        .build_ui(|ui| {
            benthic::install(ui.ctx(), Theme::default());
            let mut child = ui.new_child(UiBuilder::new().max_rect(AREA));
            child.add(
                BarChart::new(&PLAYS)
                    .labels(&DAYS)
                    .format(grouped)
                    .hot(Some(4)),
            );
        });
    h.run();
    benthic::record::start(&h.ctx);
    h.run();
    let lines = benthic::record::take(&h.ctx);
    assert!(
        lines.iter().any(|l| l.text == "2,310"),
        "its value is shown"
    );
    assert!(lines.iter().find(|l| l.text == "Fr").expect("Fr").strong);
    assert!(!lines.iter().find(|l| l.text == "Mo").expect("Mo").strong);
}
