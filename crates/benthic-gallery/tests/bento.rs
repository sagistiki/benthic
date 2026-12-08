//! The Studio bento: the builder's live screen (decision 78), as `site/mockups/stage-a-bento.html`.

use benthic::Preset;
use benthic_gallery::bento::studio_bento;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn bento(preset: Preset, time: f64) -> Harness<'static> {
    let mut h = Harness::builder()
        .with_size(vec2(1040.0, 760.0))
        .with_pixels_per_point(1.0)
        .build_ui(move |ui| {
            benthic::install(ui.ctx(), preset.theme);
            let full = ui.max_rect();
            ui.painter()
                .rect_filled(full, 0.0, benthic::look(ui).tokens.bg);
            studio_bento(ui, &preset, time);
        });
    h.run_steps(40);
    h
}

fn code(c: &str) -> Preset {
    Preset::from_code(c).unwrap()
}

#[test]
fn the_bento_looks_like_this() {
    let mut results = egui_kittest::SnapshotResults::new();
    for (name, c) in [
        ("bento_night", "blue-night-soft-soft-snappy"),
        ("bento_day", "blue-day-soft-soft-snappy"),
        ("bento_rtl", "blue-night-soft-soft-snappy-rtl"),
    ] {
        let mut h = bento(code(c), 2.0);
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn reduced_motion_stands_still() {
    let mut p = code("blue-night-soft-soft-snappy");
    p.theme.reduced_motion = true;
    let a = bento(p, 0.0).render().unwrap();
    let b = bento(p, 3.7).render().unwrap();
    assert!(
        a.as_raw() == b.as_raw(),
        "nothing moves with reduced motion"
    );
}

#[test]
fn it_moves() {
    let p = code("blue-night-soft-soft-snappy");
    let a = bento(p, 0.0).render().unwrap();
    let b = bento(p, 3.7).render().unwrap();
    assert!(a.as_raw() != b.as_raw(), "the loops move it");
}

#[test]
fn content_is_general() {
    let h = bento(code("blue-night-soft-soft-snappy"), 2.0);
    assert!(h.query_by_label_contains("Spring campaign").is_some());
    for word in [
        "Cue", "cue", "Strobe", "strobe", "Show", "show", "Light", "light",
    ] {
        assert!(
            h.query_by_label_contains(word).is_none(),
            "\"{word}\" belongs to the lighting world, not the showcase"
        );
    }
}
