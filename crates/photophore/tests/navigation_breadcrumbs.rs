//! Breadcrumbs: where you are, each earlier step a way back; the last is where you stand.

use egui::accesskit::Role;
use egui::{Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::navigation::Breadcrumbs;
use photophore::theme::{Direction, Mode, Theme};

fn page(
    theme: Theme,
    steps: &'static [&'static str],
    width: f32,
) -> Harness<'static, Option<usize>> {
    Harness::builder()
        .with_size(vec2(width, 300.0))
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, picked: &mut Option<usize>| {
                photophore::install(ui.ctx(), theme);
                if let Some(i) = Breadcrumbs::new(steps).show(ui) {
                    *picked = Some(i);
                }
            },
            None,
        )
}

const THREE: &[&str] = &["Shows", "Friday night", "Lights"];

#[test]
fn a_click_returns_its_step() {
    let mut h = page(Theme::default(), THREE, 500.0);
    h.run();
    assert_eq!(h.get_by_label("Shows").accesskit_node().role(), Role::Link);
    assert_ne!(
        h.get_by_label("Lights").accesskit_node().role(),
        Role::Link,
        "where you stand is not a link"
    );
    h.get_by_label("Friday night").click();
    h.run();
    assert_eq!(*h.state(), Some(1));
    h.get_by_label("Lights").click();
    h.run();
    assert_eq!(*h.state(), Some(1), "the last step returns nothing");
}

#[test]
fn in_hebrew_they_run_from_the_right() {
    let mut h = page(
        Theme::default().direction(Direction::Rtl),
        &["מופעים", "ערב שישי", "פנסים"],
        500.0,
    );
    h.run();
    let (a, b, c) = (
        h.get_by_label("מופעים").rect(),
        h.get_by_label("ערב שישי").rect(),
        h.get_by_label("פנסים").rect(),
    );
    assert!(
        a.left() > b.right() && b.left() > c.right(),
        "{a:?} {b:?} {c:?}"
    );
    assert!(
        (a.left() - b.right() - 24.0).abs() < 0.5,
        "24 between steps"
    );
}

#[test]
fn crumbs_that_do_not_fit_fold_into_a_menu() {
    const SIX: &[&str] = &[
        "Library",
        "Shows",
        "Winter",
        "Friday night",
        "Second set",
        "Lights",
    ];
    let mut h = page(Theme::default(), SIX, 300.0);
    h.run();
    assert!(h.query_by_label("Library").is_some(), "the first stays");
    assert!(h.query_by_label("Lights").is_some(), "the last stays");
    assert!(h.query_by_label("Winter").is_none(), "a middle one folds");
    h.get_by_label("…").click();
    h.run();
    assert!(
        h.query_by_role(Role::Menu).is_some(),
        "the fold opens a menu"
    );
    h.get_by_label("Winter").click();
    h.run();
    assert_eq!(*h.state(), Some(2));
}

#[test]
fn breadcrumbs_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name, steps) in [
        (Mode::Dark, Direction::Ltr, "breadcrumbs_night", THREE),
        (
            Mode::Light,
            Direction::Rtl,
            "breadcrumbs_day_rtl",
            &["מופעים", "ערב שישי", "פנסים"][..],
        ),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 48.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                Breadcrumbs::new(steps).show(ui);
            });
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}
