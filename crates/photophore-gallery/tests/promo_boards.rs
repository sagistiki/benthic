//! The promo's style frames: one still for each direction Sagi is offered (A Cold Blue Neon,
//! B The Wall, C Glass Stage, D Terminal to UI, and the night-to-day flip), drawn by the real kit
//! with glass on the GPU. Ignored: `cargo test -p photophore-gallery --test promo_boards --
//! --ignored`; the pictures go to `promo/boards/`.

use std::path::PathBuf;

use egui::{Align2, Color32, FontFamily, FontId, Rect, Ui, UiBuilder, Vec2, pos2, vec2};
use egui_kittest::Harness;
use photophore::data::{BarChart, Column as TableColumn, LineChart, Stat, Table};
use photophore::feedback::{Loader, Progress};
use photophore::glass::{self, Lens, Material, TabBar};
use photophore::icon::Icon;
use photophore::navigation::{Breadcrumbs, ToolButton, Toolbar, ToolbarLook};
use photophore::palette::{Scheme, mix};
use photophore::people::{Avatar, AvatarGroup};
use photophore::surface::{Role, floating, surface};
use photophore::text::{HexField, NumberField, SearchField};
use photophore::theme::{Finish, Mode, Theme};
use photophore::widgets::{
    Badge, Button, Checkbox, Chip, Radio, Segmented, Slider, Swatches, Toggle, Tone,
};

const W: f32 = 1920.0;
const H: f32 = 1080.0;

fn out(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../promo/boards");
    std::fs::create_dir_all(&dir).expect("promo/boards");
    dir.join(format!("{name}.png"))
}

/// Draws `app` on a 1920×1080 frame with glass installed, in `theme`, and saves it.
fn frame(name: &str, theme: Theme, app: impl Fn(&mut Ui) + 'static) {
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let for_install = render_state.clone();
    let mut harness = Harness::builder()
        .with_size(vec2(W, H))
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            glass::install(ui.ctx(), &for_install);
            photophore::install(ui.ctx(), theme);
            let full = ui.ctx().content_rect();
            ui.painter().with_clip_rect(full).rect_filled(
                full,
                0.0,
                photophore::look(ui).tokens.bg,
            );
            app(ui);
        });
    harness.run_steps(6);
    let image = harness.render().expect("render");
    image.save(out(name)).expect("save");
}

fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("photophore-700".into()))
}

fn words(ui: &Ui, at: egui::Pos2, anchor: Align2, text: &str, size: f32, colour: Color32) {
    ui.painter().text(at, anchor, text, display(size), colour);
}

fn quiet(ui: &Ui, at: egui::Pos2, anchor: Align2, text: &str, size: f32, colour: Color32) {
    ui.painter().text(
        at,
        anchor,
        text,
        FontId::new(size, FontFamily::Name("photophore-400".into())),
        colour,
    );
}

/// A child Ui in `rect`, top-down, with the kit's spacing.
fn place(ui: &mut Ui, rect: Rect, gap: f32, inner: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
    child.spacing_mut().item_spacing = vec2(gap, gap);
    inner(&mut child);
}

fn night(scheme: Scheme) -> Theme {
    Theme::new(scheme)
        .mode(Mode::Dark)
        .floating_finish(Finish::Glass)
}

const PALETTE: [u32; 8] = [
    0x3e7da0, 0x8e7dbe, 0xe4c1f9, 0xd88c9a, 0xee6055, 0xffd97d, 0x60d394, 0xa9def9,
];

fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// A: Cold Blue Neon. Night, the Mesh drifting under glass, one huge word, real controls on a
/// glass card.
#[test]
#[ignore]
fn a_cold_blue_neon() {
    frame("A_cold_blue_neon", night(Scheme::BLUE), |ui| {
        let look = photophore::look(ui);
        let t = look.tokens;
        let full = Rect::from_min_size(pos2(0.0, 0.0), vec2(W, H));
        Material::of_theme(ui.ctx()).still().paint(ui, full);
        // (Deeper into the night: the Mesh under a dark veil, the glass sees it so.)
        ui.painter()
            .rect_filled(full, 0.0, Color32::from_black_alpha(150));
        // The glass toolbar across the top.
        let bar = Rect::from_center_size(pos2(W / 2.0, 70.0), vec2(292.0, 52.0));
        Toolbar::new()
            .look(ToolbarLook::Floating)
            .height(52.0)
            .add(ToolButton::new("cursor", "Select").chosen(true))
            .add(ToolButton::new("text", "Text"))
            .add(ToolButton::new("shapes", "Shapes"))
            .add(ToolButton::new("bezier", "Curve"))
            .add(ToolButton::new("eyedropper", "Pick"))
            .add(ToolButton::new("ruler", "Measure"))
            .show(ui, bar);
        // The word.
        words(
            ui,
            pos2(150.0, 470.0),
            Align2::LEFT_CENTER,
            "Soft.",
            260.0,
            t.text,
        );
        quiet(
            ui,
            pos2(160.0, 640.0),
            Align2::LEFT_CENTER,
            "60 components. 256 icons. One feel.",
            34.0,
            mix(t.text, t.muted, 0.35),
        );
        quiet(
            ui,
            pos2(160.0, 690.0),
            Align2::LEFT_CENTER,
            "A design and motion kit for Rust",
            24.0,
            t.muted,
        );
        // A glass card of real controls.
        let card = Rect::from_min_size(pos2(1180.0, 270.0), vec2(560.0, 470.0));
        floating(ui, &look, card, 28.0, Role::Surface, 0.6);
        place(ui, card.shrink(36.0), 22.0, |ui| {
            let (mut on, mut off, mut level, mut fill) = (true, false, 0.62_f32, 1_u8);
            let mut colour = 2_usize;
            let palette: Vec<Color32> = PALETTE.iter().map(|c| rgb(*c)).collect();
            ui.add(
                photophore::text::Text::new("Front wash")
                    .style(photophore::text::TextStyle::Heading),
            );
            ui.add(Toggle::new(&mut on).label("Sync to the music"));
            ui.add(Toggle::new(&mut off).label("Strobe"));
            ui.add(
                Slider::new(&mut level, 0.0..=1.0)
                    .length(488.0)
                    .label("Intensity"),
            );
            ui.add(
                Segmented::new(&mut fill)
                    .width(488.0)
                    .item(0, "Mesh")
                    .item(1, "Linear")
                    .item(2, "Aurora"),
            );
            ui.add(Swatches::new(&mut colour, &palette));
            ui.horizontal(|ui| {
                ui.add(Button::new("Publish").icon("check"));
                ui.add(Button::secondary("Preview"));
                ui.add(Badge::new("Live").tone(Tone::Good));
            });
        });
    });
}

/// One cell of the wall: a raised card with a component and its name under it.
fn cell(ui: &mut Ui, k: usize, rect: Rect, name: &str, lit: bool, inner: impl FnOnce(&mut Ui)) {
    let look = photophore::look(ui);
    let t = look.tokens;
    surface(ui, &look, rect, 22.0, Role::Surface, 0.3);
    if lit {
        let edge = mix(t.accent, Color32::WHITE, 0.3 * look.night);
        ui.painter().add(egui::Shape::closed_line(
            photophore::shape::outline(rect.expand(6.0), 27.0, look.softness),
            egui::Stroke::new(2.5, edge),
        ));
    }
    quiet(
        ui,
        pos2(rect.left() + 22.0, rect.bottom() - 24.0),
        Align2::LEFT_CENTER,
        name,
        14.0,
        t.muted,
    );
    let body = Rect::from_min_max(rect.min + vec2(22.0, 22.0), rect.max - vec2(22.0, 46.0));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(("promo-cell", k))
            .max_rect(body)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.spacing_mut().item_spacing = vec2(10.0, 10.0);
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    inner(&mut child);
}

/// B: The Wall. Every kind of component on one canvas, the camera about to push into one.
#[test]
#[ignore]
fn b_the_wall() {
    frame("B_the_wall", night(Scheme::BLUE), |ui| {
        let (cw, ch, gap) = (300.0, 220.0, 24.0);
        let origin = pos2(-110.0, -70.0);
        let at = |c: usize, r: usize| {
            Rect::from_min_size(
                origin + vec2(c as f32 * (cw + gap), r as f32 * (ch + gap)),
                vec2(cw, ch),
            )
        };
        let palette: Vec<Color32> = PALETTE.iter().map(|c| rgb(*c)).collect();
        let team: Vec<Avatar> = ["Noa Levi", "Dan Mor", "Lia Ben", "Omer Tal", "Yael Gal"]
            .iter()
            .map(|n| Avatar::of_name(n).size(36.0))
            .collect();
        type Card = (&'static str, Box<dyn Fn(&mut Ui)>);
        let cards: Vec<Card> = vec![
            (
                "Toggle",
                Box::new(|ui: &mut Ui| {
                    let (mut a, mut b) = (true, false);
                    ui.add(Toggle::new(&mut a).label("Wi-Fi"));
                    ui.add(Toggle::new(&mut b).label("Bluetooth"));
                }),
            ),
            (
                "Slider",
                Box::new(|ui: &mut Ui| {
                    let mut v = 0.62_f32;
                    ui.add(Slider::new(&mut v, 0.0..=1.0).length(250.0).label("Level"));
                }),
            ),
            (
                "Segmented",
                Box::new(|ui: &mut Ui| {
                    let mut v = 1_u8;
                    ui.add(
                        Segmented::new(&mut v)
                            .width(250.0)
                            .item(0, "List")
                            .item(1, "Grid")
                            .item(2, "Board"),
                    );
                }),
            ),
            (
                "Buttons",
                Box::new(|ui: &mut Ui| {
                    ui.add(Button::new("Save").icon("check"));
                    ui.add(Button::secondary("Cancel"));
                }),
            ),
            (
                "Badges",
                Box::new(|ui: &mut Ui| {
                    ui.horizontal(|ui| {
                        ui.add(Badge::new("Live").tone(Tone::Good));
                        ui.add(Badge::new("Draft"));
                        ui.add(Badge::new("Beta").tone(Tone::Accent));
                    });
                    ui.horizontal(|ui| {
                        let _ = Chip::new("Techno").removable(true).show(ui);
                        let _ = Chip::new("House").show(ui);
                    });
                }),
            ),
            (
                "Checkbox & radio",
                Box::new(|ui: &mut Ui| {
                    let (mut a, mut v) = (true, 1_u8);
                    ui.add(Checkbox::new(&mut a).label("Remember me"));
                    ui.add(Radio::new(&mut v, 1, "Grid"));
                    ui.add(Radio::new(&mut v, 2, "List"));
                }),
            ),
            (
                "Bar chart",
                Box::new(|ui: &mut Ui| {
                    ui.add(
                        BarChart::new(&[10.0, 14.0, 12.0, 18.0, 23.0, 16.0, 9.0])
                            .labels(&["M", "T", "W", "T", "F", "S", "S"])
                            .card(false),
                    );
                }),
            ),
            (
                "Swatches",
                Box::new(move |ui: &mut Ui| {
                    let mut c = 0_usize;
                    ui.add(Swatches::new(&mut c, &palette[..6]));
                    let mut colour = rgb(0x3e7da0);
                    let _ = HexField::new(&mut colour).show(ui);
                }),
            ),
            (
                "Avatars",
                Box::new(move |ui: &mut Ui| {
                    ui.add(AvatarGroup::new(&team).most(4));
                    ui.add(Avatar::blob_of("Noa Levi").size(56.0));
                }),
            ),
            (
                "Progress",
                Box::new(|ui: &mut Ui| {
                    ui.add(Progress::fill(0.62).label("Uploading").detail("62%"));
                    ui.add(Loader::new().size(22.0));
                }),
            ),
            (
                "Search",
                Box::new(|ui: &mut Ui| {
                    let mut q = String::from("Friday");
                    ui.add(SearchField::new(&mut q).hint("Search"));
                    let mut x = 248.0;
                    ui.add(NumberField::new(&mut x).label("X"));
                }),
            ),
            (
                "Number tile",
                Box::new(|ui: &mut Ui| {
                    ui.add(
                        Stat::new("Plays", "12,480")
                            .moved("+8%", Tone::Good)
                            .trend(&[30.0, 42.0, 38.0, 55.0, 50.0, 72.0, 86.0])
                            .card(false),
                    );
                }),
            ),
            (
                "Icons",
                Box::new(|ui: &mut Ui| {
                    let look = photophore::look(ui);
                    let names: Vec<&str> = photophore::icon::names().take(24).collect();
                    let r = ui.max_rect();
                    for (i, n) in names.iter().enumerate() {
                        let c = pos2(
                            r.left() + 14.0 + (i % 8) as f32 * 32.0,
                            r.top() + 14.0 + (i / 8) as f32 * 34.0,
                        );
                        Icon::new(n).paint(
                            ui,
                            Rect::from_center_size(c, Vec2::splat(20.0)),
                            look.tokens.text,
                        );
                    }
                }),
            ),
            (
                "Line chart",
                Box::new(|ui: &mut Ui| {
                    ui.add(
                        LineChart::new()
                            .series(
                                "Shows",
                                &[20.0, 28.0, 24.0, 40.0, 46.0, 42.0, 60.0, 56.0, 70.0],
                            )
                            .series(
                                "Lights",
                                &[50.0, 44.0, 52.0, 48.0, 36.0, 42.0, 30.0, 38.0, 34.0],
                            )
                            .card(false),
                    );
                }),
            ),
            (
                "Breadcrumbs",
                Box::new(|ui: &mut Ui| {
                    let _ = Breadcrumbs::new(&["Shows", "Friday night", "Cue 12"]).show(ui);
                    ui.add(Button::new("Publish"));
                }),
            ),
            (
                "Table",
                Box::new(|ui: &mut Ui| {
                    let mut chosen = vec![1];
                    Table::new("wall-table", 3)
                        .column(TableColumn::text("Show").grow())
                        .column(TableColumn::number("BPM").width(50.0))
                        .chosen(&mut chosen)
                        .show(ui, |cell| {
                            let rows = [
                                ("Sunrise", "122"),
                                ("Warehouse", "132"),
                                ("Open air", "130"),
                            ];
                            if cell.column == 0 {
                                cell.text(rows[cell.row].0)
                            } else {
                                cell.number(rows[cell.row].1)
                            }
                        });
                }),
            ),
        ];
        let (cols, rows) = (7, 5);
        let mut k = 0;
        for r in 0..rows {
            for c in 0..cols {
                let (name, draw) = &cards[k % cards.len()];
                let lit = c == 3 && r == 2;
                cell(ui, k, at(c, r), name, lit, |ui| draw(ui));
                k += 1;
            }
        }
    });
}

/// C: Glass Stage. Floating glass at different depths over the Mesh, the lens over a word.
#[test]
#[ignore]
fn c_glass_stage() {
    frame("C_glass_stage", night(Scheme::PURPLE), |ui| {
        let look = photophore::look(ui);
        let t = look.tokens;
        let full = Rect::from_min_size(pos2(0.0, 0.0), vec2(W, H));
        Material::of_theme(ui.ctx()).still().paint(ui, full);
        words(
            ui,
            pos2(W / 2.0, 330.0),
            Align2::CENTER_CENTER,
            "Glass.",
            220.0,
            t.text,
        );
        quiet(
            ui,
            pos2(W / 2.0, 470.0),
            Align2::CENTER_CENTER,
            "Real lenses. Real light. In egui.",
            32.0,
            mix(t.text, t.muted, 0.3),
        );
        // Far (small, high), middle, near (large, low).
        let far = Rect::from_min_size(pos2(170.0, 140.0), vec2(300.0, 180.0));
        floating(ui, &look, far, 24.0, Role::Surface, 0.4);
        place(ui, far.shrink(24.0), 12.0, |ui| {
            ui.add(
                Stat::new("Plays", "12,480")
                    .moved("+8%", Tone::Good)
                    .card(false),
            );
        });
        let mid = Rect::from_min_size(pos2(1420.0, 170.0), vec2(360.0, 230.0));
        floating(ui, &look, mid, 26.0, Role::Surface, 0.5);
        place(ui, mid.shrink(28.0), 18.0, |ui| {
            let (mut on, mut level) = (true, 0.4_f32);
            ui.add(Toggle::new(&mut on).label("Sync to the music"));
            ui.add(
                Slider::new(&mut level, 0.0..=1.0)
                    .length(300.0)
                    .label("Intensity"),
            );
        });
        let near = Rect::from_min_size(pos2(260.0, 590.0), vec2(620.0, 300.0));
        floating(ui, &look, near, 30.0, Role::Surface, 0.7);
        place(ui, near.shrink(34.0), 18.0, |ui| {
            ui.add(
                BarChart::new(&[10.0, 14.0, 12.0, 18.0, 23.0, 16.0, 9.0])
                    .labels(&["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"])
                    .title("Plays this week")
                    .card(false),
            );
        });
        let side = Rect::from_min_size(pos2(1160.0, 600.0), vec2(500.0, 230.0));
        floating(ui, &look, side, 28.0, Role::Surface, 0.6);
        place(ui, side.shrink(30.0), 18.0, |ui| {
            let mut v = 2_u8;
            let mut c = 4_usize;
            let palette: Vec<Color32> = PALETTE.iter().map(|c| rgb(*c)).collect();
            ui.add(
                Segmented::new(&mut v)
                    .width(440.0)
                    .item(0, "Mesh")
                    .item(1, "Linear")
                    .item(2, "Aurora"),
            );
            ui.add(Swatches::new(&mut c, &palette));
        });
        // The tab bar and the lens.
        let mut tab = 1_usize;
        let mut bar = ui.new_child(UiBuilder::new().max_rect(Rect::from_center_size(
            pos2(W / 2.0, H - 80.0),
            vec2(320.0, 62.0),
        )));
        TabBar::new("stage", &mut tab)
            .tab("home", "Home")
            .tab("layers", "Shows")
            .tab("bulb", "Lights")
            .tab("settings", "Settings")
            .show(&mut bar);
        let mut at = pos2(W / 2.0 + 150.0, 330.0);
        Lens::new(&mut at).name("Lens").show(ui);
    });
}

/// D: Terminal to UI. A line of code on the left, what it draws on the right.
#[test]
#[ignore]
fn d_terminal_to_ui() {
    frame(
        "D_terminal_to_ui",
        night(Scheme::BLUE).floating_finish(Finish::Soft),
        |ui| {
            let look = photophore::look(ui);
            let t = look.tokens;
            let code = Rect::from_min_size(pos2(120.0, 200.0), vec2(820.0, 560.0));
            surface(ui, &look, code, 28.0, Role::Well, 0.0);
            let mono = |size| FontId::new(size, FontFamily::Monospace);
            let p = ui.painter();
            let lines: [(&str, Color32); 9] = [
                ("$ cargo add photophore", t.text),
                ("", t.text),
                ("use photophore::widgets::*;", t.muted),
                ("", t.text),
                ("ui.add(Toggle::new(&mut on)", t.text),
                ("    .label(\"Sync to the music\"));", rgb(0x60d394)),
                ("ui.add(Slider::new(&mut level, 0.0..=1.0));", t.text),
                ("ui.add(Button::new(\"Publish\")", t.text),
                ("    .icon(\"check\"));", rgb(0x60d394)),
            ];
            for (i, (l, c)) in lines.iter().enumerate() {
                p.text(
                    pos2(code.left() + 48.0, code.top() + 60.0 + i as f32 * 52.0),
                    Align2::LEFT_CENTER,
                    *l,
                    mono(26.0),
                    *c,
                );
            }
            words(
                ui,
                pos2(code.left(), 120.0),
                Align2::LEFT_CENTER,
                "Three lines.",
                64.0,
                t.text,
            );
            // The arrow, and what the code draws.
            Icon::new("arrow-right").paint(
                ui,
                Rect::from_center_size(pos2(1020.0, 480.0), Vec2::splat(56.0)),
                t.accent,
            );
            let card = Rect::from_min_size(pos2(1110.0, 300.0), vec2(680.0, 360.0));
            surface(ui, &look, card, 30.0, Role::Raised, 0.5);
            words(
                ui,
                pos2(card.left(), 120.0),
                Align2::LEFT_CENTER,
                "Real UI.",
                64.0,
                t.accent,
            );
            place(ui, card.shrink(48.0), 34.0, |ui| {
                let (mut on, mut level) = (true, 0.62_f32);
                ui.add(Toggle::new(&mut on).label("Sync to the music"));
                ui.add(
                    Slider::new(&mut level, 0.0..=1.0)
                        .length(584.0)
                        .label("Level"),
                );
                ui.add(Button::new("Publish").icon("check"));
            });
            quiet(
                ui,
                pos2(W / 2.0, 940.0),
                Align2::CENTER_CENTER,
                "Every look, every state — already done.",
                30.0,
                t.muted,
            );
        },
    );
}

/// The signature: the whole interface turning from night to day on one beat (split here).
#[test]
#[ignore]
fn e_the_flip() {
    let half = |ui: &mut Ui| {
        let look = photophore::look(ui);
        let t = look.tokens;
        let full = Rect::from_min_size(pos2(0.0, 0.0), vec2(W, H));
        Material::of_theme(ui.ctx()).still().paint(ui, full);
        let card = Rect::from_center_size(pos2(W / 2.0, H / 2.0 + 40.0), vec2(760.0, 470.0));
        floating(ui, &look, card, 30.0, Role::Surface, 0.6);
        words(
            ui,
            pos2(W / 2.0, 150.0),
            Align2::CENTER_CENTER,
            "Night. Day.",
            96.0,
            t.text,
        );
        place(ui, card.shrink(48.0), 24.0, |ui| {
            let (mut on, mut off, mut level, mut fill) = (true, false, 0.62_f32, 1_u8);
            ui.add(Toggle::new(&mut on).label("Sync to the music"));
            ui.add(Toggle::new(&mut off).label("Strobe"));
            ui.add(
                Slider::new(&mut level, 0.0..=1.0)
                    .length(664.0)
                    .label("Intensity"),
            );
            ui.add(
                Segmented::new(&mut fill)
                    .width(664.0)
                    .item(0, "Mesh")
                    .item(1, "Linear")
                    .item(2, "Aurora"),
            );
            let _ = Breadcrumbs::new(&["Shows", "Friday night"]).show(ui);
            ui.add(Button::new("Publish").icon("check"));
        });
    };
    frame("E_flip_night", night(Scheme::BLUE), half);
    frame(
        "E_flip_day",
        Theme::new(Scheme::BLUE)
            .mode(Mode::Light)
            .floating_finish(Finish::Glass),
        half,
    );
}
