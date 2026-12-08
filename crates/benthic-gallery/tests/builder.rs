//! The builder (decision 78): the choices in a calm panel beside the live Studio bento.

use benthic_gallery::builder::Builder;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn builder() -> Harness<'static, Builder> {
    let mut h = Harness::builder()
        .with_size(vec2(1360.0, 860.0))
        .with_pixels_per_point(1.0)
        .build_ui_state(|ui, b: &mut Builder| b.ui(ui, 2.0), Builder::new());
    h.run_steps(30);
    h
}

#[test]
fn choosing_changes_the_code() {
    let mut h = builder();
    assert_eq!(h.state().code(), "blue-night-soft-soft-snappy");
    h.get_by_label("Lilac").click();
    h.run_steps(10);
    h.get_by_label("Day").click();
    h.run_steps(10);
    h.get_by_label("Round").click();
    h.run_steps(10);
    assert!(
        h.state().code().starts_with("lilac-day-soft-round-"),
        "{}",
        h.state().code()
    );
}

#[test]
fn rtl_mirrors_and_is_in_the_code() {
    let mut h = builder();
    let before = h.get_by_label_contains("Spring campaign").rect().center().x;
    h.get_by_label("Right to left (עברית)").click();
    h.run_steps(30);
    assert!(h.state().code().ends_with("rtl"), "{}", h.state().code());
    let after = h.get_by_label_contains("Spring campaign").rect().center().x;
    assert!(
        after > before,
        "the project card moved to the reading start: {before} → {after}"
    );
}

#[test]
fn the_builder_looks_like_this() {
    let mut h = builder();
    h.snapshot("builder_night");
}

#[test]
fn a_small_canvas_shows_the_builder_whole_and_smaller() {
    use benthic_gallery::builder::{SIZE, fit_zoom};
    assert_eq!(fit_zoom(SIZE), 1.0);
    assert_eq!(fit_zoom(vec2(2400.0, 1400.0)), 1.0);
    // A laptop window about 860 high leaves the canvas about 684: the height decides.
    assert!((fit_zoom(vec2(1470.0, 684.0)) - 684.0 / 860.0).abs() < 1e-4);
    // Narrow: the width decides.
    assert!((fit_zoom(vec2(1000.0, 900.0)) - 1000.0 / 1360.0).abs() < 1e-4);
    assert_eq!(fit_zoom(vec2(300.0, 200.0)), 0.5);
}
