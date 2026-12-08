//! Six diverse, English-only Benthic example screens for the Remotion promo.
//! Each screen showcases a different domain, colour scheme, finish (Soft / Satin / Clay / Glass),
//! softness (Crisp / Soft / Softer / Round), and light/dark mode — rendered at 2x Retina
//! (1200×760 logical -> 2400×1520 px) using the real kit with GPU wgpu glass.
//!
//! Run:
//!   cargo test -p benthic-gallery --test promo_screens -- --ignored --nocapture

use std::path::PathBuf;

use benthic::data::{BarChart, Column as TableColumn, LineChart, Stat, Table, TableLook};
use benthic::feedback::{Loader, Progress};
use benthic::glass::{self, Lens, Material, TabBar};
use benthic::graph::{Chosen, End, Graph, Node, Port, View as GraphView, Wire};
use benthic::icon::Icon;
use benthic::navigation::{Breadcrumbs, Inspector, Sidebar, ToolButton, Toolbar, ToolbarLook};
use benthic::palette::Scheme;
use benthic::people::{Avatar, AvatarGroup};
use benthic::shape::Softness;
use benthic::surface::{Role, floating, surface};
use benthic::text::{
    HexField, NumberField, SearchField, ShortcutField, Text, TextField, TextStyle,
};
use benthic::theme::{Finish, Mode, Theme};
use benthic::widgets::{
    Badge, Button, Checkbox, Chip, Divider, FileDrop, RangeSlider, Segmented, SegmentedLook,
    Slider, Swatches, Toggle, Tone,
};
use egui::{
    Align2, Color32, FontFamily, FontId, Key, KeyboardShortcut, Modifiers, Rect, Ui, UiBuilder,
    pos2, vec2,
};
use egui_kittest::Harness;

const W: f32 = 1200.0;
const H: f32 = 760.0;
const SCALE: f32 = 2.0;

fn out_path(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../promo/remotion/public/screens");
    std::fs::create_dir_all(&dir).expect("create screens dir");
    dir.join(format!("{name}.png"))
}

fn render_screen(name: &str, theme: Theme, draw: impl Fn(&mut Ui) + 'static) {
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let for_install = render_state.clone();
    let mut harness = Harness::builder()
        .with_size(vec2(W, H))
        .with_pixels_per_point(SCALE)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            glass::install(ui.ctx(), &for_install);
            benthic::install(ui.ctx(), theme);
            let full = ui.ctx().content_rect();
            ui.painter()
                .with_clip_rect(full)
                .rect_filled(full, 0.0, benthic::look(ui).tokens.bg);
            draw(ui);
        });
    harness.run_steps(8);
    let image = harness.render().expect("render screen");
    let path = out_path(name);
    image.save(&path).expect("save screen png");
    println!(
        "Saved {} ({}x{})",
        path.display(),
        image.width(),
        image.height()
    );
}

fn place(ui: &mut Ui, rect: Rect, gap: f32, inner: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
    child.spacing_mut().item_spacing = vec2(gap, gap);
    inner(&mut child);
}

fn card(ui: &mut Ui, rect: Rect, radius: f32, pad: f32, gap: f32, inner: impl FnOnce(&mut Ui)) {
    let look = benthic::look(ui);
    surface(ui, &look, rect, radius, Role::Surface, 0.35);
    place(ui, rect.shrink(pad), gap, inner);
}

fn glass_card(
    ui: &mut Ui,
    rect: Rect,
    radius: f32,
    pad: f32,
    gap: f32,
    inner: impl FnOnce(&mut Ui),
) {
    let look = benthic::look(ui);
    floating(ui, &look, rect, radius, Role::Raised, 0.45);
    place(ui, rect.shrink(pad), gap, inner);
}

fn heading(ui: &mut Ui, text: &str) {
    ui.add(Text::new(text).style(TextStyle::Heading));
}

fn label_muted(ui: &mut Ui, text: &str) {
    ui.add(Text::new(text).style(TextStyle::Caption));
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn window_dots(ui: &Ui, top_left: egui::Pos2, dark: bool) {
    let cols = if dark {
        [rgb(0x4b5263), rgb(0x4b5263), rgb(0x4b5263)]
    } else {
        [rgb(0xd0d4de), rgb(0xd0d4de), rgb(0xd0d4de)]
    };
    for (i, c) in cols.iter().enumerate() {
        ui.painter()
            .circle_filled(pos2(top_left.x + i as f32 * 18.0, top_left.y), 5.0, *c);
    }
}

// =============================================================================
// 01. AETHER MODULAR — Audio Synth Patch Bay (Purple · Night · Satin · Soft)
// =============================================================================
fn draw_aether_modular(ui: &mut Ui) {
    let look = benthic::look(ui);
    let t = look.tokens;

    // Top unified bar
    ui.painter().line_segment(
        [pos2(0.0, 60.0), pos2(W, 60.0)],
        egui::Stroke::new(1.0, t.line),
    );
    window_dots(ui, pos2(24.0, 30.0), true);

    place(
        ui,
        Rect::from_min_size(pos2(84.0, 14.0), vec2(320.0, 34.0)),
        10.0,
        |ui| {
            ui.horizontal_centered(|ui| {
                ui.add(Icon::new("sine").size(18.0));
                ui.add(Text::new("Aether Modular").style(TextStyle::Title));
                ui.add(Badge::new("144 BPM").tone(Tone::Accent));
            });
        },
    );

    place(
        ui,
        Rect::from_min_size(pos2(440.0, 14.0), vec2(320.0, 34.0)),
        8.0,
        |ui| {
            let mut mode = 0usize;
            ui.add(
                Segmented::new(&mut mode)
                    .item(0, "Patch")
                    .item(1, "Mixer")
                    .item(2, "Rack"),
            );
        },
    );

    place(
        ui,
        Rect::from_min_size(pos2(930.0, 14.0), vec2(250.0, 34.0)),
        10.0,
        |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let _ = ui.add(Button::new("Bounce").icon("upload"));
                ui.add(Badge::new("F# min").tone(Tone::Good));
            });
        },
    );

    // Main split: Node Graph Canvas (left) + Audio Inspector (right)
    let graph_rect = Rect::from_min_max(pos2(16.0, 76.0), pos2(876.0, H - 72.0));
    surface(ui, &look, graph_rect, 20.0, Role::Well, 0.25);

    place(ui, graph_rect.shrink(6.0), 0.0, |ui| {
        let nodes = [
            Node::new(1, "Felt Piano")
                .icon("midi")
                .colour(rgb(0xa9def9))
                .at(pos2(54.0, 62.0))
                .input(Port::new("MIDI In", "midi"))
                .output(Port::new("Audio L/R", "audio"))
                .output(Port::new("Gate", "cv")),
            Node::new(2, "Sub 808 Glide")
                .icon("sine")
                .colour(rgb(0x8e7dbe))
                .at(pos2(54.0, 300.0))
                .input(Port::new("Pitch CV", "cv"))
                .input(Port::new("Slide", "cv"))
                .output(Port::new("Sub Out", "audio")),
            Node::new(3, "Lowpass 24dB")
                .icon("track-audio")
                .colour(rgb(0xe4c1f9))
                .at(pos2(360.0, 152.0))
                .input(Port::new("Signal A", "audio"))
                .input(Port::new("Signal B", "audio"))
                .input(Port::new("Cutoff CV", "cv"))
                .output(Port::new("Filtered", "audio")),
            Node::new(4, "Master Bus")
                .icon("tempo")
                .colour(rgb(0x60d394))
                .at(pos2(636.0, 210.0))
                .input(Port::new("Main In", "audio"))
                .input(Port::new("Sidechain", "cv"))
                .output(Port::new("Stereo Out", "audio")),
        ];
        let wires = [
            Wire::new(End::new(1, 0), End::new(3, 0)),
            Wire::new(End::new(2, 0), End::new(3, 1)),
            Wire::new(End::new(1, 1), End::new(3, 2)),
            Wire::new(End::new(3, 0), End::new(4, 0)),
        ];
        let mut view = GraphView {
            pan: vec2(12.0, 14.0),
            zoom: 1.0,
        };
        let mut chosen = Chosen::default();
        chosen.nodes.push(3);
        let _ = Graph::new("aether-patch")
            .view(&mut view)
            .chosen(&mut chosen)
            .show(ui, &nodes, &wires);
    });

    // Bottom transport dock under graph
    let dock = Rect::from_min_max(pos2(16.0, H - 58.0), pos2(876.0, H - 14.0));
    surface(ui, &look, dock, 14.0, Role::Surface, 0.3);
    place(ui, dock.shrink2(vec2(16.0, 6.0)), 12.0, |ui| {
        ui.horizontal_centered(|ui| {
            ui.add(Badge::new("PLAYING").tone(Tone::Accent));
            ui.add(Text::new("Bar 05 : 1 : 00").style(TextStyle::Body));
            ui.add_space(16.0);
            ui.add(Progress::fill(0.64).label("CPU").detail("14%"));
            ui.add_space(16.0);
            label_muted(ui, "48 kHz · 128 smp");
        });
    });

    // Right Inspector column
    let insp_rect = Rect::from_min_max(pos2(892.0, 60.0), pos2(W, H));
    place(ui, insp_rect, 8.0, |ui| {
        let mut cutoff = 640.0_f64;
        let mut res = 32.0_f64;
        let mut f1 = 0.82_f32;
        let mut f2 = 0.64_f32;
        let mut f3 = 0.48_f32;
        let mut f4 = 0.74_f32;
        let mut drive = true;
        let mut oversample = true;

        Inspector::new("aether-insp")
            .head("track-audio", "Lowpass 24dB", "Filter Node")
            .section("Parameters", |ui| {
                ui.add(
                    NumberField::new(&mut cutoff)
                        .label("Cutoff Hz")
                        .range(20.0..=20000.0),
                );
                ui.add(
                    NumberField::new(&mut res)
                        .label("Resonance %")
                        .range(0.0..=100.0),
                );
                ui.add(Toggle::new(&mut drive).label("Analog drive"));
                ui.add(Toggle::new(&mut oversample).label("4x oversampling"));
            })
            .section("Channel Faders", |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 24.0;
                    for (val, name) in [
                        (&mut f1, "Sub"),
                        (&mut f2, "Keys"),
                        (&mut f3, "Hats"),
                        (&mut f4, "Verb"),
                    ] {
                        ui.vertical(|ui| {
                            ui.add(
                                Slider::new(val, 0.0..=1.0)
                                    .vertical()
                                    .length(176.0)
                                    .label(name),
                            );
                            ui.add_space(4.0);
                            label_muted(ui, name);
                        });
                    }
                });
            })
            .show(ui);
    });
}

// =============================================================================
// 02. MERIDIAN STUDIO — Daylight Editorial SaaS (Blue · Day · Soft · Softer)
// =============================================================================
fn draw_meridian_day(ui: &mut Ui) {
    // Left Sidebar
    let side_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(236.0, H));
    place(ui, side_rect, 0.0, |ui| {
        let mut nav = 1usize;
        let mut q = String::new();
        Sidebar::new(&mut nav)
            .app("apps", "Meridian")
            .search(&mut q, "Search workspace")
            .section("Workspace")
            .row(0, "home", "Overview")
            .row(1, "chart-line", "Analytics")
            .count(4)
            .row(2, "layers", "Campaigns")
            .row(3, "mail", "Audience")
            .count(12)
            .section("System")
            .row(4, "git-commit", "Releases")
            .row(5, "settings", "Preferences")
            .show(ui);
    });

    // Main Workspace Canvas
    let main_x = 264.0;
    let main_w = W - main_x - 28.0;

    // Header row
    place(
        ui,
        Rect::from_min_size(pos2(main_x, 22.0), vec2(main_w, 46.0)),
        12.0,
        |ui| {
            ui.horizontal_centered(|ui| {
                ui.vertical(|ui| {
                    ui.add(Text::new("Analytics Overview").style(TextStyle::Title));
                    label_muted(ui, "Q2 performance across desktop & native clients");
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let _ = ui.add(Button::new("New report").icon("plus"));
                    let team = [
                        Avatar::of_name("Maya Lin").size(30.0).here(true),
                        Avatar::of_name("Liam Ross").size(30.0).here(true),
                        Avatar::of_name("Noa Vance").size(30.0),
                        Avatar::of_name("Sam Park").size(30.0),
                        Avatar::of_name("Eli Brooks").size(30.0),
                    ];
                    ui.add(AvatarGroup::new(&team).most(4));
                });
            });
        },
    );

    // 3 Stat Cards
    let stat_gap = 16.0;
    let stat_w = (main_w - stat_gap * 2.0) / 3.0;
    let stat_y = 88.0;
    let stat_h = 128.0;

    let stats = [
        (
            "Active seats",
            "48,920",
            "+12.4%",
            Tone::Good,
            [34.0, 38.0, 36.0, 42.0, 45.0, 47.0, 49.0],
        ),
        (
            "Retention",
            "94.6%",
            "+2.1%",
            Tone::Good,
            [91.0, 91.5, 92.2, 92.8, 93.4, 94.1, 94.6],
        ),
        (
            "Frame p99",
            "8.2 ms",
            "-18%",
            Tone::Accent,
            [12.4, 11.8, 10.9, 10.1, 9.4, 8.7, 8.2],
        ),
    ];
    for (i, (title, val, delta, tone, trend)) in stats.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(main_x + i as f32 * (stat_w + stat_gap), stat_y),
            vec2(stat_w, stat_h),
        );
        place(ui, r, 0.0, |ui| {
            ui.add(Stat::new(*title, *val).moved(*delta, *tone).trend(trend));
        });
    }

    // Wide Soft LineChart card
    let chart_rect = Rect::from_min_size(pos2(main_x, 234.0), vec2(main_w, 250.0));
    let desktop = [42.0, 51.0, 49.0, 64.0, 72.0, 69.0, 84.0, 91.0];
    let native = [24.0, 29.0, 35.0, 41.0, 48.0, 56.0, 62.0, 74.0];
    let months = ["Oct", "Nov", "Dec", "Jan", "Feb", "Mar", "Apr", "May"];
    place(ui, chart_rect, 0.0, |ui| {
        ui.add(
            LineChart::new()
                .title("Weekly active sessions (k)")
                .labels(&months)
                .series("Desktop", &desktop)
                .series("Native Rust", &native),
        );
    });

    // Bottom Hollow Releases Table inside a raised surface card
    let table_rect = Rect::from_min_size(pos2(main_x, 502.0), vec2(main_w, 234.0));
    card(ui, table_rect, 20.0, 18.0, 10.0, |ui| {
        ui.horizontal(|ui| {
            heading(ui, "Recent releases");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut q = String::new();
                ui.add(SearchField::new(&mut q).hint("Filter releases"));
            });
        });
        let rows = [
            ("Benthic Core 0.4.0", "24,810", "Live", Tone::Good),
            ("GPU Glass Pipeline", "18,420", "Rollout", Tone::Accent),
            ("OKLCH Palette Engine", "12,190", "Stable", Tone::Plain),
            ("Spring Motion v2", "9,840", "Review", Tone::Care),
        ];
        let mut chosen = vec![0usize];
        Table::new("meridian-rel", rows.len())
            .look(TableLook::Hollow)
            .column(TableColumn::text("Release").grow())
            .column(TableColumn::number("Installs").width(110.0))
            .column(TableColumn::badge("Status").width(120.0))
            .chosen(&mut chosen)
            .show(ui, |cell| {
                let (name, count, status, tone) = rows[cell.row];
                match cell.column {
                    0 => {
                        cell.text(name);
                    }
                    1 => {
                        cell.number(count);
                    }
                    _ => {
                        cell.badge(status, tone);
                    }
                }
            });
    });
}

// =============================================================================
// 03. TIDE SPATIAL — GPU Glass & Twilight Mesh (Sky · Night · Soft · Round · Glass)
// =============================================================================
fn draw_tide_glass(ui: &mut Ui) {
    let full = Rect::from_min_size(pos2(0.0, 0.0), vec2(W, H));

    // Real Benthic GPU drifting Mesh + Fine grain backdrop
    Material::of_theme(ui.ctx()).still().paint(ui, full);
    ui.painter()
        .rect_filled(full, 0.0, Color32::from_black_alpha(72));

    // Top Floating Glass Toolbar
    let bar = Rect::from_center_size(pos2(W * 0.5, 52.0), vec2(328.0, 52.0));
    Toolbar::new()
        .look(ToolbarLook::Floating)
        .height(52.0)
        .add(ToolButton::new("cursor", "Select").chosen(true))
        .add(ToolButton::new("bezier", "Curve"))
        .add(ToolButton::new("shapes", "Shapes"))
        .add(ToolButton::new("eyedropper", "Sample"))
        .add(ToolButton::new("ruler", "Measure"))
        .add(ToolButton::new("layers", "Stack"))
        .show(ui, bar);

    // Big subtle editorial display headline in the backdrop so the optical Lens refracts it!
    ui.painter().text(
        pos2(W * 0.5, 162.0),
        Align2::CENTER_CENTER,
        "Glass that bends real light.",
        FontId::new(62.0, FontFamily::Name("benthic-700".into())),
        Color32::from_rgba_unmultiplied(245, 250, 255, 225),
    );

    // Left Floating Glass Card — Material & Colour Controls
    let left_card = Rect::from_min_size(pos2(72.0, 238.0), vec2(492.0, 396.0));
    glass_card(ui, left_card, 28.0, 26.0, 14.0, |ui| {
        ui.horizontal(|ui| {
            heading(ui, "Surface Material");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Badge::new("WGPU Live").tone(Tone::Accent));
            });
        });
        label_muted(ui, "OKLCH swatches, optical refraction and grain");

        let palette = [
            rgb(0x3e7da0),
            rgb(0x8e7dbe),
            rgb(0xe4c1f9),
            rgb(0xd88c9a),
            rgb(0x60d394),
            rgb(0xa9def9),
            rgb(0xffd97d),
        ];
        let mut chosen_col = 5usize;
        ui.add(
            Swatches::new(&mut chosen_col, &palette)
                .names(&["Blue", "Purple", "Lilac", "Rose", "Green", "Sky", "Yellow"]),
        );

        let mut col = rgb(0xa9def9);
        HexField::new(&mut col)
            .label("Tint hex")
            .eyedropper("Sample screen")
            .show(ui);

        let mut lo = 18.0_f32;
        let mut hi = 84.0_f32;
        ui.add(RangeSlider::new(&mut lo, &mut hi, 0.0..=100.0).label("Dispersion band"));

        ui.horizontal(|ui| {
            let mut rim = true;
            let mut grain = true;
            ui.add(Toggle::new(&mut rim).label("Chromatic rim"));
            ui.add_space(16.0);
            ui.add(Toggle::new(&mut grain).label("Fine grain"));
        });

        ui.horizontal_wrapped(|ui| {
            for tag in ["OKLCH", "Clear Lens", "Liquid", "60 fps"] {
                let _ = Chip::new(tag).removable(true).show(ui);
            }
        });
    });

    // Right Floating Glass Card — Optical Render Specs & Progress
    let right_card = Rect::from_min_size(pos2(604.0, 238.0), vec2(524.0, 396.0));
    glass_card(ui, right_card, 28.0, 26.0, 16.0, |ui| {
        ui.horizontal(|ui| {
            heading(ui, "Optical Stage");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Loader::new().size(20.0));
            });
        });
        label_muted(ui, "Real-time backdrop sampling and spring physics");

        ui.add(Progress::fill(0.84).label("Backdrop blur").detail("16 px"));
        ui.add(
            Progress::fill(0.68)
                .label("Lens refraction")
                .detail("1.45 IOR"),
        );
        ui.add(
            Progress::fill(0.92)
                .label("Spring stiffness")
                .detail("380 N/m"),
        );

        ui.add(Divider::new());

        let mut finish_tab = 2usize;
        ui.add(
            Segmented::new(&mut finish_tab)
                .look(SegmentedLook::Block)
                .item(0, "Soft")
                .item(1, "Satin")
                .item(2, "Glass"),
        );

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let _ = ui.add(Button::new("Apply preset").icon("check"));
            let _ = ui.add(Button::secondary("Copy code").icon("copy"));
        });
    });

    // Real optical GPU Lens hovering over the headline right side
    let mut lens_pos = pos2(905.0, 164.0);
    Lens::new(&mut lens_pos).name("Refraction lens").show(ui);

    // Bottom Floating Liquid Glass TabBar
    let tab_rect = Rect::from_center_size(pos2(W * 0.5, H - 54.0), vec2(440.0, 62.0));
    place(ui, tab_rect, 0.0, |ui| {
        let mut tab = 1usize;
        TabBar::new("tide-tabs", &mut tab)
            .tab("layers", "Canvas")
            .tab("colours", "Materials")
            .tab("pulse", "Motion")
            .tab("share", "Export")
            .show(ui);
    });
}

// =============================================================================
// 04. KANSO WORKSPACE — Warm Sculpted Clay Daylight (Rose · Day · Clay · Softer)
// =============================================================================
fn draw_kanso_clay(ui: &mut Ui) {
    let pad = 28.0;
    let gap = 18.0;

    // Header
    place(
        ui,
        Rect::from_min_size(pos2(pad, 22.0), vec2(W - pad * 2.0, 54.0)),
        12.0,
        |ui| {
            ui.horizontal_centered(|ui| {
                ui.add(Avatar::blob_of("Kanso Studio").size(42.0));
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.add(Text::new("Kanso Studio").style(TextStyle::Title));
                    label_muted(ui, "Spring editorial cycle · Clay finish in Daylight");
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let _ = ui.add(Button::new("Publish").icon("arrow-right"));
                    let _ = ui.add(Button::secondary("Preview"));
                    let mut period = 1usize;
                    ui.add(
                        Segmented::new(&mut period)
                            .item(0, "Today")
                            .item(1, "Week")
                            .item(2, "Quarter"),
                    );
                });
            });
        },
    );

    let top_y = 94.0;
    let left_w = 408.0;
    let mid_w = 390.0;
    let right_w = W - pad * 2.0 - left_w - mid_w - gap * 2.0;

    // Left tall Clay card — Editorial Checklist & Actions
    let left_rect = Rect::from_min_size(pos2(pad, top_y), vec2(left_w, H - top_y - pad));
    card(ui, left_rect, 26.0, 24.0, 14.0, |ui| {
        ui.horizontal(|ui| {
            heading(ui, "Release Checklist");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Badge::new("5 of 7").tone(Tone::Accent));
            });
        });
        ui.add(Progress::fill(0.71).label("Readiness").detail("71%"));
        ui.add(Divider::new());

        let items = [
            ("Finalize tactile Clay elevation", true),
            ("Audit OKLCH daylight contrast", true),
            ("Record spring curve benchmarks", true),
            ("Polish blob avatar expressions", true),
            ("Export high-DPI press kit", true),
            ("Ship interactive playground", false),
            ("Publish v0.4 announcement", false),
        ];
        for (txt, done) in items {
            let mut v = done;
            ui.add(Checkbox::new(&mut v).label(txt));
        }
        ui.add_space(12.0);
        ui.add(Divider::new());
        let mut focus = 0.78_f32;
        ui.add(Slider::new(&mut focus, 0.0..=1.0).label("Focus intensity"));
    });

    // Middle top — BarChart ("Weekly cadence")
    let mid_x = pad + left_w + gap;
    let chart_rect = Rect::from_min_size(pos2(mid_x, top_y), vec2(mid_w, 344.0));
    let vals = [42.0, 58.0, 64.0, 88.0, 76.0, 52.0, 38.0];
    let days = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    place(ui, chart_rect, 0.0, |ui| {
        ui.add(
            BarChart::new(&vals)
                .labels(&days)
                .title("Weekly design cadence")
                .format(|v| format!("{v:.0}")),
        );
    });

    // Middle bottom — Warm Stat + Tags card
    let stat_rect = Rect::from_min_size(
        pos2(mid_x, top_y + 344.0 + gap),
        vec2(mid_w, H - top_y - 344.0 - gap - pad),
    );
    card(ui, stat_rect, 26.0, 22.0, 12.0, |ui| {
        heading(ui, "Team Velocity");
        ui.add(
            Stat::new("Completed craft tasks", "128")
                .moved("+24%", Tone::Good)
                .trend(&[14.0, 18.0, 16.0, 22.0, 25.0, 28.0, 31.0]),
        );
        ui.horizontal_wrapped(|ui| {
            for tag in ["Clay", "Warm Rose", "Accessible", "Zero CSS"] {
                let _ = Chip::new(tag).show(ui);
            }
        });
    });

    // Right column — Team Blob Avatars Check-in
    let right_x = mid_x + mid_w + gap;
    let right_rect = Rect::from_min_size(pos2(right_x, top_y), vec2(right_w, H - top_y - pad));
    card(ui, right_rect, 26.0, 22.0, 14.0, |ui| {
        heading(ui, "Studio Crew");
        label_muted(ui, "Procedural Blob avatars seeded by name");
        ui.add_space(4.0);

        let crew = [
            ("Clara Sato", "Design Lead", "Online", true),
            ("Devon Hale", "Motion & Shader", "In Studio", true),
            ("Nadia Moss", "Rust Systems", "Pairing", true),
            ("Owen Reid", "Typography", "Reviewing", false),
            ("Tessa Park", "Sound Design", "Mixing", true),
        ];
        for (name, role, status, here) in crew {
            ui.horizontal(|ui| {
                ui.add(Avatar::blob_of(name).size(44.0).here(here));
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.add(Text::new(name).style(TextStyle::Body));
                    label_muted(ui, role);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(Badge::new(status).tone(if here { Tone::Good } else { Tone::Plain }));
                });
            });
            ui.add(Divider::new());
        }
    });
}

// =============================================================================
// 05. MONOLITH FORGE — Zero-Chroma Crisp IDE (Mono · Night · Satin · Crisp)
// =============================================================================
fn draw_monolith_forge(ui: &mut Ui) {
    let look = benthic::look(ui);
    let t = look.tokens;

    // Top Crisp Bar with Breadcrumbs + Block Segmented
    ui.painter().line_segment(
        [pos2(0.0, 56.0), pos2(W, 56.0)],
        egui::Stroke::new(1.0, t.line),
    );
    window_dots(ui, pos2(22.0, 28.0), true);

    place(
        ui,
        Rect::from_min_size(pos2(80.0, 12.0), vec2(440.0, 32.0)),
        8.0,
        |ui| {
            Breadcrumbs::new(&["workspace", "benthic", "crates", "render_pass.rs"]).show(ui);
        },
    );

    place(
        ui,
        Rect::from_min_size(pos2(550.0, 12.0), vec2(280.0, 32.0)),
        8.0,
        |ui| {
            let mut tab = 0usize;
            ui.add(
                Segmented::new(&mut tab)
                    .look(SegmentedLook::Block)
                    .item(0, "Pipeline")
                    .item(1, "Shaders")
                    .item(2, "Profile"),
            );
        },
    );

    place(
        ui,
        Rect::from_min_size(pos2(930.0, 12.0), vec2(250.0, 32.0)),
        8.0,
        |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let _ = ui.add(Button::new("Build").icon("check"));
                ui.add(Badge::new("v0.4.0").tone(Tone::Plain));
            });
        },
    );

    // Left Crate Explorer Column
    let left_rect = Rect::from_min_max(pos2(0.0, 56.0), pos2(248.0, H));
    ui.painter().line_segment(
        [pos2(248.0, 56.0), pos2(248.0, H)],
        egui::Stroke::new(1.0, t.line),
    );
    place(ui, left_rect.shrink(16.0), 10.0, |ui| {
        let mut q = String::new();
        ui.add(SearchField::new(&mut q).hint("Filter symbols"));
        ui.add_space(4.0);
        label_muted(ui, "CRATES / BENTHIC");
        let files = [
            ("folder", "src/glass", false),
            ("layers", "src/surface.rs", false),
            ("pulse", "src/motion.rs", false),
            ("git-commit", "src/render_pass.rs", true),
            ("colours", "src/palette/oklch.rs", false),
            ("settings", "src/theme.rs", false),
            ("list", "src/catalogue.rs", false),
        ];
        for (ico, name, active) in files {
            let row_rect = ui.allocate_space(vec2(ui.available_width(), 34.0)).1;
            if active {
                surface(ui, &look, row_rect, 6.0, Role::Raised, 0.3);
            }
            place(ui, row_rect.shrink2(vec2(10.0, 6.0)), 8.0, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(Icon::new(ico).size(15.0));
                    ui.add(Text::new(name).style(TextStyle::Body));
                });
            });
        }
    });

    // Center Build & Config Surface
    let center_rect = Rect::from_min_max(pos2(272.0, 76.0), pos2(864.0, H - 24.0));
    card(ui, center_rect, 10.0, 24.0, 16.0, |ui| {
        ui.horizontal(|ui| {
            heading(ui, "Release Target Pipeline");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Badge::new("aarch64-apple-darwin").tone(Tone::Plain));
            });
        });
        ui.add(
            Progress::steps(3, 4)
                .label("Stage 3 of 4 · Link & verify")
                .detail("75%"),
        );
        ui.add(Divider::new());

        let mut triple = String::from("aarch64-apple-darwin");
        ui.add(TextField::singleline(&mut triple).label("Target triple"));

        let mut shortcut = Some(KeyboardShortcut::new(
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::B,
        ));
        ui.add(ShortcutField::new(&mut shortcut).label("Rebuild shortcut"));

        ui.horizontal(|ui| {
            let mut lto = true;
            let mut strip = true;
            let mut gpu = true;
            ui.add(Toggle::new(&mut lto).label("Thin LTO"));
            ui.add_space(18.0);
            ui.add(Toggle::new(&mut strip).label("Strip debug"));
            ui.add_space(18.0);
            ui.add(Toggle::new(&mut gpu).label("WGPU glass"));
        });

        ui.add_space(6.0);
        let _ = FileDrop::new("Drop shader or font bundle", "Release to bundle")
            .choose("or browse workspace")
            .show(ui);
    });

    // Right Inspector
    let insp_rect = Rect::from_min_max(pos2(884.0, 56.0), pos2(W, H));
    place(ui, insp_rect, 8.0, |ui| {
        let mut samples = 4.0_f64;
        let mut budget = 16.6_f64;
        let mut scale = 2.0_f64;
        let mut vsync = true;
        let mut audit = true;

        Inspector::new("forge-insp")
            .head("layers", "Render Pass", "WGPU Pipeline")
            .section("Frame Budget", |ui| {
                ui.add(
                    NumberField::new(&mut samples)
                        .label("MSAA Samples")
                        .range(1.0..=8.0),
                );
                ui.add(
                    NumberField::new(&mut budget)
                        .label("Budget ms")
                        .range(4.0..=33.0),
                );
                ui.add(
                    NumberField::new(&mut scale)
                        .label("DPI Scale")
                        .range(1.0..=3.0),
                );
            })
            .section("Verification", |ui| {
                ui.add(Toggle::new(&mut vsync).label("Mailbox VSync"));
                ui.add(Toggle::new(&mut audit).label("A11y contrast gate"));
                ui.add_space(8.0);
                ui.add(
                    Progress::fill(0.29)
                        .label("GPU frame time")
                        .detail("4.8 ms"),
                );
            })
            .show(ui);
    });
}

// =============================================================================
// 06. CANOPY TELEMETRY — Deep Emerald Clay Ops (Green · Night · Clay · Soft)
// =============================================================================
fn draw_canopy_ops(ui: &mut Ui) {
    let pad = 28.0;
    let gap = 18.0;
    let inner_w = W - pad * 2.0;

    // Header bar
    place(
        ui,
        Rect::from_min_size(pos2(pad, 22.0), vec2(inner_w, 48.0)),
        12.0,
        |ui| {
            ui.horizontal_centered(|ui| {
                ui.add(Loader::new().size(22.0));
                ui.add_space(4.0);
                ui.add(Text::new("Canopy Telemetry").style(TextStyle::Title));
                ui.add(Badge::new("All systems nominal").tone(Tone::Good));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut span = 1usize;
                    ui.add(
                        Segmented::new(&mut span)
                            .item(0, "1h")
                            .item(1, "24h")
                            .item(2, "7d"),
                    );
                });
            });
        },
    );

    // Row 1: 3 Stat cards
    let sw = (inner_w - gap * 2.0) / 3.0;
    let y1 = 88.0;
    let stats = [
        (
            "Throughput",
            "142.8k/s",
            "+9.4%",
            Tone::Good,
            [110.0, 118.0, 124.0, 129.0, 136.0, 140.0, 143.0],
        ),
        (
            "Edge p99",
            "11.4 ms",
            "-22%",
            Tone::Good,
            [15.8, 14.9, 14.1, 13.2, 12.5, 11.9, 11.4],
        ),
        (
            "Error budget",
            "99.98%",
            "Healthy",
            Tone::Accent,
            [99.95, 99.96, 99.97, 99.97, 99.98, 99.98, 99.98],
        ),
    ];
    for (i, (title, val, delta, tone, trend)) in stats.iter().enumerate() {
        let r = Rect::from_min_size(pos2(pad + i as f32 * (sw + gap), y1), vec2(sw, 132.0));
        place(ui, r, 0.0, |ui| {
            ui.add(Stat::new(*title, *val).moved(*delta, *tone).trend(trend));
        });
    }

    // Row 2: Left BarChart + Ceiling Slider | Right Cluster Table
    let y2 = y1 + 132.0 + gap;
    let h2 = H - y2 - pad;
    let left_w = 500.0;
    let right_w = inner_w - left_w - gap;

    let chart_r = Rect::from_min_size(pos2(pad, y2), vec2(left_w, 326.0));
    let load = [78.0, 92.0, 64.0, 85.0, 54.0, 71.0];
    let regions = ["FRA", "LHR", "IAD", "SFO", "TLV", "SIN"];
    place(ui, chart_r, 0.0, |ui| {
        ui.add(
            BarChart::new(&load)
                .labels(&regions)
                .title("Regional edge traffic (k/s)")
                .format(|v| format!("{v:.0}k")),
        );
    });

    let ctrl_r = Rect::from_min_size(pos2(pad, y2 + 326.0 + gap), vec2(left_w, h2 - 326.0 - gap));
    card(ui, ctrl_r, 22.0, 18.0, 10.0, |ui| {
        let mut cap = 0.76_f32;
        ui.horizontal(|ui| {
            heading(ui, "Autoscale Ceiling");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Badge::new("76% cap").tone(Tone::Accent));
            });
        });
        ui.add(
            Slider::new(&mut cap, 0.0..=1.0)
                .ticks(5)
                .label("Max cluster utilization"),
        );
    });

    // Right Cluster Table card
    let tbl_r = Rect::from_min_size(pos2(pad + left_w + gap, y2), vec2(right_w, h2));
    card(ui, tbl_r, 24.0, 22.0, 14.0, |ui| {
        ui.horizontal(|ui| {
            heading(ui, "Active Edge Clusters");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let _ = ui.add(Button::secondary("Drain node").icon("pulse"));
            });
        });
        let rows = [
            (
                "eu-central-fra",
                "41,200/s",
                "9.2 ms",
                "Healthy",
                Tone::Good,
            ),
            ("eu-west-lhr", "38,940/s", "10.4 ms", "Healthy", Tone::Good),
            (
                "us-east-iad",
                "32,110/s",
                "11.8 ms",
                "Scaling",
                Tone::Accent,
            ),
            (
                "me-central-tlv",
                "18,450/s",
                "8.6 ms",
                "Healthy",
                Tone::Good,
            ),
            ("ap-south-sin", "12,100/s", "16.2 ms", "Warming", Tone::Care),
        ];
        let mut chosen = vec![0usize];
        Table::new("canopy-nodes", rows.len())
            .look(TableLook::Hollow)
            .column(TableColumn::text("Cluster").grow())
            .column(TableColumn::number("Rate").width(105.0))
            .column(TableColumn::number("P99").width(80.0))
            .column(TableColumn::badge("State").width(104.0))
            .chosen(&mut chosen)
            .show(ui, |cell| {
                let (name, rate, p99, state, tone) = rows[cell.row];
                match cell.column {
                    0 => {
                        cell.text(name);
                    }
                    1 => {
                        cell.number(rate);
                    }
                    2 => {
                        cell.number(p99);
                    }
                    _ => {
                        cell.badge(state, tone);
                    }
                }
            });

        ui.add_space(10.0);
        ui.add(
            Progress::fill(0.92)
                .label("Global mesh sync")
                .detail("6 / 6 regions"),
        );
    });
}

#[test]
#[ignore]
fn render_all_promo_screens() {
    // 1. Purple · Night · Satin · Soft (Modular Synth Patch Bay)
    render_screen(
        "01_aether_modular",
        Theme::new(Scheme::PURPLE)
            .mode(Mode::Dark)
            .finish(Finish::Satin)
            .softness(Softness::Soft),
        draw_aether_modular,
    );

    // 2. Blue · Day · Soft · Softer (Editorial SaaS Analytics)
    render_screen(
        "02_meridian_day",
        Theme::new(Scheme::BLUE)
            .mode(Mode::Light)
            .finish(Finish::Soft)
            .softness(Softness::Softer),
        draw_meridian_day,
    );

    // 3. Sky · Night · Soft · Round · Glass (GPU Glass + Twilight Mesh)
    render_screen(
        "03_tide_glass",
        Theme::new(Scheme::SKY)
            .mode(Mode::Dark)
            .finish(Finish::Soft)
            .softness(Softness::Round)
            .floating_finish(Finish::Glass),
        draw_tide_glass,
    );

    // 4. Rose · Day · Clay · Softer (Warm Sculpted Clay Workspace)
    render_screen(
        "04_kanso_clay",
        Theme::new(Scheme::ROSE)
            .mode(Mode::Light)
            .finish(Finish::Clay)
            .softness(Softness::Softer),
        draw_kanso_clay,
    );

    // 5. Mono · Night · Satin · Crisp (Architectural Monochrome Forge)
    render_screen(
        "05_monolith_forge",
        Theme::new(Scheme::MONO)
            .mode(Mode::Dark)
            .finish(Finish::Satin)
            .softness(Softness::Crisp),
        draw_monolith_forge,
    );

    // 6. Green · Night · Clay · Soft (Deep Emerald Telemetry)
    render_screen(
        "06_canopy_ops",
        Theme::new(Scheme::GREEN)
            .mode(Mode::Dark)
            .finish(Finish::Clay)
            .softness(Softness::Soft),
        draw_canopy_ops,
    );
}
