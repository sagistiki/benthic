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

/// One still, drawn at twice the size, for the site.
fn still(name: &str, size: egui::Vec2, draw: impl Fn(&mut egui::Ui) + 'static) {
    let mut h = egui_kittest::Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_accessibility_check(false)
        .build_ui(move |ui| draw(ui));
    h.run_steps(40);
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../site/assets/pictures");
    std::fs::create_dir_all(&dir).unwrap();
    h.render()
        .unwrap()
        .save(dir.join(format!("{name}.png")))
        .unwrap();
}

#[test]
#[ignore = "draws the site's pictures"]
fn the_site_pictures() {
    // The whole bento (the home's cards are cut from it), and a card of blob characters.
    still("bento", vec2(1040.0, 760.0), |ui| {
        let preset = Preset::default();
        benthic::install(ui.ctx(), preset.theme);
        let full = ui.max_rect();
        ui.painter()
            .rect_filled(full, 0.0, benthic::look(ui).tokens.bg);
        studio_bento(ui, &preset, 2.6);
    });
    still("blobs", vec2(420.0, 200.0), |ui| {
        use benthic::people::Avatar;
        benthic::install(ui.ctx(), Preset::default().theme);
        let full = ui.max_rect();
        let look = benthic::look(ui);
        ui.painter().rect_filled(full, 0.0, look.tokens.bg);
        benthic::surface::surface(
            ui,
            &look,
            full.shrink(8.0),
            24.0,
            benthic::surface::Role::Surface,
            0.3,
        );
        let names = [
            "Noa Levi", "Dan Mor", "Omer Tal", "Yael Gal", "Lia Ben", "Ana Cruz", "Ben Ito",
            "Chen Wu", "Dana Roy", "Eli Shor",
        ];
        for (i, n) in names.iter().enumerate() {
            let (col, row) = ((i % 5) as f32, (i / 5) as f32);
            let center = egui::pos2(
                full.left() + 58.0 + col * 76.0,
                full.top() + 58.0 + row * 84.0,
            );
            let mut cell = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(egui::Rect::from_center_size(center, vec2(70.0, 70.0)))
                    .layout(egui::Layout::top_down(egui::Align::Center)),
            );
            cell.add(Avatar::blob_of(n).size(60.0).here(i % 4 == 1));
        }
    });
}
