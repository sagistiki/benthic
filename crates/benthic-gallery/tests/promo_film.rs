//! The promo: 40 seconds at 1920×1080 and 60 fps, drawn by the kit itself (real components,
//! glass on the GPU) and cut on a 144 BPM grid (a beat is exactly 25 frames, a bar 100), for
//! Sagi's edit of his drill track. Shot list (design-decisions row 71, spec "The promo"):
//! A opens, the words, B the wall (with the blob avatars and the Studio bento), C glass,
//! E night/day, D code to UI, the end card.
//!
//! `cargo test -p benthic-gallery --test promo_film -- --ignored`. Each shot is recorded on its
//! own into `promo/film/parts/`, then joined into `promo/film/benthic-promo.mp4`, beside the
//! click track `click-144.wav` and `shots.md`. `SHOT=<key>` records one shot alone (for looking
//! at its frames) and joins nothing.

mod film;

use std::path::{Path, PathBuf};
use std::process::Command;

use benthic::Preset;
use benthic::data::{BarChart, Column as TableColumn, LineChart, Stat, Table};
use benthic::feedback::{Loader, Progress};
use benthic::glass::{Lens, Material, TabBar};
use benthic::icon::Icon;
use benthic::navigation::{Breadcrumbs, ToolButton, Toolbar, ToolbarLook};
use benthic::palette::mix;
use benthic::people::{Avatar, AvatarGroup};
use benthic::surface::{Role, floating, surface};
use benthic::text::{SearchField, Text, TextStyle};
use benthic::widgets::{
    Badge, Button, Checkbox, Chip, Radio, Segmented, Slider, Swatches, Toggle, Tone,
};
use benthic_gallery::bento::studio_bento;
use egui::{Align2, Color32, FontFamily, FontId, Pos2, Rect, Ui, UiBuilder, Vec2, pos2, vec2};

const W: f32 = 1920.0;
const H: f32 = 1080.0;
const FPS: u32 = 60;
/// 144 beats a minute at 60 frames a second: 25 frames a beat.
const BEAT_FRAMES: u32 = 25;
const BEAT: f64 = 60.0 / 144.0;

/// The shots in order: key, what it is, first beat, length in beats. 96 beats = 40 s.
const SHOTS: [(&str, &str, u32, u32); 7] = [
    (
        "a",
        "A: \"Soft.\" lands, the glass card slides in, its controls move on the beat",
        0,
        12,
    ),
    (
        "words",
        "A: the words, one a bar: \"1013 icons.\", \"67 components.\"",
        12,
        8,
    ),
    (
        "wall",
        "B: the wall sweeps, cards light on the beat, the look changes each bar; the blob avatars; the Studio bento changing looks",
        20,
        28,
    ),
    (
        "glass",
        "C: \"Glass.\": the lens over the word, the tab bar bending",
        48,
        14,
    ),
    (
        "flip",
        "E: \"Night. Day.\": the diagonal wipe, then the colour sets flipping",
        62,
        12,
    ),
    (
        "code",
        "D: \"Three lines. Real UI.\": the code types itself, the interface appears",
        74,
        14,
    ),
    (
        "end",
        "End: the Glass bubbles, \"Benthic · a design system for Rust\", the command, the link",
        88,
        8,
    ),
];

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../promo/film")
}

// ----- time -----

/// Beats since the shot began.
fn beats(t: f64) -> f64 {
    t / BEAT
}

fn clamp01(x: f64) -> f32 {
    x.clamp(0.0, 1.0) as f32
}

/// Eases out (fast, then settling) over 0..1.
fn ease(x: f64) -> f32 {
    let x = clamp01(x);
    1.0 - (1.0 - x).powi(3)
}

fn ease_in_out(x: f64) -> f32 {
    let x = clamp01(x);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

/// Eases out past the end and back: the kit's bouncy landing.
fn back(x: f64) -> f32 {
    let x = clamp01(x);
    let (c1, c3) = (1.70158, 2.70158);
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}

/// A value that steps to `targets[n]` on beat n, gliding over the first half of the beat.
fn on_beats(b: f64, targets: &[f32]) -> f32 {
    let n = b.floor().max(0.0) as usize;
    let to = targets[n % targets.len()];
    let from = targets[(n + targets.len() - 1) % targets.len()];
    if b < 0.0 {
        return targets[0];
    }
    from + (to - from) * ease(b.fract() * 2.0)
}

// ----- drawing -----

fn look_of(code: &str) -> Preset {
    Preset::from_code(code).expect("a preset code")
}

/// Installs `preset` and paints the page.
fn page(ui: &mut Ui, preset: &Preset) {
    benthic::install(ui.ctx(), preset.theme);
    let full = Rect::from_min_size(Pos2::ZERO, vec2(W, H));
    ui.painter()
        .rect_filled(full, 0.0, benthic::look(ui).tokens.bg);
}

/// The Mesh drifting under a dark veil, for the glass shots.
fn deep(ui: &mut Ui, veil: u8) {
    let full = Rect::from_min_size(Pos2::ZERO, vec2(W, H));
    Material::of_theme(ui.ctx()).paint(ui, full);
    ui.painter()
        .rect_filled(full, 0.0, Color32::from_black_alpha(veil));
}

fn light(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("benthic-400".into()))
}

// ----- the promo's type -----
//
// The kit's Manrope is a variable font (200 to 800); the promo adds its extremes as families of
// its own: a heavy 800 for the big words and hairlines (200, 300) for the lines under them.

static MANROPE: &[u8] = include_bytes!("../../benthic/assets/fonts/Manrope.ttf");
const PROMO_WEIGHTS: [u16; 3] = [200, 300, 800];

/// Which treatment of the type: 1 Heavy and hairline, 2 Editorial (Sagi's pick, 8.12),
/// 2 Editorial, 3 Weight contrast.
static TYPE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);

fn treatment() -> u8 {
    TYPE.load(std::sync::atomic::Ordering::Relaxed)
}

fn weight(w: u16) -> FontFamily {
    FontFamily::Name(format!("promo-{w}").into())
}

/// Adds the promo's weights once; true when they can be drawn (they arrive a pass later).
fn promo_fonts(ctx: &egui::Context) -> bool {
    let ready = ctx.fonts(|f| f.definitions().families.contains_key(&weight(800)));
    if ready {
        return true;
    }
    let asked = egui::Id::unique("promo-fonts-asked");
    if ctx.data(|d| d.get_temp::<bool>(asked)).is_none() {
        ctx.data_mut(|d| d.insert_temp(asked, true));
        for w in PROMO_WEIGHTS {
            let tweak = egui::FontTweak {
                coords: egui::epaint::text::VariationCoords::new([(b"wght", f32::from(w))]),
                ..Default::default()
            };
            ctx.add_font(egui::FontInsert {
                name: format!("promo-Manrope-{w}"),
                data: egui::FontData::from_static(MANROPE).tweak(tweak),
                families: vec![egui::InsertFontFamily {
                    family: weight(w),
                    priority: egui::FontPriority::Lowest,
                }],
            });
        }
    }
    false
}

/// Pieces of one line, each in its own weight, colour and tracking (in ems).
fn paint_runs(ui: &Ui, pos: Pos2, anchor: Align2, runs: &[(String, u16, f32, Color32, f32)]) {
    if !promo_fonts(ui.ctx()) {
        return;
    }
    let mut job = egui::text::LayoutJob::default();
    for (text, w, size, colour, track) in runs {
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: FontId::new(*size, weight(*w)),
                color: *colour,
                extra_letter_spacing: track * size,
                ..Default::default()
            },
        );
    }
    let galley = ui.painter().layout_job(job);
    let rect = anchor.anchor_size(pos, galley.size());
    ui.painter().galley(rect.min, galley, Color32::WHITE);
}

/// A big word landing at beat `at`: it grows in from a little larger and fades up.
fn land(
    ui: &Ui,
    b: f64,
    at: f64,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    colour: Color32,
) {
    if b < at {
        return;
    }
    let k = ease((b - at) * 2.5);
    let size = size * (1.12 - 0.12 * k);
    let c = colour.gamma_multiply(k);
    let accent = benthic::look(ui).tokens.accent;
    let runs: Vec<(String, u16, f32, Color32, f32)> = match treatment() {
        // Heavy, tight.
        1 => vec![(text.to_owned(), 800, size, c, -0.045)],
        // Heavy, tight, the full stops in the accent; a hairline index above.
        2 => {
            let mut runs = Vec::new();
            for piece in text.split_inclusive('.') {
                match piece.strip_suffix('.') {
                    Some(word) => {
                        runs.push((word.to_owned(), 800, size, c, -0.045));
                        runs.push((
                            ".".to_owned(),
                            800,
                            size,
                            mix(accent, Color32::WHITE, 0.25).gamma_multiply(k),
                            -0.045,
                        ));
                    }
                    None => runs.push((piece.to_owned(), 800, size, c, -0.045)),
                }
            }
            runs
        }
        // The first word heavy, the rest a hairline at the same size.
        _ => match text.split_once(' ') {
            Some((first, rest)) => vec![
                (first.to_owned(), 800, size, c, -0.045),
                (format!(" {rest}"), 200, size, c, -0.02),
            ],
            None => vec![(text.to_owned(), 800, size, c, -0.045)],
        },
    };
    paint_runs(ui, pos, anchor, &runs);
    if treatment() == 2 {
        // A hairline rule and a small spaced index over the word, like a magazine's kicker.
        let lead = size * 0.62;
        let left = match anchor.x() {
            egui::Align::Min => pos.x,
            egui::Align::Center => pos.x - 40.0,
            egui::Align::Max => pos.x - 80.0,
        };
        let y = pos.y - lead;
        ui.painter().line_segment(
            [pos2(left, y), pos2(left + 36.0 * k, y)],
            egui::Stroke::new(1.5, mix(accent, Color32::WHITE, 0.25).gamma_multiply(k)),
        );
        paint_runs(
            ui,
            pos2(left + 50.0, y),
            Align2::LEFT_CENTER,
            &[(
                "BENTHIC".to_owned(),
                300,
                15.0,
                colour.gamma_multiply(0.7 * k),
                0.32,
            )],
        );
    }
}

/// A quiet line fading up at beat `at`.
fn line(
    ui: &Ui,
    b: f64,
    at: f64,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    colour: Color32,
) {
    if b < at {
        return;
    }
    let k = ease((b - at) * 2.0);
    let pos = pos + vec2(0.0, 14.0 * (1.0 - k));
    let c = colour.gamma_multiply(k);
    let runs = match treatment() {
        // Hairline capitals, widely spaced.
        1 => vec![(text.to_uppercase(), 200, size * 0.72, c, 0.22)],
        // A light line in sentence case, a touch open.
        2 => vec![(text.to_owned(), 300, size, c, 0.01)],
        // A hairline, a little larger.
        _ => vec![(text.to_owned(), 200, size * 1.08, c, 0.0)],
    };
    paint_runs(ui, pos, anchor, &runs);
}

/// A child Ui in `rect`, top-down, with the kit's spacing.
fn place(ui: &mut Ui, salt: &str, rect: Rect, gap: f32, inner: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.spacing_mut().item_spacing = vec2(gap, gap);
    inner(&mut child);
}

fn palette() -> Vec<Color32> {
    [
        0x3e7da0, 0x8e7dbe, 0xe4c1f9, 0xd88c9a, 0xee6055, 0xffd97d, 0x60d394, 0xa9def9,
    ]
    .iter()
    .map(|c: &u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8))
    .collect()
}

/// The preferences card: real controls, each moving on the beat.
fn preferences(ui: &mut Ui, b: f64, width: f32) {
    let step = b.floor().max(0.0) as i64;
    let mut save = (step / 4) % 2 == 0;
    let mut notify = ((step + 2) / 4) % 2 == 1;
    let mut quality = on_beats(b, &[0.35, 0.62, 0.48, 0.8, 0.55, 0.9, 0.42, 0.7]);
    let mut level = ((step / 2) % 3) as u8;
    let mut colour = ((step / 4) % 6) as usize;
    let colours = palette();
    ui.add(Text::new("Preferences").style(TextStyle::Heading));
    ui.add(Toggle::new(&mut save).label("Save on its own"));
    ui.add(Toggle::new(&mut notify).label("Notifications"));
    ui.add(
        Slider::new(&mut quality, 0.0..=1.0)
            .length(width)
            .label("Quality"),
    );
    ui.add(
        Segmented::new(&mut level)
            .width(width)
            .item(0, "Draft")
            .item(1, "Balanced")
            .item(2, "Best"),
    );
    ui.add(Swatches::new(&mut colour, &colours));
    ui.horizontal(|ui| {
        ui.add(Button::new("Publish").icon("check"));
        ui.add(Button::secondary("Preview"));
        ui.add(Badge::new("Synced").tone(Tone::Good));
    });
}

fn toolbar(ui: &mut Ui, b: f64) {
    let k = ease((b - 2.0) * 1.5);
    if k <= 0.0 {
        return;
    }
    let bar = Rect::from_center_size(pos2(W / 2.0, 70.0 - 30.0 * (1.0 - k)), vec2(292.0, 52.0));
    let chosen = ((b.max(0.0) as usize) / 2) % 4;
    let tools = [
        ("cursor", "Select"),
        ("text", "Text"),
        ("shapes", "Shapes"),
        ("bezier", "Curve"),
        ("eyedropper", "Pick"),
        ("ruler", "Measure"),
    ];
    let mut t = Toolbar::new().look(ToolbarLook::Floating).height(52.0);
    for (i, (icon, name)) in tools.iter().enumerate() {
        t = t.add(ToolButton::new(icon, name).chosen(i == chosen));
    }
    t.show(ui, bar);
}

// ----- A -----

fn shot_a(ui: &mut Ui, t: f64) {
    let preset = look_of("blue-night-soft-soft-snappy-glass");
    page(ui, &preset);
    deep(ui, 150);
    let b = beats(t);
    let look = benthic::look(ui);
    let tk = look.tokens;
    toolbar(ui, b);
    land(
        ui,
        b,
        1.0,
        pos2(150.0, 470.0),
        Align2::LEFT_CENTER,
        "Soft.",
        260.0,
        tk.text,
    );
    line(
        ui,
        b,
        3.0,
        pos2(160.0, 640.0),
        Align2::LEFT_CENTER,
        "A design system for Rust",
        34.0,
        mix(tk.text, tk.muted, 0.35),
    );
    // The glass card slides in from the right on beats 2 to 3.
    let k = ease((b - 2.0) / 1.5);
    if k > 0.0 {
        let x = W + 40.0 + (1180.0 - W - 40.0) * k;
        let card = Rect::from_min_size(pos2(x, 290.0), vec2(560.0, 430.0));
        floating(ui, &look, card, 28.0, Role::Surface, 0.6);
        place(ui, "a-card", card.shrink(36.0), 22.0, |ui| {
            preferences(ui, b, 488.0)
        });
    }
}

// ----- the words -----

fn shot_words(ui: &mut Ui, t: f64) {
    let preset = look_of("blue-night-soft-soft-snappy-glass");
    page(ui, &preset);
    deep(ui, 150);
    let b = beats(t);
    let look = benthic::look(ui);
    let tk = look.tokens;
    toolbar(ui, b + 12.0);
    let icons = benthic::icon::names().count();
    let (word, at) = if b < 4.0 {
        (format!("{icons} icons."), 0.0)
    } else {
        ("67 components.".to_owned(), 4.0)
    };
    land(
        ui,
        b,
        at,
        pos2(150.0, 500.0),
        Align2::LEFT_CENTER,
        &word,
        120.0,
        tk.text,
    );
    let card = Rect::from_min_size(pos2(1180.0, 290.0), vec2(560.0, 430.0));
    floating(ui, &look, card, 28.0, Role::Surface, 0.6);
    let inner = card.shrink(36.0);
    if b < 4.0 {
        // A page of icons every beat, from all over the set.
        let names: Vec<&str> = benthic::icon::names().collect();
        let page = b.floor().max(0.0) as usize;
        let (cols, rows) = (7, 6);
        for i in 0..cols * rows {
            let n = names[(page * 211 + i * 23) % names.len()];
            let c = pos2(
                inner.left() + 34.0 + (i % cols) as f32 * 70.0,
                inner.top() + 36.0 + (i / cols) as f32 * 72.0,
            );
            Icon::new(n).paint(ui, Rect::from_center_size(c, Vec2::splat(34.0)), tk.text);
        }
    } else {
        // A different handful of components every beat.
        let k = b.floor() as i64 - 4;
        let team: Vec<Avatar> = ["Noa Levi", "Dan Mor", "Lia Ben", "Omer Tal", "Yael Gal"]
            .iter()
            .map(|n| Avatar::blob_of(n).size(44.0))
            .collect();
        place(ui, &format!("words-{k}"), inner, 20.0, |ui| match k {
            0 => preferences(ui, b, 488.0),
            1 => {
                ui.add(Text::new("Spring campaign").style(TextStyle::Heading));
                ui.add(AvatarGroup::new(&team).most(5));
                ui.add(
                    Progress::fill(0.72)
                        .label("Landing page")
                        .detail("72% done"),
                );
                ui.horizontal(|ui| {
                    ui.add(Badge::new("Synced").tone(Tone::Good));
                    ui.add(Badge::new("Draft"));
                    ui.add(Badge::new("Beta").tone(Tone::Accent));
                });
                ui.add(Loader::new().size(26.0));
            }
            2 => {
                ui.add(
                    BarChart::new(&[10.0, 14.0, 12.0, 18.0, 23.0, 16.0, 9.0])
                        .labels(&["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"])
                        .title("Activity this week")
                        .card(false),
                );
            }
            _ => {
                let mut q = String::from("Friday");
                ui.add(SearchField::new(&mut q).hint("Search"));
                let (mut a, mut v) = (true, 1_u8);
                ui.add(Checkbox::new(&mut a).label("Remember me"));
                ui.add(Radio::new(&mut v, 1, "Grid"));
                ui.add(Radio::new(&mut v, 2, "List"));
                ui.horizontal(|ui| {
                    let _ = Chip::new("Design").removable(true).show(ui);
                    let _ = Chip::new("Personal").show(ui);
                });
            }
        });
    }
}

// ----- B: the wall, the blobs, the bento -----

type Card = (&'static str, Box<dyn Fn(&mut Ui, f64)>);

fn wall_cards() -> Vec<Card> {
    let colours = palette();
    vec![
        (
            "Toggle",
            Box::new(|ui: &mut Ui, b: f64| {
                let mut a = (b as i64 / 2) % 2 == 0;
                let mut c = (b as i64 / 3) % 2 == 1;
                ui.add(Toggle::new(&mut a).label("Wi-Fi"));
                ui.add(Toggle::new(&mut c).label("Bluetooth"));
            }),
        ),
        (
            "Slider",
            Box::new(|ui: &mut Ui, b: f64| {
                let mut v = on_beats(b, &[0.3, 0.7, 0.5, 0.9]);
                ui.add(Slider::new(&mut v, 0.0..=1.0).length(250.0).label("Volume"));
            }),
        ),
        (
            "Segmented",
            Box::new(|ui: &mut Ui, b: f64| {
                let mut v = ((b as i64) % 3) as u8;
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
            Box::new(|ui: &mut Ui, _| {
                ui.add(Button::new("Save").icon("check"));
                ui.add(Button::secondary("Cancel"));
            }),
        ),
        (
            "Badges",
            Box::new(|ui: &mut Ui, _| {
                ui.horizontal(|ui| {
                    ui.add(Badge::new("Live").tone(Tone::Good));
                    ui.add(Badge::new("Draft"));
                    ui.add(Badge::new("Beta").tone(Tone::Accent));
                });
                ui.horizontal(|ui| {
                    let _ = Chip::new("Design").removable(true).show(ui);
                    let _ = Chip::new("Personal").show(ui);
                });
            }),
        ),
        (
            "Checkbox & radio",
            Box::new(|ui: &mut Ui, b: f64| {
                let (mut a, mut v) = ((b as i64) % 2 == 0, 1 + ((b as i64 / 2) % 2) as u8);
                ui.add(Checkbox::new(&mut a).label("Remember me"));
                ui.add(Radio::new(&mut v, 1, "Grid"));
                ui.add(Radio::new(&mut v, 2, "List"));
            }),
        ),
        (
            "Bar chart",
            Box::new(|ui: &mut Ui, b: f64| {
                ui.add(
                    BarChart::new(&[10.0, 14.0, 12.0, 18.0, 23.0, 16.0, 9.0])
                        .labels(&["M", "T", "W", "T", "F", "S", "S"])
                        .hot(Some((b as usize) % 7))
                        .card(false),
                );
            }),
        ),
        (
            "Swatches",
            Box::new(move |ui: &mut Ui, b: f64| {
                let mut c = (b as usize) % 6;
                ui.add(Swatches::new(&mut c, &colours[..6]));
            }),
        ),
        (
            "Avatars",
            Box::new(|ui: &mut Ui, _| {
                let team: Vec<Avatar> = ["Noa Levi", "Dan Mor", "Lia Ben", "Omer Tal", "Yael Gal"]
                    .iter()
                    .map(|n| Avatar::blob_of(n).size(36.0))
                    .collect();
                ui.add(AvatarGroup::new(&team).most(4));
                ui.add(Avatar::blob_of("Noa Levi").size(56.0));
            }),
        ),
        (
            "Progress",
            Box::new(|ui: &mut Ui, b: f64| {
                let p = 0.2 + 0.7 * ((b / 16.0) as f32).fract();
                ui.add(
                    Progress::fill(p)
                        .label("Uploading")
                        .detail(&format!("{}%", (p * 100.0) as i32)),
                );
                ui.add(Loader::new().size(22.0));
            }),
        ),
        (
            "Search",
            Box::new(|ui: &mut Ui, _| {
                let mut q = String::from("Friday");
                ui.add(SearchField::new(&mut q).hint("Search"));
            }),
        ),
        (
            "Number tile",
            Box::new(|ui: &mut Ui, _| {
                ui.add(
                    Stat::new("Visitors", "12,480")
                        .moved("+8%", Tone::Good)
                        .trend(&[30.0, 42.0, 38.0, 55.0, 50.0, 72.0, 86.0])
                        .card(false),
                );
            }),
        ),
        (
            "Icons",
            Box::new(|ui: &mut Ui, b: f64| {
                let look = benthic::look(ui);
                let names: Vec<&str> = benthic::icon::names().collect();
                let r = ui.max_rect();
                let start = (b as usize) * 24;
                for i in 0..24 {
                    let c = pos2(
                        r.left() + 14.0 + (i % 8) as f32 * 32.0,
                        r.top() + 14.0 + (i / 8) as f32 * 34.0,
                    );
                    Icon::new(names[(start + i * 7) % names.len()]).paint(
                        ui,
                        Rect::from_center_size(c, Vec2::splat(20.0)),
                        look.tokens.text,
                    );
                }
            }),
        ),
        (
            "Line chart",
            Box::new(|ui: &mut Ui, _| {
                ui.add(
                    LineChart::new()
                        .series(
                            "Visits",
                            &[20.0, 28.0, 24.0, 40.0, 46.0, 42.0, 60.0, 56.0, 70.0],
                        )
                        .series(
                            "Signups",
                            &[50.0, 44.0, 52.0, 48.0, 36.0, 42.0, 30.0, 38.0, 34.0],
                        )
                        .card(false),
                );
            }),
        ),
        (
            "Breadcrumbs",
            Box::new(|ui: &mut Ui, _| {
                let _ = Breadcrumbs::new(&["Projects", "Spring campaign", "Landing page"]).show(ui);
                ui.add(Button::new("Publish"));
            }),
        ),
        (
            "Table",
            Box::new(|ui: &mut Ui, b: f64| {
                let mut chosen = vec![(b as usize) % 3];
                Table::new("wall-table", 3)
                    .column(TableColumn::text("Task").grow())
                    .column(TableColumn::number("Hours").width(50.0))
                    .chosen(&mut chosen)
                    .show(ui, |cell| {
                        let rows = [
                            ("Write the brief", "3"),
                            ("Review designs", "5"),
                            ("Plan the launch", "2"),
                        ];
                        if cell.column == 0 {
                            cell.text(rows[cell.row].0)
                        } else {
                            cell.number(rows[cell.row].1)
                        }
                    });
            }),
        ),
    ]
}

/// One cell of the wall: a raised card with a component and its name under it.
fn cell(ui: &mut Ui, k: usize, rect: Rect, name: &str, lit: f32, inner: impl FnOnce(&mut Ui)) {
    let look = benthic::look(ui);
    let t = look.tokens;
    surface(ui, &look, rect, 22.0, Role::Surface, 0.3);
    if lit > 0.0 {
        let edge = mix(t.accent, Color32::WHITE, 0.3 * look.night).gamma_multiply(lit);
        ui.painter().add(egui::Shape::closed_line(
            benthic::shape::outline(rect.expand(6.0), 27.0, look.softness),
            egui::Stroke::new(3.0, edge),
        ));
    }
    ui.painter().text(
        pos2(rect.left() + 22.0, rect.bottom() - 24.0),
        Align2::LEFT_CENTER,
        name,
        light(14.0),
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

const WALL_LOOKS: [&str; 4] = [
    "blue-night-soft-soft-snappy",
    "purple-night-satin-softer-bouncy",
    "mint-night-clay-round-snappy",
    "rose-day-soft-soft-snappy",
];

fn the_wall(ui: &mut Ui, b: f64, cards: &[Card]) {
    let preset = look_of(WALL_LOOKS[((b / 4.0) as usize).min(3)]);
    page(ui, &preset);
    let (cw, ch, gap) = (300.0, 220.0, 24.0);
    let (cols, rows) = (9, 6);
    // The camera sweeps from the top left across to the bottom right over the four bars.
    let k = ease_in_out(b / 16.0);
    let origin = pos2(-60.0, -40.0) + vec2(-1080.0, -420.0) * k;
    let at = |c: usize, r: usize| {
        Rect::from_min_size(
            origin + vec2(c as f32 * (cw + gap), r as f32 * (ch + gap)),
            vec2(cw, ch),
        )
    };
    // A card near the middle of the frame lights on each beat.
    let beat = b.floor().max(0.0) as usize;
    let aim = pos2(
        W / 2.0 + [-300.0, 200.0, -80.0, 340.0, 60.0, -220.0][beat % 6],
        H / 2.0 + [-120.0, 90.0, 140.0, -80.0, 0.0, 120.0][beat % 6],
    );
    let glow = 1.0 - ease(b.fract() * 1.2) * 0.6;
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(W, H));
    let mut k = 0;
    for r in 0..rows {
        for c in 0..cols {
            let rect = at(c, r);
            if rect.intersects(screen.expand(20.0)) {
                let (name, draw) = &cards[k % cards.len()];
                let lit = if rect.expand(gap / 2.0).contains(aim) {
                    glow
                } else {
                    0.0
                };
                cell(ui, k, rect, name, lit, |ui| draw(ui, b));
            }
            k += 1;
        }
    }
}

fn the_blobs(ui: &mut Ui, b: f64) {
    let preset = look_of("rose-day-soft-soft-snappy");
    page(ui, &preset);
    let tk = benthic::look(ui).tokens;
    land(
        ui,
        b,
        0.0,
        pos2(W / 2.0, 200.0),
        Align2::CENTER_CENTER,
        "Faces from names.",
        96.0,
        tk.text,
    );
    let names = [
        "Noa Levi", "Dan Mor", "Lia Ben", "Omer Tal", "Yael Gal", "Avi Ron",
    ];
    for (i, name) in names.iter().enumerate() {
        let at = 0.25 + i as f64 * 0.5;
        if b < at {
            continue;
        }
        let s = 220.0 * back((b - at) * 2.0);
        let centre = pos2(W / 2.0 + (i as f32 - 2.5) * 280.0, 560.0);
        ui.put(
            Rect::from_center_size(centre, Vec2::splat(s.max(1.0))),
            Avatar::blob_of(name).size(s.max(1.0)),
        );
        line(
            ui,
            b,
            at + 0.5,
            centre + vec2(0.0, 170.0),
            Align2::CENTER_CENTER,
            name,
            26.0,
            tk.muted,
        );
    }
}

const BENTO_LOOKS: [&str; 4] = [
    "blue-night-soft-soft-snappy",
    "pink-night-satin-round-bouncy",
    "green-day-soft-softer-snappy",
    "sky-night-clay-crisp-crisp",
];

fn the_bento(ui: &mut Ui, b: f64, t: f64) {
    let preset = look_of(BENTO_LOOKS[((b / 2.0) as usize).min(3)]);
    page(ui, &preset);
    let area = Rect::from_center_size(pos2(W / 2.0, H / 2.0), vec2(1440.0, 790.0));
    let mut inner = ui.new_child(UiBuilder::new().id_salt("bento").max_rect(area));
    studio_bento(&mut inner, &preset, t);
}

fn shot_wall(cards: &[Card], ui: &mut Ui, t: f64) {
    let b = beats(t);
    if b < 16.0 {
        the_wall(ui, b, cards);
    } else if b < 20.0 {
        the_blobs(ui, b - 16.0);
    } else {
        the_bento(ui, b - 20.0, t);
    }
}

// ----- C: glass -----

fn shot_glass(ui: &mut Ui, t: f64) {
    let preset = look_of("purple-night-soft-soft-snappy-glass");
    page(ui, &preset);
    deep(ui, 60);
    let b = beats(t);
    let look = benthic::look(ui);
    let tk = look.tokens;
    land(
        ui,
        b,
        0.0,
        pos2(W / 2.0, 330.0),
        Align2::CENTER_CENTER,
        "Glass.",
        220.0,
        tk.text,
    );
    line(
        ui,
        b,
        2.0,
        pos2(W / 2.0, 470.0),
        Align2::CENTER_CENTER,
        "Real lenses. Real light. In egui.",
        32.0,
        mix(tk.text, tk.muted, 0.3),
    );
    // Glass at three depths, drifting at three speeds.
    let drift = |depth: f32| {
        vec2(
            (t as f32 * 0.9).sin() * 14.0 * depth,
            (t as f32 * 0.7).cos() * 10.0 * depth,
        )
    };
    let far = Rect::from_min_size(pos2(170.0, 140.0), vec2(300.0, 180.0)).translate(drift(0.5));
    floating(ui, &look, far, 24.0, Role::Surface, 0.4);
    place(ui, "far", far.shrink(24.0), 12.0, |ui| {
        ui.add(
            Stat::new("Active users", "2,480")
                .moved("+12%", Tone::Good)
                .card(false),
        );
    });
    let mid = Rect::from_min_size(pos2(1420.0, 170.0), vec2(360.0, 230.0)).translate(drift(1.0));
    floating(ui, &look, mid, 26.0, Role::Surface, 0.5);
    place(ui, "mid", mid.shrink(28.0), 18.0, |ui| {
        let mut on = (b as i64 / 4) % 2 == 0;
        let mut level = on_beats(b, &[0.4, 0.7, 0.55, 0.85]);
        ui.add(Toggle::new(&mut on).label("Notifications"));
        ui.add(
            Slider::new(&mut level, 0.0..=1.0)
                .length(300.0)
                .label("Volume"),
        );
    });
    let near = Rect::from_min_size(pos2(240.0, 580.0), vec2(620.0, 300.0)).translate(drift(1.8));
    floating(ui, &look, near, 30.0, Role::Surface, 0.7);
    place(ui, "near", near.shrink(34.0), 18.0, |ui| {
        ui.add(
            BarChart::new(&[10.0, 14.0, 12.0, 18.0, 23.0, 16.0, 9.0])
                .labels(&["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"])
                .title("Activity this week")
                .hot(Some((b as usize) % 7))
                .card(false),
        );
    });
    let side = Rect::from_min_size(pos2(1160.0, 600.0), vec2(500.0, 230.0)).translate(drift(1.3));
    floating(ui, &look, side, 28.0, Role::Surface, 0.6);
    place(ui, "side", side.shrink(30.0), 18.0, |ui| {
        let mut v = ((b as i64 / 2) % 3) as u8;
        let mut c = (b as usize / 2) % 8;
        ui.add(
            Segmented::new(&mut v)
                .width(440.0)
                .item(0, "Day")
                .item(1, "Week")
                .item(2, "Month"),
        );
        ui.add(Swatches::new(&mut c, &palette()));
    });
    // The tab bar: the chosen tab moves every two beats, and the glass bends to follow.
    let mut tab = ((b.max(0.0) as usize) / 2) % 4;
    let mut bar = ui.new_child(
        UiBuilder::new()
            .id_salt("tabs")
            .max_rect(Rect::from_center_size(
                pos2(W / 2.0, H - 80.0),
                vec2(320.0, 62.0),
            )),
    );
    TabBar::new("promo-tabs", &mut tab)
        .tab("home", "Home")
        .tab("layers", "Projects")
        .tab("inbox", "Inbox")
        .tab("settings", "Settings")
        .show(&mut bar);
    // The lens sweeps over the word and back.
    let sweep = ease_in_out(if b < 7.0 { b / 7.0 } else { 2.0 - b / 7.0 });
    let mut at = pos2(
        W / 2.0 - 420.0 + 840.0 * sweep,
        330.0 + ((t * 2.2).sin() as f32) * 24.0,
    );
    Lens::new(&mut at).radius(110.0).name("Lens").show(ui);
}

// ----- E: night and day -----

const DAY_LOOKS: [&str; 4] = [
    "pink-day-soft-soft-snappy-glass",
    "green-day-soft-soft-snappy-glass",
    "yellow-day-soft-soft-snappy-glass",
    "lilac-day-soft-soft-snappy-glass",
];

fn shot_flip(day: bool, ui: &mut Ui, t: f64) {
    let b = beats(t);
    let code = if !day {
        "blue-night-soft-soft-snappy-glass"
    } else if b < 8.0 {
        "blue-day-soft-soft-snappy-glass"
    } else {
        DAY_LOOKS[((b - 8.0) as usize).min(3)]
    };
    let preset = look_of(code);
    page(ui, &preset);
    let full = Rect::from_min_size(Pos2::ZERO, vec2(W, H));
    Material::of_theme(ui.ctx()).paint(ui, full);
    if !day {
        ui.painter()
            .rect_filled(full, 0.0, Color32::from_black_alpha(150));
    }
    let look = benthic::look(ui);
    let tk = look.tokens;
    land(
        ui,
        b,
        0.0,
        pos2(W / 2.0, 150.0),
        Align2::CENTER_CENTER,
        "Night. Day.",
        96.0,
        tk.text,
    );
    let card = Rect::from_center_size(pos2(W / 2.0, H / 2.0 + 60.0), vec2(760.0, 560.0));
    floating(ui, &look, card, 30.0, Role::Surface, 0.6);
    place(ui, "flip-card", card.shrink(48.0), 22.0, |ui| {
        preferences(ui, b, 664.0);
    });
}

// ----- D: code to UI -----

const CODE: [&str; 7] = [
    "$ cargo add benthic",
    "",
    "use benthic::widgets::*;",
    "",
    "ui.add(Toggle::new(&mut on).label(\"Notifications\"));",
    "ui.add(Slider::new(&mut volume, 0.0..=1.0).label(\"Volume\"));",
    "ui.add(Button::new(\"Save\").icon(\"check\"));",
];

/// When each line starts and ends typing, in beats.
const TYPING: [(f64, f64); 7] = [
    (0.0, 1.5),
    (1.5, 1.5),
    (2.0, 2.5),
    (2.5, 2.5),
    (3.0, 5.0),
    (5.0, 8.0),
    (8.0, 10.0),
];

fn shot_code(ui: &mut Ui, t: f64) {
    let preset = look_of("blue-night-soft-soft-snappy");
    page(ui, &preset);
    let b = beats(t);
    let look = benthic::look(ui);
    let tk = look.tokens;
    let green = Color32::from_rgb(0x60, 0xd3, 0x94);
    let panel = Rect::from_min_size(pos2(90.0, 230.0), vec2(930.0, 520.0));
    surface(ui, &look, panel, 28.0, Role::Well, 0.0);
    land(
        ui,
        b,
        0.0,
        pos2(panel.left(), 140.0),
        Align2::LEFT_CENTER,
        "Three lines.",
        72.0,
        tk.text,
    );
    let mono = FontId::new(21.0, FontFamily::Monospace);
    let mut cursor = None;
    for (i, (text, (from, to))) in CODE.iter().zip(TYPING).enumerate() {
        if b < from {
            break;
        }
        let shown = if to <= from {
            1.0
        } else {
            clamp01((b - from) / (to - from))
        };
        let n = (text.chars().count() as f32 * shown).round() as usize;
        let s: String = text.chars().take(n).collect();
        let colour = if i == 2 {
            tk.muted
        } else if i >= 4 {
            green
        } else {
            tk.text
        };
        let at = pos2(panel.left() + 44.0, panel.top() + 64.0 + i as f32 * 58.0);
        let galley = ui.painter().layout_no_wrap(s, mono.clone(), colour);
        let end = at.x + galley.size().x;
        ui.painter()
            .galley(at - vec2(0.0, galley.size().y / 2.0), galley, colour);
        cursor = Some(pos2(end + 3.0, at.y));
    }
    if let Some(c) = cursor {
        if (b * 2.0).floor() as i64 % 2 == 0 {
            ui.painter().rect_filled(
                Rect::from_min_size(c - vec2(0.0, 13.0), vec2(11.0, 26.0)),
                2.0,
                tk.accent,
            );
        }
    }
    Icon::new("arrow-right").paint(
        ui,
        Rect::from_center_size(pos2(1080.0, 490.0), Vec2::splat(52.0)),
        tk.accent.gamma_multiply(ease((b - 4.5) * 2.0)),
    );
    land(
        ui,
        b,
        5.0,
        pos2(1140.0, 140.0),
        Align2::LEFT_CENTER,
        "Real UI.",
        72.0,
        tk.accent,
    );
    let card = Rect::from_min_size(pos2(1140.0, 300.0), vec2(660.0, 380.0));
    let k = ease((b - 5.0) * 1.5);
    if k > 0.0 {
        surface(
            ui,
            &look,
            card.translate(vec2(0.0, 30.0 * (1.0 - k))),
            30.0,
            Role::Raised,
            0.5,
        );
    }
    // Each line's piece appears as the line is done, and then does its thing.
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt("code-ui")
            .max_rect(card.shrink(48.0).translate(vec2(0.0, 30.0 * (1.0 - k))))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.spacing_mut().item_spacing = vec2(34.0, 34.0);
    if b >= 5.0 {
        let mut on = b >= 6.0;
        child.add(Toggle::new(&mut on).label("Notifications"));
    }
    if b >= 8.0 {
        let mut volume = 0.25 + 0.5 * ease((b - 8.5) / 1.5);
        child.add(
            Slider::new(&mut volume, 0.0..=1.0)
                .length(564.0)
                .label("Volume"),
        );
    }
    if b >= 10.0 {
        child.add(Button::new("Save").icon("check"));
    }
    line(
        ui,
        b,
        11.0,
        pos2(W / 2.0, 900.0),
        Align2::CENTER_CENTER,
        "Every look, every state, already done.",
        32.0,
        tk.muted,
    );
}

// ----- the end -----

fn app_icon(ui: &Ui) -> egui::TextureHandle {
    let id = egui::Id::unique("promo-app-icon");
    if let Some(t) = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return t;
    }
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../site/assets/brand/app-icon.png");
    let image = image::open(path).expect("app icon").to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let colour = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let texture = ui
        .ctx()
        .load_texture("app-icon", colour, egui::TextureOptions::LINEAR);
    ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

fn shot_end(ui: &mut Ui, t: f64) {
    let preset = look_of("blue-night-soft-soft-snappy-glass");
    page(ui, &preset);
    deep(ui, 120);
    let b = beats(t);
    let look = benthic::look(ui);
    let tk = look.tokens;
    let icon = app_icon(ui);
    let s = 230.0 * back(b * 1.6);
    if s > 1.0 {
        ui.painter().image(
            icon.id(),
            Rect::from_center_size(pos2(W / 2.0, 300.0), Vec2::splat(s)),
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    land(
        ui,
        b,
        1.0,
        pos2(W / 2.0, 545.0),
        Align2::CENTER_CENTER,
        "Benthic",
        150.0,
        tk.text,
    );
    line(
        ui,
        b,
        2.0,
        pos2(W / 2.0, 650.0),
        Align2::CENTER_CENTER,
        "a design system for Rust",
        40.0,
        mix(tk.text, tk.muted, 0.3),
    );
    let k = ease((b - 3.0) * 2.0);
    if k > 0.0 {
        let pill =
            Rect::from_center_size(pos2(W / 2.0, 770.0 + 16.0 * (1.0 - k)), vec2(560.0, 76.0));
        surface(ui, &look, pill, 24.0, Role::Well, 0.0);
        ui.painter().text(
            pill.center(),
            Align2::CENTER_CENTER,
            "cargo install benthic-cli",
            FontId::new(30.0, FontFamily::Monospace),
            Color32::from_rgb(0xd3, 0xf8, 0xe2).gamma_multiply(k),
        );
    }
    line(
        ui,
        b,
        4.0,
        pos2(W / 2.0, 890.0),
        Align2::CENTER_CENTER,
        "github.com/sagistiki/benthic",
        34.0,
        tk.text,
    );
}

// ----- recording -----

fn part(key: &str) -> PathBuf {
    dir().join("parts").join(format!("{key}.mp4"))
}

fn seconds(beats: u32) -> f32 {
    (beats * BEAT_FRAMES) as f32 / FPS as f32
}

fn record_shot(key: &str, length: u32) {
    let size = vec2(W, H);
    let s = seconds(length);
    match key {
        "a" => film::record(&part(key), size, s, FPS, false, shot_a),
        "words" => film::record(&part(key), size, s, FPS, false, shot_words),
        "wall" => {
            let cards = wall_cards();
            film::record(&part(key), size, s, FPS, false, move |ui, t| {
                shot_wall(&cards, ui, t)
            });
        }
        "glass" => film::record(&part(key), size, s, FPS, false, shot_glass),
        "flip" => {
            let night = dir().join("parts/flip-night.mp4");
            let day = dir().join("parts/flip-day.mp4");
            film::record(&night, size, s, FPS, false, |ui, t| shot_flip(false, ui, t));
            film::record(&day, size, s, FPS, false, |ui, t| shot_flip(true, ui, t));
            // The diagonal wipe from night to day on beats 4 to 6, by ffmpeg's blend.
            let (from, over) = (4.0 * BEAT, 2.0 * BEAT);
            let wipe = format!(
                "[0:v][1:v]blend=all_expr='if(lte(X+0.6*Y\\,(W+0.6*H)*clip((T-{from:.4})/{over:.4}\\,0\\,1))\\,B\\,A)',format=yuv420p"
            );
            ffmpeg(&[
                "-i",
                night.to_str().unwrap(),
                "-i",
                day.to_str().unwrap(),
                "-filter_complex",
                &wipe,
                "-c:v",
                "libx264",
                "-crf",
                "20",
                "-preset",
                "slow",
                "-r",
                "60",
                part(key).to_str().unwrap(),
            ]);
            let _ = std::fs::remove_file(night);
            let _ = std::fs::remove_file(day);
        }
        "code" => film::record(&part(key), size, s, FPS, false, shot_code),
        "end" => film::record(&part(key), size, s, FPS, false, shot_end),
        other => panic!("no shot {other}"),
    }
    let (secs, w, h) = film::probe(&part(key));
    assert_eq!((w, h), (1920, 1080));
    assert!((secs - s).abs() < 0.05, "{key}: {secs} s, not {s}");
}

fn ffmpeg(args: &[&str]) {
    let status = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error"])
        .args(args)
        .status()
        .expect("ffmpeg");
    assert!(status.success(), "ffmpeg {args:?}");
}

/// A click on every beat for 40 s, the first beat of each bar higher and louder.
fn click_track(out: &Path) {
    let expr = format!(
        "if(lt(mod(t\\,{bar:.6})\\,0.02)\\,0.9*sin(2*PI*1760*t)\\,0.55*sin(2*PI*1100*t))*exp(-mod(t\\,{beat:.6})*90)",
        bar = 4.0 * BEAT,
        beat = BEAT
    );
    ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        &format!("aevalsrc={expr}:s=48000:d=40"),
        "-c:a",
        "pcm_s16le",
        out.to_str().unwrap(),
    ]);
}

fn shot_list(out: &Path) {
    let mut md = String::from(
        "# The promo's shots\n\n144 BPM: a beat is 25 frames (0.4167 s), a bar 4 beats (1.6667 s). 40 s = 24 bars. \
         Every cut lands on a beat. The click track (`click-144.wav`) starts at 0 with the first bar.\n\n\
         | Starts (s) | Bar.beat | Shot |\n|---|---|---|\n",
    );
    for (_, what, start, _) in SHOTS {
        md.push_str(&format!(
            "| {:.2} | {}.{} | {} |\n",
            start as f64 * BEAT,
            start / 4 + 1,
            start % 4 + 1,
            what
        ));
    }
    md.push_str("| 40.00 | 25.1 | (the end) |\n");
    // B's own cuts: the wall for four bars, the blob avatars for one, the bento for two.
    md.push_str("\nInside B:\n\n| Starts (s) | Bar.beat | Shot |\n|---|---|---|\n");
    for (beat, what) in [
        (20_u32, "the wall"),
        (36, "the blob avatars: \"Faces from names.\""),
        (40, "the Studio bento, a new look every two beats"),
    ] {
        md.push_str(&format!(
            "| {:.2} | {}.{} | {} |\n",
            beat as f64 * BEAT,
            beat / 4 + 1,
            beat % 4 + 1,
            what
        ));
    }
    md.push_str("\nThe type: Editorial (Sagi, 8.12): Manrope 800 for the big words, their full stops in the accent, a hairline kicker over them; Manrope 300 for the lines under them.\n");
    std::fs::write(out, md).unwrap();
}

#[test]
fn the_shots_fill_forty_seconds_on_the_beat() {
    let mut next = 0;
    for (_, _, start, length) in SHOTS {
        assert_eq!(start, next, "shots follow one another");
        next += length;
    }
    assert_eq!(next * BEAT_FRAMES, 40 * FPS, "96 beats are 40 seconds");
    assert_eq!(
        benthic::icon::names().count(),
        1013,
        "the words say 1013 icons"
    );
}

/// The three treatments of the promo's type, each as one sheet of three stills from the film
/// (A, night and day, the end card) in `promo/boards/type-<n>.png`, for Sagi to pick.
#[test]
#[ignore = "draws the type options"]
fn the_type_options() {
    let boards = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../promo/boards");
    let tmp = dir().join("parts");
    for n in 1..=3_u8 {
        TYPE.store(n, std::sync::atomic::Ordering::Relaxed);
        let stills: [(&str, fn(&mut Ui, f64), f64); 3] = [
            ("a", shot_a, 4.6),
            ("flip", |ui, t| shot_flip(false, ui, t), 1.2),
            ("end", shot_end, 3.0),
        ];
        let mut pngs = Vec::new();
        for (key, shot, at) in stills {
            // A third of a second held at one moment, so the kit's springs settle; its last frame.
            let clip = tmp.join(format!("still-{key}.mp4"));
            film::record(&clip, vec2(W, H), 0.35, FPS, false, move |ui, _| {
                shot(ui, at)
            });
            let png = tmp.join(format!("still-{n}-{key}.png"));
            ffmpeg(&[
                "-sseof",
                "-0.05",
                "-i",
                clip.to_str().unwrap(),
                "-frames:v",
                "1",
                "-vf",
                "scale=960:-1",
                png.to_str().unwrap(),
            ]);
            let _ = std::fs::remove_file(clip);
            pngs.push(png);
        }
        let out = boards.join(format!("type-{n}.png"));
        ffmpeg(&[
            "-i",
            pngs[0].to_str().unwrap(),
            "-i",
            pngs[1].to_str().unwrap(),
            "-i",
            pngs[2].to_str().unwrap(),
            "-filter_complex",
            "[0][1][2]vstack=inputs=3",
            out.to_str().unwrap(),
        ]);
        for p in pngs {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[test]
#[ignore = "records the promo"]
fn the_promo() {
    let only = std::env::var("SHOT").ok();
    for (key, _, _, length) in SHOTS {
        if only.as_deref().is_none_or(|o| o == key) {
            record_shot(key, length);
        }
    }
    if only.is_some() {
        return;
    }
    let list = dir().join("parts/list.txt");
    let lines: String = SHOTS
        .iter()
        .map(|(k, ..)| format!("file '{k}.mp4'\n"))
        .collect();
    std::fs::write(&list, lines).unwrap();
    let film = dir().join("benthic-promo.mp4");
    ffmpeg(&[
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
        list.to_str().unwrap(),
        "-c",
        "copy",
        "-movflags",
        "+faststart",
        film.to_str().unwrap(),
    ]);
    let (secs, w, h) = film::probe(&film);
    assert_eq!((w, h), (1920, 1080));
    assert!((secs - 40.0).abs() < 0.05, "{secs} s");
    click_track(&dir().join("click-144.wav"));
    shot_list(&dir().join("shots.md"));
}
