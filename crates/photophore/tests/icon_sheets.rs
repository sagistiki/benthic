//! A block of icons as a numbered sheet to show Sagi, as blocks A to H were shown: five a row,
//! the fine icon and the solid one at 56, the fine one at 20, each numbered and named, the
//! block's title at the top. Drawn by the kit itself.
//!
//! `ICONS="pen-tool,pen-add" BLOCK="Design 1" cargo test -p photophore --test icon_sheets -- --ignored`
//! or `WORLD=Design BLOCK="Design, all"` for every icon of a world. The picture goes to
//! `docs/icons/sheets/<BLOCK>.png`.

use egui::{Align2, Color32, FontFamily, FontId, Rect, pos2, vec2};
use egui_kittest::Harness;
use photophore::icon::{Group, Icon, all, of_group};

const COLS: usize = 5;
const CW: f32 = 200.0;
const CH: f32 = 122.0;
const TOP: f32 = 64.0;
const BG: Color32 = Color32::from_rgb(0xf3, 0xf3, 0xf7);
const INK: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1e);
const MUTED: Color32 = Color32::from_rgb(0x6a, 0x6a, 0x72);

fn chosen() -> Vec<&'static str> {
    if let Ok(names) = std::env::var("ICONS") {
        return names
            .split(',')
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(|n| {
                all()
                    .iter()
                    .find(|d| d.name == n)
                    .unwrap_or_else(|| panic!("{n} is not drawn"))
                    .name
            })
            .collect();
    }
    if let Ok(world) = std::env::var("WORLD") {
        let group = Group::ALL
            .iter()
            .copied()
            .find(|g| format!("{g:?}") == world || g.title() == world)
            .unwrap_or_else(|| panic!("no world {world}"));
        return of_group(group).map(|d| d.name).collect();
    }
    panic!("set ICONS or WORLD");
}

#[test]
#[ignore]
fn sheet() {
    let names = chosen();
    let title = std::env::var("BLOCK").unwrap_or_else(|_| "Block".into());
    let rows = names.len().div_ceil(COLS);
    let width = COLS as f32 * CW + 40.0;
    let height = TOP + rows as f32 * CH + 10.0;
    let for_ui = names.clone();
    let heading = title.clone();
    let mut h = Harness::builder()
        .with_size(vec2(width, height))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui(move |ui| {
            photophore::install(ui.ctx(), photophore::theme::Theme::default());
            let full = ui.ctx().content_rect();
            let p = ui.painter().with_clip_rect(full);
            p.rect_filled(full, 0.0, BG);
            p.text(
                pos2(width - 24.0, 40.0),
                Align2::RIGHT_BOTTOM,
                &heading,
                FontId::new(24.0, FontFamily::Name("photophore-700".into())),
                INK,
            );
            for (n, name) in for_ui.iter().enumerate() {
                let x = 20.0 + (n % COLS) as f32 * CW;
                let y = TOP + (n / COLS) as f32 * CH;
                for (solid, size, dx, dy) in [
                    (false, 56.0, 8.0, 0.0),
                    (true, 56.0, 76.0, 0.0),
                    (false, 20.0, 146.0, 18.0),
                ] {
                    Icon::new(name).size(size).solid(solid).paint(
                        ui,
                        Rect::from_min_size(pos2(x + dx, y + dy), vec2(size, size)),
                        INK,
                    );
                }
                let mono = FontId::new(12.5, FontFamily::Name("photophore-400".into()));
                let number = p.text(
                    pos2(x + 10.0, y + 80.0),
                    Align2::LEFT_BOTTOM,
                    format!("{}", n + 1),
                    FontId::new(13.0, FontFamily::Name("photophore-700".into())),
                    INK,
                );
                p.text(
                    pos2(number.right() + 8.0, y + 80.0),
                    Align2::LEFT_BOTTOM,
                    *name,
                    mono,
                    MUTED,
                );
            }
        });
    h.run();
    let image = h.render().expect("render");
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/icons/sheets");
    std::fs::create_dir_all(&dir).expect("sheets");
    let file = dir.join(format!("{title}.png"));
    image.save(&file).expect("save");
    println!("wrote {} ({} icons)", file.display(), names.len());
}
