//! The search field: the sidebar's small Well, a search mark, a clear mark.

use egui::{Event, Key, Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::SearchField;
use photophore::theme::{Direction, Mode, Theme};

struct S {
    query: String,
    changes: usize,
}

fn page(theme: Theme, query: &str) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(400.0, 120.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                if ui
                    .add(
                        SearchField::new(&mut s.query)
                            .hint("Search")
                            .label("Search shows"),
                    )
                    .changed()
                {
                    s.changes += 1;
                }
            },
            S {
                query: query.into(),
                changes: 0,
            },
        )
}

#[test]
fn typing_searches_and_escape_clears() {
    let mut h = page(Theme::default(), "");
    h.run();
    h.get_by_label("Search shows").click();
    h.run();
    h.event(Event::Text("sh".into()));
    h.run();
    assert_eq!(h.state().query, "sh");
    assert!(h.state().changes >= 1);
    h.key_press(Key::Escape);
    h.run();
    assert_eq!(h.state().query, "", "Escape clears");
    assert!(
        h.get_by_label("Search shows").is_focused(),
        "and keeps the focus"
    );
}

#[test]
fn the_clear_mark_clears() {
    let mut h = page(Theme::default(), "lights");
    h.run();
    h.get_by_label("Clear").click();
    h.run();
    assert_eq!(h.state().query, "");
    assert!(
        h.query_by_label("Clear").is_none(),
        "no mark on an empty field"
    );
}

#[test]
fn a_hebrew_search_runs_from_the_right() {
    let mut h = page(Theme::default().direction(Direction::Rtl), "פנסים");
    h.run();
    photophore::record::start(&h.ctx);
    h.run_steps(1);
    let field = h.get_by_label("Search shows").rect();
    let texts = photophore::record::take(&h.ctx);
    let typed = texts.iter().find(|t| t.text == "פנסים").expect("the query");
    assert!(
        (typed.rect.right() - (field.right() - 31.0)).abs() < 1.0,
        "{:?} {field:?}",
        typed.rect
    );
}

#[test]
fn it_is_34_high() {
    let mut h = page(Theme::default(), "");
    h.run();
    assert_eq!(h.get_by_label("Search shows").rect().height(), 34.0);
}

#[test]
fn search_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name, query) in [
        (Mode::Dark, Direction::Ltr, "search_night", ""),
        (Mode::Light, Direction::Rtl, "search_day_rtl", "פנסים"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(260.0, 60.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, q: &mut String| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                    let look = photophore::look(ui);
                    ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                    ui.add(
                        SearchField::new(q)
                            .hint(if look.rtl { "חיפוש" } else { "Search" })
                            .label("Search"),
                    );
                },
                query.to_string(),
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn the_sidebar_has_its_search() {
    let mut h = Harness::builder()
        .with_size(vec2(300.0, 400.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, s: &mut (u8, String, bool)| {
                photophore::install(ui.ctx(), Theme::default());
                photophore::navigation::Sidebar::new(&mut s.0)
                    .app("waveform", "Noctiluca")
                    .folded(&mut s.2)
                    .search(&mut s.1, "Search")
                    .row(0, "home", "Home")
                    .show(ui);
            },
            (0u8, String::new(), false),
        );
    h.run();
    let field = h.get_by_label("Search").rect();
    let home = h.get_by_label("Home").rect();
    assert!(field.bottom() < home.top(), "above the rows");
    assert_eq!(field.height(), 34.0);
    h.get_by_label("Search").click();
    h.run();
    h.event(Event::Text("ho".into()));
    h.run();
    assert_eq!(h.state().1, "ho");
    // Folded, the search is a mark that opens the sidebar.
    h.state_mut().2 = true;
    h.run();
    h.get_by_label("Search").click();
    h.run();
    assert!(!h.state().2, "opened");
}
