//! The site's clips, recorded from the kit: `cargo test -p benthic-gallery --test clips --
//! --ignored`. They go to `site/assets/clips/`.

mod film;

use std::path::PathBuf;

use benthic::Preset;
use benthic_gallery::bento::studio_bento;
use egui::vec2;

fn clips() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../site/assets/clips")
}

#[test]
fn a_film_is_as_long_and_as_large_as_asked() {
    let out = std::env::temp_dir().join("benthic-film-test.mp4");
    film::record(&out, vec2(320.0, 200.0), 2.0, 30, false, |ui, time| {
        let preset = Preset::default();
        benthic::install(ui.ctx(), preset.theme);
        let full = ui.max_rect();
        ui.painter()
            .rect_filled(full, 0.0, benthic::look(ui).tokens.bg);
        ui.label(format!("{time:.2}"));
    });
    let (seconds, w, h) = film::probe(&out);
    assert!((seconds - 2.0).abs() < 0.1, "{seconds}");
    assert_eq!((w, h), (320, 200));
    let _ = std::fs::remove_file(out);
}

#[test]
#[ignore = "records the site's clips"]
fn the_bento_loop() {
    // Eight seconds: every loop of the bento comes round in 8 (or a part of 8), so it repeats
    // without a seam; for phones, where the live builder is too cramped.
    film::record(
        &clips().join("bento-loop.mp4"),
        vec2(1040.0, 760.0),
        8.0,
        30,
        true,
        |ui, time| {
            let preset = Preset::default();
            benthic::install(ui.ctx(), preset.theme);
            let full = ui.max_rect();
            ui.painter()
                .rect_filled(full, 0.0, benthic::look(ui).tokens.bg);
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(full.shrink(16.0)));
            studio_bento(&mut inner, &preset, time);
        },
    );
}
