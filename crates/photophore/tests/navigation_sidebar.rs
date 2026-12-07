//! The sidebar, as Plain: part of the page, set off by a line; the chosen row raised.

use egui::{Key, Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::layout::Piece;
use photophore::navigation::Sidebar;
use photophore::theme::{Direction, Mode, Theme};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Home,
    Shows,
    Scenes,
    Lights,
    Mixer,
}

struct S {
    place: Place,
    folded: bool,
    changes: usize,
}

fn sidebar<'a>(s: &'a mut Place, folded: &'a mut bool) -> Sidebar<'a, Place> {
    Sidebar::new(s)
        .app("waveform", "Noctiluca")
        .folded(folded)
        .section("Library")
        .row(Place::Home, "home", "Home")
        .row(Place::Shows, "layers", "Shows")
        .count(24)
        .row(Place::Scenes, "grid", "Scenes")
        .row(Place::Lights, "bulb", "Lights")
        .section("Tools")
        .row(Place::Mixer, "equalizer", "Mixer")
        .count(3)
}

fn page(theme: Theme, folded: bool) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(600.0, 560.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let rect = if photophore::look(ui).rtl {
                    egui::Rect::from_min_max(
                        egui::pos2(ui.max_rect().right() - 236.0, ui.max_rect().top()),
                        ui.max_rect().max,
                    )
                } else {
                    ui.max_rect()
                };
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                if sidebar(&mut s.place, &mut s.folded)
                    .show(&mut child)
                    .changed()
                {
                    s.changes += 1;
                }
            },
            S {
                place: Place::Shows,
                folded,
                changes: 0,
            },
        )
}

#[test]
fn a_click_chooses_a_row() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.get_by_label("Lights").click();
    h.run();
    assert_eq!(h.state().place, Place::Lights);
    assert_eq!(h.state().changes, 1);
}

#[test]
fn the_arrows_move_between_rows() {
    let mut h = page(Theme::default(), false);
    h.run();
    h.get_by_label("Home").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(h.get_by_label("Shows").is_focused());
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(h.get_by_label("Scenes").is_focused());
    h.key_press(Key::ArrowUp);
    h.run();
    assert!(h.get_by_label("Shows").is_focused());
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().place, Place::Shows);
}

#[test]
fn the_line_and_the_rows_start_from_the_reading_side() {
    let mut h = page(Theme::default().direction(Direction::Rtl), false);
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let row = h.get_by_label("Lights").rect();
    assert!(
        row.right() > 500.0,
        "the column stands at the right: {row:?}"
    );
    let texts = photophore::record::take(&h.ctx);
    let label = texts.iter().find(|t| t.text == "Lights").expect("label");
    assert!(
        (label.rect.right() - (row.right() - 38.0)).abs() < 1.0,
        "38 from the right: {:?} {row:?}",
        label.rect
    );
}

#[test]
fn folded_it_is_a_rail_with_names() {
    let mut h = page(Theme::default(), true);
    h.run();
    let row = h.get_by_label("Lights").rect();
    assert!(row.width() <= 62.0 - 18.0 + 0.5, "a rail: {row:?}");
    h.get_by_label("Lights").click();
    h.run();
    assert_eq!(h.state().place, Place::Lights);
    let measured = {
        let mut place = Place::Home;
        let mut folded = true;
        let ctx = egui::Context::default();
        let mut got = egui::Vec2::ZERO;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            photophore::install(ui.ctx(), Theme::default());
            got = sidebar(&mut place, &mut folded).measure(
                ui,
                egui::Id::unique("m"),
                vec2(800.0, 500.0),
            );
        });
        out.textures_delta.clear();
        got
    };
    assert_eq!(measured, vec2(62.0, 500.0));
}

#[test]
fn a_long_row_label_is_cut_and_its_count_stays() {
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 400.0))
        .build_ui_state(
            |ui: &mut Ui, v: &mut u8| {
                photophore::install(ui.ctx(), Theme::default());
                Sidebar::new(v)
                    .section("Library")
                    .row(
                        1,
                        "layers",
                        "A very long name for a list of shows that does not fit",
                    )
                    .count(128)
                    .show(ui);
            },
            0u8,
        );
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let texts = photophore::record::take(&h.ctx);
    let label = texts
        .iter()
        .find(|t| t.text.starts_with("A very long"))
        .expect("label");
    assert!(label.cut > 0.0, "cut");
    let count = texts.iter().find(|t| t.text == "128").expect("the count");
    assert_eq!(count.cut, 0.0, "the count whole");
    assert!(count.rect.right() <= 236.0 - 12.0 - 10.0 + 0.5);
}

#[test]
fn sidebar_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, folded, name) in [
        (Mode::Dark, Direction::Ltr, false, "sidebar_night"),
        (Mode::Light, Direction::Rtl, false, "sidebar_day_rtl"),
        (Mode::Dark, Direction::Ltr, true, "sidebar_rail_night"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(if folded { 62.0 } else { 236.0 }, 480.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut (Place, bool)| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    let rtl = look.rtl;
                    let say = |en: &'static str, he: &'static str| if rtl { he } else { en };
                    Sidebar::new(&mut s.0)
                        .app("waveform", "Noctiluca")
                        .folded(&mut s.1)
                        .section(say("Library", "ספרייה"))
                        .row(Place::Home, "home", say("Home", "בית"))
                        .row(Place::Shows, "layers", say("Shows", "מופעים"))
                        .count(24)
                        .row(Place::Scenes, "grid", say("Scenes", "סצנות"))
                        .row(Place::Lights, "bulb", say("Lights", "פנסים"))
                        .section(say("Tools", "כלים"))
                        .row(Place::Mixer, "equalizer", say("Mixer", "מיקסר"))
                        .count(3)
                        .show(ui);
                },
                (Place::Shows, folded),
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
