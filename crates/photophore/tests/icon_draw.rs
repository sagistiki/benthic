//! Drawing icons: masks with real holes, sharp at every size, cached and bounded.

mod common;

use egui::{Context, RawInput, Rect, pos2, vec2};
use egui_kittest::{Harness, SnapshotResults};
use photophore::icon::{Icon, Kind, Variant, all, get, parts, rasterise, textures_kept};
use photophore::theme::{Direction, Mode, Theme};

fn frame(ctx: &Context, draw: impl FnOnce(&mut egui::Ui)) -> Vec<egui::epaint::ClippedShape> {
    let mut draw = Some(draw);
    let mut out = ctx.run_ui(RawInput::default(), |ui| (draw.take().unwrap())(ui));
    out.textures_delta.clear();
    out.shapes
}

/// The mask's alpha at a point of the 24-unit grid.
fn alpha_at(mask: &[u8], side: u32, x: f32, y: f32) -> u8 {
    let k = side as f32 / 24.0;
    let (px, py) = (((x + 12.0) * k) as u32, ((y + 12.0) * k) as u32);
    mask[(py * side + px) as usize]
}

#[test]
fn a_solid_cut_is_a_hole() {
    let plus = get("plus").unwrap();
    let held = parts(plus, Variant::Circle);
    let mask = rasterise(&held, true, 48);
    assert_eq!(mask.len(), 48 * 48);
    // the plus is cut out of the filled circle: its middle is open, the circle around it is full
    assert!(
        alpha_at(&mask, 48, 0.0, 0.0) < 20,
        "{}",
        alpha_at(&mask, 48, 0.0, 0.0)
    );
    assert_eq!(alpha_at(&mask, 48, 5.0, 5.0), 255);
    // and outside the circle there is nothing
    assert_eq!(alpha_at(&mask, 48, 11.5, 11.5), 0);
    // in the fine style the middle of the plus is drawn and the inside of the circle is not
    let fine = rasterise(&held, false, 48);
    assert!(alpha_at(&fine, 48, 0.0, 0.0) > 200);
    assert_eq!(alpha_at(&fine, 48, 5.0, 5.0), 0);
}

#[test]
fn fine_lines_are_never_thinner_than_a_pixel() {
    for def in all().iter().take(40) {
        let plain = parts(def, Variant::Plain);
        let mask = rasterise(&plain, false, 12);
        for part in plain.iter().filter(|p| p.kind == Kind::Line && !p.closed) {
            let mid = part.points[part.points.len() / 2];
            let k = 12.0 / 24.0;
            let (px, py) = ((mid.0 + 12.0) * k, (mid.1 + 12.0) * k);
            // the brightest pixel within half a pixel of the line's middle
            let mut best = 0;
            for dy in [-0.5f32, 0.0, 0.5] {
                for dx in [-0.5f32, 0.0, 0.5] {
                    let (x, y) = (
                        (px + dx).clamp(0.0, 11.0) as u32,
                        (py + dy).clamp(0.0, 11.0) as u32,
                    );
                    best = best.max(mask[(y * 12 + x) as usize]);
                }
            }
            assert!(
                best > 90,
                "{}: a line fades away at 12 px ({best})",
                def.name
            );
        }
    }
}

#[test]
fn the_cache_is_reused_and_bounded() {
    let ctx = Context::default();
    for _ in 0..10 {
        frame(&ctx, |ui| {
            ui.add(Icon::new("heart").size(20.0));
        });
    }
    assert_eq!(textures_kept(&ctx), 1);
    let names: Vec<&str> = all().iter().map(|d| d.name).collect();
    frame(&ctx, |ui| {
        for i in 0..600 {
            Icon::new(names[i % names.len()])
                .size(8.0 + (i / names.len()) as f32 * 4.0)
                .paint(
                    ui,
                    Rect::from_min_size(pos2(0.0, 0.0), vec2(24.0, 24.0)),
                    egui::Color32::WHITE,
                );
        }
    });
    // Every icon of the frame keeps its texture until the frame is painted (a page of all
    // the icons must not lose the ones drawn first, such as a button's); the next frame
    // lets the old ones go.
    assert_eq!(textures_kept(&ctx), 600);
    frame(&ctx, |ui| {
        ui.add(Icon::new("heart").size(20.0));
    });
    assert!(textures_kept(&ctx) <= 512, "{}", textures_kept(&ctx));
}

#[test]
fn odd_sizes_and_names_do_not_fall_over() {
    let ctx = Context::default();
    let shapes = frame(&ctx, |ui| {
        for size in [0.0, -1.0, f32::NAN, 500.0, 1e9, f32::INFINITY] {
            ui.add(Icon::new("heart").size(size));
        }
        ui.add(Icon::new("nope"));
    });
    let bad = common::bad_points(&shapes);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn mirrored_from_the_right() {
    let ctx = Context::default();
    photophore::install(&ctx, Theme::default().direction(Direction::Rtl));
    let uv_left_of = |name: &'static str| {
        let shapes = frame(&ctx, |ui| {
            ui.add(Icon::new(name).size(20.0));
        });
        let mesh = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Mesh(m) => Some(m.clone()),
                _ => None,
            })
            .expect("an icon is a mesh");
        let left = mesh
            .vertices
            .iter()
            .min_by(|a, b| a.pos.x.total_cmp(&b.pos.x))
            .unwrap();
        left.uv.x
    };
    assert_eq!(uv_left_of("arrow-right"), 1.0, "turned over");
    assert_eq!(uv_left_of("heart"), 0.0, "not turned");
}

#[test]
fn icon_sheets() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [
        (Mode::Dark, "icons_sheet_night"),
        (Mode::Light, "icons_sheet_day"),
    ] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 320.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                let full = ui.max_rect();
                ui.painter().rect_filled(full, 0.0, look.tokens.bg);
                let cell = 26.0;
                for (i, def) in all().iter().take(48).enumerate() {
                    for (row, solid) in [(0, false), (1, true)] {
                        let (col, line) = (i % 16, i / 16);
                        let at = pos2(
                            16.0 + col as f32 * cell,
                            16.0 + (line * 2 + row) as f32 * cell,
                        );
                        Icon::new(def.name).size(20.0).solid(solid).paint(
                            ui,
                            Rect::from_min_size(at, vec2(20.0, 20.0)),
                            look.tokens.text,
                        );
                    }
                }
                for (i, variant) in [
                    Variant::Plain,
                    Variant::Slashed,
                    Variant::Badged,
                    Variant::Circle,
                    Variant::Square,
                ]
                .into_iter()
                .enumerate()
                {
                    for (j, solid) in [false, true].into_iter().enumerate() {
                        let at = pos2(16.0 + (i * 2 + j) as f32 * 40.0, 200.0);
                        Icon::new("heart")
                            .size(32.0)
                            .solid(solid)
                            .variant(variant)
                            .paint(
                                ui,
                                Rect::from_min_size(at, vec2(32.0, 32.0)),
                                look.tokens.accent,
                            );
                    }
                }
            });
        harness.run_steps(2);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
