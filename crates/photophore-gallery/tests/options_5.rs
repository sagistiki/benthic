//! Option boards for Sagi: phase 5, materials (glass, gradients, grain). Pictures and videos
//! only; none of them is in the kit until he picks.
//! `cargo test -p photophore-gallery --test options_5 -- --ignored <name>` writes `options/*`.
//!
//! Glass is drawn on the GPU (`options_5/gpu.rs`, the demo's pass). A board is drawn twice:
//! first the pages under the glass, as a picture; then that picture as the backdrop the glass
//! bends and frosts, with the floating things on top.

#![allow(clippy::too_many_arguments)]

#[path = "options_5/gpu.rs"]
mod gpu;

use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Shape, Stroke, Ui, Vec2, pos2, vec2};
use eframe::egui_wgpu;
use egui_kittest::Harness;
use photophore::icon::Icon;
use photophore::palette::mix;
use photophore::shape::{Softness, outline};
use photophore::text::{TextStyle, paint_text};
use photophore::theme::{Look, Mode, Theme};

// ---------- glass ----------

/// How a pane of glass looks.
#[derive(Clone, Copy)]
struct GlassLook {
    /// How blurred what is behind is: 0 sharp, 1 lightly (about 4 points), 2 halfway, 3 deeply.
    blur: f32,
    /// How far its rim bends what is behind it, in points.
    bend: f32,
    /// How wide that rim is, in points.
    rim: f32,
    /// How much deeper the tint goes where what is behind is far from it (legibility).
    adapt: f32,
    shadow: f32,
    /// Vibrancy: how much fuller colours come through (1 as they are).
    saturation: f32,
    tint: Color32,
    tint_amount: f32,
    /// How far red and blue part from green at the rim (0.1 in the demo).
    disperse: f32,
    /// How bright the lit rim is (1 in the demo).
    rim_light: f32,
    /// Grain carried inside frosted glass (0.28 in the demo).
    grain_in: f32,
    /// How much the flat top magnifies (1: not at all).
    zoom: f32,
}

/// Everything a frame needs to add panes of glass.
struct Glass {
    full: Rect,
    ppp: f32,
    next: usize,
}

impl Glass {
    fn new(ui: &Ui) -> Glass {
        Glass {
            full: ui.ctx().content_rect(),
            ppp: ui.ctx().pixels_per_point(),
            next: 0,
        }
    }

    /// A pane of glass in `rect`; its corners are the kit's squircle (`smooth`) or circles.
    fn pane(&mut self, ui: &Ui, rect: Rect, radius: f32, smooth: bool, look: GlassLook) {
        self.pane_ex(ui, rect, radius, smooth, look, 1.0, None);
    }

    /// A pane at `alpha`, flowing like liquid into `other` (a rect, its radius, and how wide
    /// the flow between them is, in points) when given.
    fn pane_ex(
        &mut self,
        ui: &Ui,
        rect: Rect,
        radius: f32,
        smooth: bool,
        look: GlassLook,
        alpha: f32,
        other: Option<(Rect, f32, f32)>,
    ) {
        if gpu::MAX_PANES <= self.next || alpha <= 0.001 {
            return;
        }
        let corner = |rect: Rect, radius: f32| {
            let half = rect.width().min(rect.height()) / 2.0;
            if smooth {
                let wanted = (radius * 1.5287).max(0.01);
                let extent = wanted.min(half);
                (extent, 2.0 + 1.3 * extent / wanted)
            } else {
                (radius.min(half), 2.0)
            }
        };
        let (extent, power) = corner(rect, radius);
        let s = self.ppp;
        let c = rect.center();
        let [r, g, b, _] = look.tint.to_array();
        let (oc, ohalf, oextent, opower, k) = match other {
            Some((o, oradius, k)) => {
                let (e, n) = corner(o, oradius);
                (o.center(), o.size() / 2.0, e, n, k)
            }
            None => (c, rect.size() / 2.0, extent, power, 0.0),
        };
        let data = [
            c.x * s,
            c.y * s,
            rect.width() / 2.0 * s,
            rect.height() / 2.0 * s,
            extent * s,
            power,
            look.rim,
            look.bend,
            look.blur,
            look.adapt,
            look.shadow * ui.opacity(),
            look.saturation,
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            look.tint_amount,
            look.disperse,
            look.rim_light,
            1.0,
            look.grain_in,
            oc.x * s,
            oc.y * s,
            ohalf.x * s,
            ohalf.y * s,
            oextent * s,
            opower,
            k * s,
            alpha.clamp(0.0, 1.0),
            look.zoom,
            0.0,
            0.0,
            0.0,
        ];
        ui.painter().add(egui_wgpu::Callback::new_paint_callback(
            self.full,
            gpu::Pane {
                index: self.next,
                data,
            },
        ));
        self.next += 1;
    }
}

// ---------- the frame of a board ----------

type Page = fn(&mut Ui, &Look, usize, Rect, bool);
type Float = fn(&mut Ui, &Look, usize, Rect, bool, &mut Glass);

struct Cell {
    option: usize,
    rtl: bool,
    area: Rect,
}

/// The cells of a board of `n` options: each column shows its option twice, from the left
/// (English) above and from the right (Hebrew) below.
fn cells(full: Rect, n: usize) -> Vec<Cell> {
    let gap = 22.0;
    let col = (full.width() - 48.0 - gap * (n as f32 - 1.0)) / n as f32;
    let mut out = Vec::new();
    for k in 0..n {
        let x = full.left() + 24.0 + k as f32 * (col + gap);
        let body = Rect::from_min_max(
            pos2(x, full.top() + 20.0 + 78.0),
            pos2(x + col, full.bottom() - 16.0),
        );
        let half = (body.height() - 18.0) / 2.0;
        for (r, rtl) in [(0, false), (1, true)] {
            let label_y = body.top() + r as f32 * (half + 18.0);
            out.push(Cell {
                option: k,
                rtl,
                area: Rect::from_min_size(
                    pos2(body.left(), label_y + 20.0),
                    vec2(col, half - 20.0),
                ),
            });
        }
    }
    out
}

fn titles(ui: &Ui, look: &Look, full: Rect, options: &[(&str, &str)]) {
    let t = look.tokens;
    let n = options.len();
    let gap = 22.0;
    let col = (full.width() - 48.0 - gap * (n as f32 - 1.0)) / n as f32;
    for (k, (title, what)) in options.iter().enumerate() {
        let x = full.left() + 24.0 + k as f32 * (col + gap);
        let top = full.top() + 20.0;
        text(
            ui,
            pos2(x, top),
            Align2::LEFT_TOP,
            title,
            TextStyle::Heading,
            t.text,
        );
        let galley = ui.painter().layout(
            (*what).to_owned(),
            egui::FontId::proportional(11.5),
            t.muted,
            col,
        );
        ui.painter().galley(pos2(x, top + 28.0), galley, t.muted);
    }
    for cell in cells(full, n) {
        let y = cell.area.top() - 20.0;
        let (at, anchor, words) = if cell.rtl {
            (pos2(cell.area.right(), y), Align2::RIGHT_TOP, "עברית")
        } else {
            (pos2(cell.area.left(), y), Align2::LEFT_TOP, "English")
        };
        text(ui, at, anchor, words, TextStyle::Caption, t.muted);
    }
}

fn options_dir() -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("options");
    std::fs::create_dir_all(&dir).expect("options dir");
    dir
}

/// Draws the pages of every cell, then the floating things over them in glass.
fn glass_board(
    name: &str,
    size: Vec2,
    options: &'static [(&'static str, &'static str)],
    page: Page,
    float: Float,
) {
    let dir = options_dir();
    for (mode, suffix) in [(Mode::Dark, "night"), (Mode::Light, "day")] {
        let under = render_pages(size, mode, options, page);
        let path = dir.join(format!("{name}_{suffix}.png"));
        render_glass(size, mode, options.len(), under, 0.0, float, &path);
    }
}

fn render_pages(
    size: Vec2,
    mode: Mode,
    options: &'static [(&'static str, &'static str)],
    page: Page,
) -> Picture {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            photophore::install(ui.ctx(), Theme::default().mode(mode));
            let look = photophore::look(ui);
            let full = ui.max_rect();
            ui.painter().rect_filled(full, 0.0, look.tokens.bg);
            titles(ui, &look, full, options);
            for cell in cells(full, options.len()) {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell.area));
                child.set_clip_rect(cell.area);
                page(&mut child, &look, cell.option, cell.area, cell.rtl);
            }
        });
    harness.run_steps(3);
    let image = harness.render().expect("render pages");
    let size = [image.width(), image.height()];
    Picture {
        pixels: Arc::new(image.into_raw()),
        size,
    }
}

/// A picture of the pages under the glass.
#[derive(Clone)]
struct Picture {
    pixels: Arc<Vec<u8>>,
    size: [u32; 2],
}

fn render_glass(
    size: Vec2,
    mode: Mode,
    n: usize,
    under: Picture,
    grain: f32,
    float: Float,
    path: &std::path::Path,
) {
    let state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let gpu = gpu::Gpu::new(&state.device, state.target_format);
    state.renderer.write().callback_resources.insert(gpu);
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(state);
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            photophore::install(ui.ctx(), Theme::default().mode(mode));
            let look = photophore::look(ui);
            let full = ui.max_rect();
            let mut globals = [0.0_f32; 28];
            globals[5] = grain;
            globals[6] = look.night;
            ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                ui.ctx().content_rect(),
                gpu::Backdrop {
                    source: gpu::Source::Picture {
                        pixels: under.pixels.clone(),
                        size: under.size,
                    },
                    globals,
                },
            ));
            let mut glass = Glass::new(ui);
            for cell in cells(full, n) {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell.area));
                child.set_clip_rect(cell.area.expand(40.0));
                float(
                    &mut child,
                    &look,
                    cell.option,
                    cell.area,
                    cell.rtl,
                    &mut glass,
                );
            }
        });
    harness.run_steps(3);
    harness
        .render()
        .expect("render glass")
        .save(path)
        .expect("save");
}

// ---------- small drawing helpers ----------

fn text(ui: &Ui, at: Pos2, anchor: Align2, words: &str, style: TextStyle, colour: Color32) -> Rect {
    paint_text(ui.painter(), at, anchor, words, style, colour)
}

/// Words at the start side of `x0..x1` (the left, or the right in Hebrew), centred on `y`.
fn start_text(
    ui: &Ui,
    x0: f32,
    x1: f32,
    y: f32,
    rtl: bool,
    words: &str,
    style: TextStyle,
    colour: Color32,
) -> Rect {
    if rtl {
        text(ui, pos2(x1, y), Align2::RIGHT_CENTER, words, style, colour)
    } else {
        text(ui, pos2(x0, y), Align2::LEFT_CENTER, words, style, colour)
    }
}

/// A span of width `w` that starts `from` points in from the start side of `r`.
fn span(r: Rect, rtl: bool, from: f32, w: f32) -> (f32, f32) {
    if rtl {
        (r.right() - from - w, r.right() - from)
    } else {
        (r.left() + from, r.left() + from + w)
    }
}

/// The x of a point `from` in from the start side of `r`.
fn at_start(r: Rect, rtl: bool, from: f32) -> f32 {
    if rtl {
        r.right() - from
    } else {
        r.left() + from
    }
}

fn icon(ui: &Ui, name: &str, centre: Pos2, size: f32, colour: Color32) {
    Icon::new(name).paint(
        ui,
        Rect::from_center_size(centre, Vec2::splat(size)),
        colour,
    );
}

/// A soft block whose colour runs from `a` at its top start to `b` at its bottom end.
fn gradient_block(ui: &Ui, rect: Rect, radius: f32, a: Color32, b: Color32, rtl: bool) {
    let points = outline(rect, radius, Softness::Soft);
    let mut mesh = egui::Mesh::default();
    let at = |p: Pos2| {
        let x = (p.x - rect.left()) / rect.width();
        let x = if rtl { 1.0 - x } else { x };
        let y = (p.y - rect.top()) / rect.height();
        mix(a, b, (0.55 * x + 0.45 * y).clamp(0.0, 1.0))
    };
    mesh.colored_vertex(rect.center(), at(rect.center()));
    for p in &points {
        mesh.colored_vertex(*p, at(*p));
    }
    let n = points.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    ui.painter().add(Shape::mesh(mesh));
}

const RED: Color32 = Color32::from_rgb(0xee, 0x60, 0x55);
const GREEN: Color32 = Color32::from_rgb(0x60, 0xd3, 0x94);
const YELLOW: Color32 = Color32::from_rgb(0xff, 0xd9, 0x7d);
const SKY: Color32 = Color32::from_rgb(0xa9, 0xde, 0xf9);
const LILAC: Color32 = Color32::from_rgb(0xe4, 0xc1, 0xf9);
const BLUE: Color32 = Color32::from_rgb(0x3e, 0x7d, 0xa0);
const PURPLE: Color32 = Color32::from_rgb(0x8e, 0x7d, 0xbe);
const ROSE: Color32 = Color32::from_rgb(0xd8, 0x8c, 0x9a);

// ---------- the page under the glass ----------

/// A page of albums: tiles of colour with their names, and a list under them.
fn albums_page(ui: &mut Ui, look: &Look, _option: usize, area: Rect, rtl: bool) {
    let t = look.tokens;
    let names_en = ["Trips", "Studio", "Garden", "Night", "Sea", "Market"];
    let names_he = ["טיולים", "סטודיו", "גינה", "לילה", "ים", "שוק"];
    let colours = [
        (SKY, BLUE),
        (LILAC, PURPLE),
        (GREEN, YELLOW),
        (PURPLE, BLUE),
        (SKY, GREEN),
        (YELLOW, RED),
    ];
    let inner = area.shrink2(vec2(12.0, 0.0));
    let top = area.top() + 66.0;
    let gap = 12.0;
    let w = (inner.width() - 2.0 * gap) / 3.0;
    let h = w * 0.78;
    for i in 0..6 {
        let (row, colm) = (i / 3, i % 3);
        let (x0, _) = span(inner, rtl, colm as f32 * (w + gap), w);
        let y = top + row as f32 * (h + 34.0);
        let tile = Rect::from_min_size(pos2(x0, y), vec2(w, h));
        gradient_block(ui, tile, 12.0, colours[i].0, colours[i].1, rtl);
        let names = if rtl { names_he } else { names_en };
        start_text(
            ui,
            tile.left(),
            tile.right(),
            tile.bottom() + 13.0,
            rtl,
            names[i],
            TextStyle::Label,
            t.text,
        );
    }
    // A list of recent photos under the tiles.
    let list_top = top + 2.0 * (h + 34.0) + 4.0;
    let rows_en = [
        "Harbour at dawn",
        "Lights over the old market",
        "Studio portraits",
        "Rain on the window",
    ];
    let rows_he = [
        "הנמל עם שחר",
        "אורות מעל השוק הישן",
        "דיוקנאות בסטודיו",
        "גשם על החלון",
    ];
    for (i, colour) in [ROSE, SKY, YELLOW, LILAC].into_iter().enumerate() {
        let y = list_top + i as f32 * 40.0;
        if area.bottom() < y {
            break;
        }
        let (x0, _) = span(inner, rtl, 0.0, 32.0);
        gradient_block(
            ui,
            Rect::from_min_size(pos2(x0, y), vec2(32.0, 32.0)),
            8.0,
            colour,
            mix(colour, BLUE, 0.6),
            rtl,
        );
        let words = if rtl { rows_he[i] } else { rows_en[i] };
        let (x0, x1) = span(inner, rtl, 44.0, inner.width() - 44.0);
        start_text(ui, x0, x1, y + 9.0, rtl, words, TextStyle::Body, t.text);
        start_text(
            ui,
            x0,
            x1,
            y + 25.0,
            rtl,
            if rtl {
                "לפני שעתיים"
            } else {
                "2 hours ago"
            },
            TextStyle::Caption,
            t.muted,
        );
    }
}

// ---------- floating things in glass ----------

const MENU_ROWS: [(&str, &str, &str); 5] = [
    ("folder-plus", "New album", "אלבום חדש"),
    ("edit", "Rename", "שינוי שם"),
    ("copy", "Duplicate", "שכפול"),
    ("share", "Share", "שיתוף"),
    ("trash", "Delete", "מחיקה"),
];
const MENU_ROW_H: f32 = 32.0;
const MENU_W: f32 = 196.0;

/// The floating toolbar over the page; returns the rect of its open tool ("more").
fn toolbar(
    ui: &mut Ui,
    look: &Look,
    rtl: bool,
    area: Rect,
    g: &mut Glass,
    glass: GlassLook,
    open: f32,
) -> Rect {
    let ink = look.tokens.text;
    let bar = Rect::from_min_size(
        pos2(area.left() + 8.0, area.top() + 8.0),
        vec2(area.width() - 16.0, 46.0),
    );
    g.pane(ui, bar, 15.0, true, glass);
    let mid = bar.center().y;
    icon(
        ui,
        "sidebar",
        pos2(at_start(bar, rtl, 23.0), mid),
        19.0,
        ink,
    );
    let (x0, x1) = span(bar, rtl, 44.0, 140.0);
    start_text(
        ui,
        x0,
        x1,
        mid,
        rtl,
        if rtl { "אלבומים" } else { "Albums" },
        TextStyle::Label,
        ink,
    );
    let end = |from: f32| at_start(bar, !rtl, from);
    let more = Rect::from_center_size(pos2(end(23.0), mid), vec2(32.0, 32.0));
    if 0.0 < open {
        ui.painter().add(Shape::convex_polygon(
            outline(more, 9.0, Softness::Soft),
            ink.gamma_multiply(0.12 * open.clamp(0.0, 1.0)),
            Stroke::NONE,
        ));
    }
    icon(ui, "more", more.center(), 19.0, ink);
    icon(ui, "plus", pos2(end(59.0), mid), 19.0, ink);
    icon(ui, "search", pos2(end(95.0), mid), 19.0, ink);
    more
}

/// Where the menu of the open tool `more` stands: under it, toward the start.
fn menu_rect(rtl: bool, more: Rect) -> Rect {
    let h = 5.0 + MENU_ROW_H * 5.0 + 9.0 + 5.0;
    let x = if rtl {
        more.left() - 2.0
    } else {
        more.right() + 2.0 - MENU_W
    };
    Rect::from_min_size(pos2(x, more.bottom() + 15.0), vec2(MENU_W, h))
}

/// The menu's rows (Wash) at `alpha`.
fn menu_rows(ui: &Ui, look: &Look, rtl: bool, menu: Rect, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    let ink = look.tokens.text.gamma_multiply(alpha);
    let mut y = menu.top() + 5.0;
    for (i, (name, en, he)) in MENU_ROWS.iter().enumerate() {
        if i == 4 {
            let line_y = y + 4.5;
            ui.painter().line_segment(
                [
                    pos2(menu.left() + 12.0, line_y),
                    pos2(menu.right() - 12.0, line_y),
                ],
                Stroke::new(1.0, ink.gamma_multiply(0.16)),
            );
            y += 9.0;
        }
        let row = Rect::from_min_size(
            pos2(menu.left() + 5.0, y),
            vec2(menu.width() - 10.0, MENU_ROW_H),
        );
        if i == 1 {
            ui.painter().add(Shape::convex_polygon(
                outline(row, 9.0, Softness::Soft),
                ink.gamma_multiply(0.10),
                Stroke::NONE,
            ));
        }
        let colour = if i == 4 {
            RED.gamma_multiply(alpha)
        } else {
            ink
        };
        icon(
            ui,
            name,
            pos2(at_start(row, rtl, 18.0), row.center().y),
            16.0,
            colour,
        );
        let (x0, x1) = span(row, rtl, 36.0, 140.0);
        start_text(
            ui,
            x0,
            x1,
            row.center().y,
            rtl,
            if rtl { he } else { en },
            TextStyle::Body,
            colour,
        );
        y += MENU_ROW_H;
    }
}

/// A toast at the bottom of `area`, from the end side.
fn toast(ui: &mut Ui, look: &Look, rtl: bool, area: Rect, g: &mut Glass, glass: GlassLook) {
    let t = look.tokens;
    let ink = t.text;
    let toast_w = (area.width() - 16.0).min(300.0);
    let toast = Rect::from_min_size(
        pos2(
            if rtl {
                area.left() + 8.0
            } else {
                area.right() - 8.0 - toast_w
            },
            area.bottom() - 8.0 - 62.0,
        ),
        vec2(toast_w, 62.0),
    );
    g.pane(ui, toast, 16.0, true, glass);
    icon(
        ui,
        "success",
        pos2(at_start(toast, rtl, 26.0), toast.center().y),
        20.0,
        GREEN,
    );
    let (x0, x1) = span(toast, rtl, 48.0, toast_w - 60.0);
    start_text(
        ui,
        x0,
        x1,
        toast.top() + 21.0,
        rtl,
        if rtl { "נשמר" } else { "Saved" },
        TextStyle::Label,
        ink,
    );
    start_text(
        ui,
        x0,
        x1,
        toast.top() + 41.0,
        rtl,
        if rtl {
            "3 תמונות הועברו לטיולים"
        } else {
            "3 photos moved to Trips"
        },
        TextStyle::Caption,
        mix(ink, t.bg, 0.18),
    );
}

/// A floating toolbar over the page, its menu open, and a toast; all in `glass`.
fn floating_set(ui: &mut Ui, look: &Look, rtl: bool, area: Rect, g: &mut Glass, glass: GlassLook) {
    let more = toolbar(ui, look, rtl, area, g, glass, 1.0);
    let menu = menu_rect(rtl, more);
    g.pane(ui, menu, 14.0, true, glass);
    menu_rows(ui, look, rtl, menu, 1.0);
    toast(ui, look, rtl, area, g, glass);
}

// ---------- board 1: the finish ----------

const FINISH_OPTIONS: &[(&str, &str)] = &[
    (
        "A  Regular",
        "A lens: lightly blurred, its rim magnifies and bends what is behind, light on two edges.",
    ),
    (
        "B  Clear",
        "Almost no blur: the page shows through sharp, bent at the rim; dimmed to keep words readable.",
    ),
    (
        "C  Thick",
        "A deep rim: stronger magnifying, the colours part at the edge, brighter light.",
    ),
    (
        "D  Frosted",
        "Deeply blurred body with the same lens rim and light; the quietest behind words.",
    ),
];

fn finish_look(look: &Look, option: usize) -> GlassLook {
    let night = look.night;
    let pane_tint = mix(
        Color32::from_rgb(250, 250, 252),
        Color32::from_rgb(18, 18, 22),
        night,
    );
    let base = GlassLook {
        blur: 2.1,
        bend: 20.0,
        rim: 16.0,
        adapt: 0.55,
        shadow: 0.42,
        saturation: 1.5,
        tint: pane_tint,
        tint_amount: 0.30,
        disperse: 0.07,
        rim_light: 1.0,
        grain_in: 0.0,
        zoom: 1.0,
    };
    match option {
        0 => base,
        1 => GlassLook {
            blur: 0.12,
            bend: 24.0,
            rim: 18.0,
            adapt: 1.4,
            saturation: 1.2,
            tint_amount: 0.20,
            disperse: 0.04,
            ..base
        },
        2 => GlassLook {
            blur: 2.0,
            bend: 38.0,
            rim: 28.0,
            disperse: 0.16,
            rim_light: 1.35,
            ..base
        },
        _ => GlassLook {
            blur: 3.0,
            bend: 14.0,
            rim: 12.0,
            saturation: 1.35,
            tint_amount: 0.38,
            adapt: 0.4,
            disperse: 0.05,
            rim_light: 0.9,
            ..base
        },
    }
}

fn finish_float(ui: &mut Ui, look: &Look, option: usize, area: Rect, rtl: bool, g: &mut Glass) {
    floating_set(ui, look, rtl, area, g, finish_look(look, option));
}

#[test]
#[ignore = "writes the option board for Sagi"]
fn glass_finish_options() {
    glass_board(
        "glass_finish",
        vec2(1560.0, 1000.0),
        FINISH_OPTIONS,
        albums_page,
        finish_float,
    );
}

// ---------- videos ----------

type FloatAt = fn(&mut Ui, &Look, usize, Rect, bool, &mut Glass, f32);

/// Where a spring from 0 to 1 is `t` seconds after it starts.
fn spring_at(t: f32, stiffness: f32, damping: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let w = stiffness.sqrt();
    if damping < 1.0 {
        let wd = w * (1.0 - damping * damping).sqrt();
        1.0 - (-damping * w * t).exp() * ((wd * t).cos() + damping * w / wd * (wd * t).sin())
    } else {
        1.0 - (-w * t).exp() * (1.0 + w * t)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::from_min_max(
        pos2(lerp(a.left(), b.left(), t), lerp(a.top(), b.top(), t)),
        pos2(
            lerp(a.right(), b.right(), t),
            lerp(a.bottom(), b.bottom(), t),
        ),
    )
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One stage of a glass frame: draws floating things over a picture of everything before it.
struct Stage {
    harness: Harness<'static>,
    under: Arc<std::sync::Mutex<Picture>>,
}

fn stage(size: Vec2, n: usize, float: FloatAt, clock: Arc<std::sync::atomic::AtomicU32>) -> Stage {
    use std::sync::atomic::Ordering;
    let under = Arc::new(std::sync::Mutex::new(Picture {
        pixels: Arc::new(Vec::new()),
        size: [0, 0],
    }));
    let state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let gpu = gpu::Gpu::new(&state.device, state.target_format);
    state.renderer.write().callback_resources.insert(gpu);
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(state);
    let picture = under.clone();
    let harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            let t = f32::from_bits(clock.load(Ordering::Relaxed));
            photophore::install(ui.ctx(), Theme::default().mode(Mode::Dark));
            let look = photophore::look(ui);
            let full = ui.max_rect();
            let mut globals = [0.0_f32; 28];
            globals[6] = look.night;
            let under = picture.lock().expect("picture").clone();
            ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                ui.ctx().content_rect(),
                gpu::Backdrop {
                    source: gpu::Source::Picture {
                        pixels: under.pixels,
                        size: under.size,
                    },
                    globals,
                },
            ));
            let mut glass = Glass::new(ui);
            for cell in cells(full, n) {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell.area));
                child.set_clip_rect(cell.area.expand(40.0));
                float(
                    &mut child,
                    &look,
                    cell.option,
                    cell.area,
                    cell.rtl,
                    &mut glass,
                    t,
                );
            }
        });
    Stage { harness, under }
}

/// A video of the floating things moving over the pages, at night (and a still of `still_at`
/// seconds). Frames are 30 a second. Each stage draws over a picture of the stages before it,
/// so glass in a later stage sees the glass (and words) of the earlier ones.
fn glass_video(
    name: &str,
    size: Vec2,
    options: &'static [(&'static str, &'static str)],
    page: Page,
    stages: &[FloatAt],
    seconds: f32,
    still_at: f32,
) {
    use std::sync::atomic::{AtomicU32, Ordering};
    let dir = options_dir();
    let frames_dir = dir.join(format!("{name}_frames"));
    let _ = std::fs::remove_dir_all(&frames_dir);
    std::fs::create_dir_all(&frames_dir).expect("frames dir");
    let pages = render_pages(size, Mode::Dark, options, page);
    let n = options.len();
    let clock = Arc::new(AtomicU32::new(0));
    let mut stages: Vec<Stage> = stages
        .iter()
        .map(|f| stage(size, n, *f, clock.clone()))
        .collect();
    let frames = (seconds * 30.0).round() as usize;
    let still = (still_at * 30.0).round() as usize;
    for f in 0..frames {
        clock.store((f as f32 / 30.0).to_bits(), Ordering::Relaxed);
        let mut under = pages.clone();
        let last = stages.len() - 1;
        for (i, stage) in stages.iter_mut().enumerate() {
            *stage.under.lock().expect("picture") = under.clone();
            stage.harness.run_steps(1);
            let image = stage.harness.render().expect("render");
            if i == last {
                let path = frames_dir.join(format!("frame_{f:03}.png"));
                image.save(&path).expect("save frame");
                if f == still {
                    let _ = std::fs::copy(&path, dir.join(format!("{name}_still.png")));
                }
            } else {
                let size = [image.width(), image.height()];
                under = Picture {
                    pixels: Arc::new(image.into_raw()),
                    size,
                };
            }
        }
    }
    let status = std::process::Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-framerate", "30", "-i"])
        .arg(frames_dir.join("frame_%03d.png"))
        .args([
            "-vf",
            "scale=1560:-2",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "18",
        ])
        .arg(dir.join(format!("{name}.mp4")))
        .status()
        .expect("ffmpeg");
    assert!(status.success(), "ffmpeg");
    let _ = std::fs::remove_dir_all(&frames_dir);
}

// ---------- board 2: how glass arrives ----------

const ARRIVAL_OPTIONS: &[(&str, &str)] = &[
    (
        "A  Morph",
        "The button's glass grows into the menu, and back into the button when it closes.",
    ),
    (
        "B  Drop",
        "A drop pulls out of the button, joined to it by a liquid neck, then lets go.",
    ),
    (
        "C  Ripple",
        "The menu appears in its place; its rim ripples like water as it lands.",
    ),
    (
        "D  Grow",
        "The kit's arrival today: a small grow and a fade. The glass itself does not move.",
    ),
];

const T_PRESS: f32 = 0.45;
const T_OPEN: f32 = 0.6;
const T_CLOSE: f32 = 2.35;

/// How open the menu is at `t`, on a spring of `stiffness` and `damping` (past 1 when it overshoots).
fn openness(t: f32, stiffness: f32, damping: f32) -> f32 {
    if t < T_CLOSE {
        spring_at(t - T_OPEN, stiffness, damping)
    } else {
        1.0 - spring_at(t - T_CLOSE, stiffness, damping)
    }
}

fn arrival_float(
    ui: &mut Ui,
    look: &Look,
    option: usize,
    area: Rect,
    rtl: bool,
    g: &mut Glass,
    t: f32,
) {
    let glass = finish_look(look, 0);
    let pressed = smoothstep(T_PRESS, T_PRESS + 0.12, t)
        * (1.0 - smoothstep(T_CLOSE + 0.1, T_CLOSE + 0.4, t));
    let more = toolbar(ui, look, rtl, area, g, glass, pressed);
    let menu = menu_rect(rtl, more);
    // The menu's corner nearest the button, which it grows from.
    let anchor = pos2(if rtl { menu.left() } else { menu.right() }, menu.top());
    match option {
        0 => {
            let o = openness(t, 520.0, 0.80);
            let rect = lerp_rect(more, menu, o);
            let radius = lerp(9.0, 14.0, o.clamp(0.0, 1.0));
            g.pane_ex(
                ui,
                rect,
                radius,
                true,
                glass,
                (o * 5.0).clamp(0.0, 1.0),
                None,
            );
            let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area));
            inside.set_clip_rect(rect);
            menu_rows(&inside, look, rtl, menu, smoothstep(0.55, 0.9, o));
        }
        1 => {
            let o = openness(t, 380.0, 0.50);
            let rect = lerp_rect(more, menu, o);
            let radius = lerp(9.0, 14.0, o.clamp(0.0, 1.0));
            let thin = 1.0 - smoothstep(0.30, 0.95, o.clamp(0.0, 1.0));
            let drop = Rect::from_center_size(more.center(), more.size() * thin);
            let joint = (0.05 < thin).then_some((drop, 9.0 * thin, 14.0));
            g.pane_ex(
                ui,
                rect,
                radius,
                true,
                glass,
                (o * 5.0).clamp(0.0, 1.0),
                joint,
            );
            let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area));
            inside.set_clip_rect(rect);
            menu_rows(&inside, look, rtl, menu, smoothstep(0.6, 0.92, o));
        }
        2 => {
            let o = openness(t, 520.0, 0.80);
            let s = 0.9 + 0.1 * o;
            let rect = Rect::from_min_max(
                anchor + (menu.min - anchor) * s,
                anchor + (menu.max - anchor) * s,
            );
            let since = t - T_OPEN;
            let wobble = if 0.0 < since && t < T_CLOSE {
                1.0 + 0.9 * (-6.0 * since).exp() * (26.0 * since).sin()
            } else {
                1.0
            };
            let rippling = GlassLook {
                bend: glass.bend * wobble,
                rim: glass.rim * (1.0 + 0.35 * (wobble - 1.0)),
                ..glass
            };
            let alpha = (o * 1.6).clamp(0.0, 1.0);
            g.pane_ex(ui, rect, 14.0 * s, true, rippling, alpha, None);
            menu_rows(ui, look, rtl, rect, smoothstep(0.3, 0.8, o));
        }
        _ => {
            let o = openness(t, 520.0, 0.80).clamp(0.0, 1.0);
            let s = 0.96 + 0.04 * o;
            let pivot = pos2(menu.center().x, menu.top());
            let rect = Rect::from_min_max(
                pivot + (menu.min - pivot) * s,
                pivot + (menu.max - pivot) * s,
            );
            g.pane_ex(ui, rect, 14.0, true, glass, o, None);
            menu_rows(ui, look, rtl, rect, o);
        }
    }
}

#[test]
#[ignore = "writes the option board for Sagi"]
fn glass_arrival_options() {
    glass_video(
        "glass_arrival",
        vec2(1560.0, 1000.0),
        ARRIVAL_OPTIONS,
        albums_page,
        &[arrival_float],
        3.5,
        0.75,
    );
}

// ---------- board 3: the glass tab bar ----------

const TABBAR_OPTIONS: &[(&str, &str)] = &[
    (
        "A  Lens",
        "The marker is clear glass: it slides from tab to tab and magnifies the icons under it.",
    ),
    (
        "B  Liquid",
        "The marker stretches toward where it goes and catches up, like a drop pulled along.",
    ),
    (
        "C  Tinted",
        "The marker is glass filled with the accent; the icon on it turns to the accent's ink.",
    ),
    (
        "D  Drop",
        "The marker leaves a liquid neck behind it that thins and lets go as it arrives.",
    ),
];

const TABS: [(&str, &str, &str); 4] = [
    ("image", "Albums", "אלבומים"),
    ("map", "Places", "מקומות"),
    ("users", "People", "אנשים"),
    ("search", "Search", "חיפוש"),
];

/// When the chosen tab changes, and to which.
const TAB_STEPS: [(f32, f32); 3] = [(0.4, 2.0), (1.45, 3.0), (2.5, 0.0)];

/// Where the marker is at `t` (in tabs, 0 the first), on a spring of `stiffness` and `damping`;
/// and how fast it moves (tabs a second).
fn marker_at(t: f32, stiffness: f32, damping: f32) -> (f32, f32) {
    let place = |t: f32| {
        let mut x = 0.0;
        let mut from = 0.0;
        for (at, to) in TAB_STEPS {
            x += (to - from) * spring_at(t - at, stiffness, damping);
            from = to;
        }
        x
    };
    let dt = 1.0 / 240.0;
    (place(t), (place(t + dt) - place(t - dt)) / (2.0 * dt))
}

fn accent_ink(look: &Look) -> Color32 {
    let a = look.tokens.accent;
    mix(
        mix(a, Color32::BLACK, 0.25),
        mix(a, Color32::WHITE, 0.48),
        look.night,
    )
}

fn tab_bar_rect(area: Rect) -> Rect {
    Rect::from_center_size(
        pos2(area.center().x, area.bottom() - 14.0 - 31.0),
        vec2((area.width() - 24.0).min(320.0), 62.0),
    )
}

/// Tab `i` (fractional while moving) of `bar`, from the reading side.
fn tab_centre(bar: Rect, rtl: bool, i: f32) -> Pos2 {
    let cell = bar.width() / 4.0;
    let x = if rtl {
        bar.right() - (i + 0.5) * cell
    } else {
        bar.left() + (i + 0.5) * cell
    };
    pos2(x, bar.center().y)
}

fn tab_motion(option: usize, t: f32) -> (f32, f32) {
    match option {
        1 => marker_at(t, 380.0, 0.55),
        _ => marker_at(t, 520.0, 0.80),
    }
}

fn tab_marks(ui: &Ui, look: &Look, rtl: bool, bar: Rect, x: f32, accent: Color32) {
    let ink = look.tokens.text;
    for (i, (name, en, he)) in TABS.iter().enumerate() {
        let near = (1.0 - (x - i as f32).abs()).clamp(0.0, 1.0);
        let colour = mix(ink.gamma_multiply(0.72), accent, near);
        let c = tab_centre(bar, rtl, i as f32);
        icon(ui, name, c - vec2(0.0, 8.0), 22.0, colour);
        text(
            ui,
            c + vec2(0.0, 14.0),
            Align2::CENTER_CENTER,
            if rtl { he } else { en },
            TextStyle::Caption,
            colour,
        );
    }
}

/// First stage: the bar, its icons and names.
fn tabbar_float(
    ui: &mut Ui,
    look: &Look,
    option: usize,
    area: Rect,
    rtl: bool,
    g: &mut Glass,
    t: f32,
) {
    let glass = finish_look(look, 0);
    let bar = tab_bar_rect(area);
    g.pane(ui, bar, 31.0, false, glass);
    let (x, _) = tab_motion(option, t);
    let accent = accent_ink(look);
    if option != 2 {
        tab_marks(ui, look, rtl, bar, x, accent);
    }
}

/// Second stage: the marker, in glass over the bar.
fn tabbar_marker(
    ui: &mut Ui,
    look: &Look,
    option: usize,
    area: Rect,
    rtl: bool,
    g: &mut Glass,
    t: f32,
) {
    let glass = finish_look(look, 0);
    let bar = tab_bar_rect(area);
    let cell = bar.width() / 4.0;
    let marker = |i: f32| {
        Rect::from_center_size(
            tab_centre(bar, rtl, i),
            vec2(cell - 8.0, bar.height() - 10.0),
        )
    };
    let (x, v) = tab_motion(option, t);
    let clearish = GlassLook {
        blur: 0.0,
        bend: 10.0,
        rim: 12.0,
        tint_amount: 0.06,
        adapt: 0.0,
        saturation: 1.15,
        disperse: 0.08,
        rim_light: 1.2,
        shadow: 0.25,
        ..glass
    };
    match option {
        0 => g.pane(
            ui,
            marker(x),
            26.0,
            false,
            GlassLook {
                zoom: 1.22,
                ..clearish
            },
        ),
        1 => {
            // Stretched toward where it goes: longer the faster it moves.
            let m = marker(x);
            let stretch = (v.abs() * 9.0).min(cell * 0.7);
            let ahead = (v >= 0.0) != rtl;
            let (l, r) = if ahead {
                (m.left() - stretch * 0.07, m.right() + stretch * 0.4)
            } else {
                (m.left() - stretch * 0.4, m.right() + stretch * 0.07)
            };
            let squash = (stretch / cell * 6.0).min(6.0);
            let rect = Rect::from_min_max(pos2(l, m.top() + squash), pos2(r, m.bottom() - squash));
            g.pane(ui, rect, 26.0, false, clearish);
        }
        2 => {
            let tinted = GlassLook {
                blur: 1.2,
                tint: look.tokens.accent,
                tint_amount: 0.85,
                adapt: 0.0,
                bend: 8.0,
                rim: 10.0,
                ..glass
            };
            g.pane(ui, marker(x), 26.0, false, tinted);
            // The marks over it: on the accent where the marker is.
            tab_marks(ui, look, rtl, bar, x, look.tokens.on_accent);
        }
        _ => {
            // A neck back to the tab it left, thinning as the marker arrives.
            let k = TAB_STEPS.iter().rposition(|(at, _)| *at <= t);
            let (from, goal) = match k {
                Some(k) => (
                    if k == 0 { 0.0 } else { TAB_STEPS[k - 1].1 },
                    TAB_STEPS[k].1,
                ),
                None => (0.0, 0.0),
            };
            let travelled = if (goal - from).abs() < 0.01 {
                1.0
            } else {
                ((x - from) / (goal - from)).clamp(0.0, 1.0)
            };
            let thin = 1.0 - smoothstep(0.3, 0.85, travelled);
            let behind = Rect::from_center_size(
                tab_centre(bar, rtl, from + (x - from) * 0.3),
                vec2(cell * 0.55 * thin, (bar.height() - 10.0) * thin),
            );
            let joint = (0.05 < thin).then_some((behind, 26.0 * thin, 16.0));
            g.pane_ex(ui, marker(x), 26.0, false, clearish, 1.0, joint);
        }
    }
}

#[test]
#[ignore = "writes the option board for Sagi"]
fn glass_tabbar_options() {
    glass_video(
        "glass_tabbar",
        vec2(1560.0, 1000.0),
        TABBAR_OPTIONS,
        albums_page,
        &[tabbar_float, tabbar_marker],
        3.4,
        0.55,
    );
}

// ---------- board 4: the lens ----------

const LENS_OPTIONS: &[(&str, &str)] = &[
    (
        "A  Clear",
        "The demo's lens: clear glass, all rim; it bends and magnifies toward its edge.",
    ),
    (
        "B  Magnifier",
        "A flat top that magnifies 1.6 times, ringed by a thin bending rim.",
    ),
    (
        "C  Droplet",
        "Clear glass that stretches the way it is dragged and wobbles when it stops.",
    ),
    (
        "D  Bubble",
        "A thin rim that bends little and parts the colours, like a soap bubble.",
    ),
];

/// Where the lens is along its way (0 the start, 1 the end) at `t`, and how fast it moves.
fn lens_way(t: f32) -> (f32, f32) {
    let place = |t: f32| {
        // Out on an easy curve, a rest, and back.
        let out = smoothstep(0.3, 1.6, t);
        let back = smoothstep(2.1, 3.2, t);
        out - back
    };
    let dt = 1.0 / 240.0;
    (place(t), (place(t + dt) - place(t - dt)) / (2.0 * dt))
}

fn lens_float(
    ui: &mut Ui,
    _look: &Look,
    option: usize,
    area: Rect,
    rtl: bool,
    g: &mut Glass,
    t: f32,
) {
    let (k, v) = lens_way(t);
    let r = 50.0;
    let from = pos2(at_start(area, rtl, 20.0 + r), area.top() + 66.0 + 50.0);
    let to = pos2(at_start(area, !rtl, 20.0 + r), area.top() + 66.0 + 160.0);
    let at = from + (to - from) * k;
    let clear = GlassLook {
        blur: 0.0,
        bend: 46.0,
        rim: 42.0,
        adapt: 0.0,
        shadow: 0.45,
        saturation: 1.1,
        tint: Color32::WHITE,
        tint_amount: 0.03,
        disperse: 0.10,
        rim_light: 1.1,
        grain_in: 0.0,
        zoom: 1.0,
    };
    let disc = Rect::from_center_size(at, vec2(2.0 * r, 2.0 * r));
    match option {
        0 => g.pane(ui, disc, r, false, clear),
        1 => g.pane(
            ui,
            disc,
            r,
            false,
            GlassLook {
                bend: 18.0,
                rim: 12.0,
                zoom: 1.6,
                ..clear
            },
        ),
        2 => {
            // Stretched along the way it moves; after it stops, a wobble that dies away.
            let speed = v * (to - from).length();
            let stretch = (speed.abs() / 900.0).min(0.28);
            let stop = if t < 2.1 { t - 1.6 } else { t - 3.2 };
            let wobble = if 0.0 < stop {
                0.10 * (-5.0 * stop).exp() * (20.0 * stop).sin()
            } else {
                0.0
            };
            let along = (to - from).normalized();
            let s = stretch + wobble;
            // Only sideways and up-down shapes are drawn: lean the stretch onto the larger part of the way.
            let (sx, sy) = if along.x.abs() >= along.y.abs() {
                (1.0 + s, 1.0 - 0.6 * s)
            } else {
                (1.0 - 0.6 * s, 1.0 + s)
            };
            let drop = Rect::from_center_size(at, vec2(2.0 * r * sx, 2.0 * r * sy));
            g.pane(ui, drop, r, false, clear);
        }
        _ => g.pane(
            ui,
            disc,
            r,
            false,
            GlassLook {
                bend: 10.0,
                rim: 10.0,
                disperse: 0.55,
                rim_light: 1.5,
                tint_amount: 0.0,
                ..clear
            },
        ),
    }
}

#[test]
#[ignore = "writes the option board for Sagi"]
fn glass_lens_options() {
    glass_video(
        "glass_lens",
        vec2(1560.0, 1000.0),
        LENS_OPTIONS,
        albums_page,
        &[lens_float],
        3.5,
        1.0,
    );
}

// ---------- gradients and grain: the material under the glass ----------

/// A gradient as `glass.wgsl` draws it: which kind (0 mesh, 1 linear, 2 aurora, 3 halo), its
/// scheme, its grain (the demo's 0 to 1), and the moment of its slow drift.
#[derive(Clone, Copy)]
struct Material {
    kind: f32,
    scheme: photophore::palette::Scheme,
    grain: f32,
    time: f32,
}

/// The material over the whole screen, grain and all, as a picture.
fn render_material(size: Vec2, mode: Mode, m: Material) -> Picture {
    let state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let gpu = gpu::Gpu::new(&state.device, state.target_format);
    state.renderer.write().callback_resources.insert(gpu);
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(state);
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            photophore::install(ui.ctx(), Theme::default().mode(mode));
            let look = photophore::look(ui);
            let dark = 0.5 < look.night;
            let mut globals = [0.0_f32; 28];
            globals[3] = m.time;
            globals[4] = m.kind;
            globals[5] = m.grain * 0.11;
            globals[6] = look.night;
            globals[7] = 0.0;
            for (i, stop) in m.scheme.stops(dark).iter().enumerate() {
                globals[8 + i * 4..8 + i * 4 + 3].copy_from_slice(stop);
            }
            globals[24] = m.kind;
            ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                ui.ctx().content_rect(),
                gpu::Backdrop {
                    source: gpu::Source::Gradient,
                    globals,
                },
            ));
        });
    harness.run_steps(1);
    let image = harness.render().expect("render material");
    let size = [image.width(), image.height()];
    Picture {
        pixels: Arc::new(image.into_raw()),
        size,
    }
}

fn no_page(_: &mut Ui, _: &Look, _: usize, _: Rect, _: bool) {}

/// A board whose cells are materials (one per option), with floating things in glass over them.
fn material_board(
    name: &str,
    size: Vec2,
    options: &'static [(&'static str, &'static str)],
    material: fn(usize) -> Material,
    float: Float,
) {
    let dir = options_dir();
    for (mode, suffix) in [(Mode::Dark, "night"), (Mode::Light, "day")] {
        let mut board = render_pages(size, mode, options, no_page);
        let pixels = Arc::make_mut(&mut board.pixels);
        let w = board.size[0] as usize;
        // Cells, in pixels.
        let full = Rect::from_min_size(Pos2::ZERO, size);
        let cells = cells(full, options.len());
        for option in 0..options.len() {
            for cell in cells.iter().filter(|c| c.option == option) {
                // The whole gradient in the cell: drawn at the cell's own size.
                let r = cell.area;
                let (x0, y0) = (
                    (r.left() * 2.0).round() as usize,
                    (r.top() * 2.0).round() as usize,
                );
                let m = render_material(r.size(), mode, material(option));
                let (mw, mh) = (m.size[0] as usize, m.size[1] as usize);
                for y in 0..mh {
                    let to = ((y0 + y) * w + x0) * 4..((y0 + y) * w + x0 + mw) * 4;
                    pixels[to].copy_from_slice(&m.pixels[y * mw * 4..(y + 1) * mw * 4]);
                }
            }
        }
        let path = dir.join(format!("{name}_{suffix}.png"));
        render_glass(size, mode, options.len(), board, 0.0, float, &path);
    }
}

/// What floats over a material: a toolbar and a card of settings, in the picked glass.
fn material_float(ui: &mut Ui, look: &Look, _option: usize, area: Rect, rtl: bool, g: &mut Glass) {
    let glass = finish_look(look, 0);
    let ink = look.tokens.text;
    toolbar(ui, look, rtl, area, g, glass, 0.0);
    // A card of settings in the middle.
    let card = Rect::from_min_size(
        pos2(area.left() + 8.0, area.top() + 72.0),
        vec2(area.width() - 16.0, 150.0),
    );
    g.pane(ui, card, 22.0, true, glass);
    let rows: [(&str, &str, &str); 3] = [
        ("sun", "Brightness", "בהירות"),
        ("drop", "Colour", "צבע"),
        ("volume", "Volume", "עוצמה"),
    ];
    for (i, (name, en, he)) in rows.iter().enumerate() {
        let y = card.top() + 30.0 + i as f32 * 45.0;
        icon(ui, name, pos2(at_start(card, rtl, 26.0), y), 18.0, ink);
        let (x0, x1) = span(card, rtl, 46.0, 100.0);
        start_text(
            ui,
            x0,
            x1,
            y,
            rtl,
            if rtl { he } else { en },
            TextStyle::Body,
            ink,
        );
        // A bar track with a fill from the reading side.
        let (t0, t1) = span(card, rtl, 150.0, card.width() - 150.0 - 20.0);
        let track = Rect::from_min_max(pos2(t0, y - 3.0), pos2(t1, y + 3.0));
        ui.painter()
            .rect_filled(track, 3.0, ink.gamma_multiply(0.18));
        let k = [0.62, 0.35, 0.8][i];
        let fill = if rtl {
            Rect::from_min_max(
                pos2(track.right() - track.width() * k, track.top()),
                track.max,
            )
        } else {
            Rect::from_min_max(
                track.min,
                pos2(track.left() + track.width() * k, track.bottom()),
            )
        };
        ui.painter().rect_filled(fill, 3.0, accent_ink(look));
    }
    toast(ui, look, rtl, area, g, glass);
}

// ---------- board 5: gradients ----------

const GRADIENT_OPTIONS: &[(&str, &str)] = &[
    (
        "A  Mesh",
        "Four colours, each pulling on what is near it; they drift slowly.",
    ),
    (
        "B  Linear",
        "Across a slowly turning diagonal, with a slight wave in it.",
    ),
    (
        "C  Aurora",
        "Bands of light that sway over the deep colour.",
    ),
    ("D  Halo", "Rings of colour around a point that wanders."),
];

fn gradient_material(option: usize) -> Material {
    Material {
        kind: option as f32,
        scheme: photophore::palette::Scheme::BLUE,
        grain: 0.5,
        time: 20.0,
    }
}

#[test]
#[ignore = "writes the option board for Sagi"]
fn gradient_options() {
    material_board(
        "gradient",
        vec2(1560.0, 1000.0),
        GRADIENT_OPTIONS,
        gradient_material,
        material_float,
    );
}

// ---------- board 6: grain ----------

const GRAIN_OPTIONS: &[(&str, &str)] = &[
    ("A  None", "A clean gradient, no grain."),
    ("B  Fine", "A faint grain, seen up close."),
    (
        "C  Medium",
        "The demo's grain: felt on the whole screen, strongest in the mid tones.",
    ),
    ("D  Strong", "A grain like film, plain at any distance."),
];

fn grain_material(option: usize) -> Material {
    Material {
        kind: 0.0,
        scheme: photophore::palette::Scheme::BLUE,
        grain: [0.0, 0.25, 0.5, 0.9][option],
        time: 20.0,
    }
}

#[test]
#[ignore = "writes the option board for Sagi"]
fn grain_options() {
    material_board(
        "grain",
        vec2(1560.0, 1000.0),
        GRAIN_OPTIONS,
        grain_material,
        material_float,
    );
}

// ---------- board 7: the ready materials ----------

const HEBREW_NAMES: [&str; 12] = [
    "כחול",
    "סגול",
    "לילך",
    "ורוד",
    "ורד",
    "אדום",
    "צהוב",
    "בננה",
    "ירוק",
    "מנטה",
    "שמיים",
    "מונו",
];

/// The twelve cells of the materials board, six across and two down.
fn grid12(full: Rect) -> Vec<Rect> {
    let (cols, rows) = (6, 2);
    let gap = 16.0;
    let top = full.top() + 72.0;
    let w = (full.width() - 48.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let h = (full.bottom() - 20.0 - top - gap * (rows as f32 - 1.0)) / rows as f32;
    (0..12)
        .map(|i| {
            let (r, c) = (i / cols, i % cols);
            Rect::from_min_size(
                pos2(
                    full.left() + 24.0 + c as f32 * (w + gap),
                    top + r as f32 * (h + gap),
                ),
                vec2(w, h),
            )
        })
        .collect()
}

#[test]
#[ignore = "writes the option board for Sagi"]
fn materials_options() {
    let size = vec2(1560.0, 900.0);
    let dir = options_dir();
    for (mode, suffix) in [(Mode::Dark, "night"), (Mode::Light, "day")] {
        // The board's words and page.
        let mut harness = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(2.0)
            .with_accessibility_check(false)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                let t = look.tokens;
                let full = ui.max_rect();
                ui.painter().rect_filled(full, 0.0, t.bg);
                text(
                    ui,
                    pos2(full.left() + 24.0, full.top() + 20.0),
                    Align2::LEFT_TOP,
                    "Ready materials: Mesh with Fine grain, one for each colour set, under Regular glass",
                    TextStyle::Heading,
                    t.text,
                );
                text(
                    ui,
                    pos2(full.right() - 24.0, full.top() + 48.0),
                    Align2::RIGHT_TOP,
                    "חומרים מוכנים: רשת עם גרעיניות עדינה, אחד לכל ערכת צבעים",
                    TextStyle::Caption,
                    t.muted,
                );
            });
        harness.run_steps(2);
        let image = harness.render().expect("render words");
        let size_px = [image.width(), image.height()];
        let mut pixels = image.into_raw();
        let w = size_px[0] as usize;
        let full = Rect::from_min_size(Pos2::ZERO, size);
        for (i, r) in grid12(full).into_iter().enumerate() {
            let m = render_material(
                r.size(),
                mode,
                Material {
                    kind: 0.0,
                    scheme: photophore::palette::Scheme::ALL[i].1,
                    grain: 0.25,
                    time: 20.0 + 7.0 * i as f32,
                },
            );
            let (x0, y0) = (
                (r.left() * 2.0).round() as usize,
                (r.top() * 2.0).round() as usize,
            );
            let (mw, mh) = (m.size[0] as usize, m.size[1] as usize);
            for y in 0..mh {
                let to = ((y0 + y) * w + x0) * 4..((y0 + y) * w + x0 + mw) * 4;
                pixels[to].copy_from_slice(&m.pixels[y * mw * 4..(y + 1) * mw * 4]);
            }
        }
        let under = Picture {
            pixels: Arc::new(pixels),
            size: size_px,
        };
        // Glass over each: a card with its names and a row of controls.
        let state = egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        let gpu = gpu::Gpu::new(&state.device, state.target_format);
        state.renderer.write().callback_resources.insert(gpu);
        let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(state);
        let mut harness = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(2.0)
            .with_accessibility_check(false)
            .renderer(renderer)
            .build_ui(move |ui| {
                let theme = Theme::default().mode(mode);
                photophore::install(ui.ctx(), theme);
                let mut globals = [0.0_f32; 28];
                globals[6] = photophore::look(ui).night;
                ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                    ui.ctx().content_rect(),
                    gpu::Backdrop {
                        source: gpu::Source::Picture {
                            pixels: under.pixels.clone(),
                            size: under.size,
                        },
                        globals,
                    },
                ));
                let mut g = Glass::new(ui);
                for (i, r) in grid12(ui.max_rect()).into_iter().enumerate() {
                    let mut look = photophore::look(ui);
                    look.tokens = photophore::palette::Scheme::ALL[i]
                        .1
                        .tokens(0.5 < look.night);
                    let glass = finish_look(&look, 0);
                    let ink = look.tokens.text;
                    let card =
                        Rect::from_min_size(r.min + vec2(12.0, 12.0), vec2(r.width() - 24.0, 92.0));
                    g.pane(ui, card, 18.0, true, glass);
                    text(
                        ui,
                        card.min + vec2(14.0, 14.0),
                        Align2::LEFT_TOP,
                        photophore::palette::Scheme::ALL[i].0,
                        TextStyle::Heading,
                        ink,
                    );
                    text(
                        ui,
                        pos2(card.right() - 14.0, card.top() + 18.0),
                        Align2::RIGHT_TOP,
                        HEBREW_NAMES[i],
                        TextStyle::Label,
                        ink,
                    );
                    // A small switch row: the accent on glass.
                    let pill = Rect::from_min_size(
                        card.min + vec2(14.0, 52.0),
                        vec2(card.width() - 28.0, 26.0),
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(pill.min + vec2(0.0, 10.0), vec2(pill.width(), 6.0)),
                        3.0,
                        ink.gamma_multiply(0.18),
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            pill.min + vec2(0.0, 10.0),
                            vec2(pill.width() * 0.6, 6.0),
                        ),
                        3.0,
                        look.tokens.accent,
                    );
                    ui.painter().circle_filled(
                        pill.min + vec2(pill.width() * 0.6, 13.0),
                        9.0,
                        Color32::WHITE,
                    );
                    // A tab bar at the bottom.
                    let bar = Rect::from_center_size(
                        pos2(r.center().x, r.bottom() - 34.0),
                        vec2(r.width() - 24.0, 48.0),
                    );
                    g.pane(ui, bar, 24.0, false, glass);
                    for (k, name) in ["image", "map", "users", "search"].iter().enumerate() {
                        let c = pos2(
                            bar.left() + (k as f32 + 0.5) * bar.width() / 4.0,
                            bar.center().y,
                        );
                        let colour = if k == 0 {
                            accent_ink(&look)
                        } else {
                            ink.gamma_multiply(0.75)
                        };
                        icon(ui, name, c, 20.0, colour);
                    }
                }
            });
        harness.run_steps(2);
        harness
            .render()
            .expect("render materials")
            .save(dir.join(format!("materials_{suffix}.png")))
            .expect("save");
    }
}
