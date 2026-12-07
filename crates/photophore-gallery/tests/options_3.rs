//! Option boards for Sagi, phase 3 (motion): short videos, each option moving side by side,
//! in English above and Hebrew below, on the kit's own Snappy spring. Pictures only; none of
//! them is in the kit until he picks.
//! `cargo test -p photophore-gallery --test options_3 -- --ignored` writes `options/*.mp4`.

#![allow(clippy::too_many_arguments)]

use eframe::egui::{self, Align2, Color32, Painter, Pos2, Rect, Stroke, Ui, Vec2, pos2, vec2};
use egui_kittest::Harness;
use photophore::motion::{Character, Spring};
use photophore::palette::mix;
use photophore::shape::outline;
use photophore::text::{TextStyle, paint_text};
use photophore::theme::{Look, Mode, Theme};

const FPS: f32 = 30.0;

/// Where a board's motion stands at a moment: `p` from the first state (0) to the second (1),
/// on the kit's spring, and whether it is going forward (to 1) or back (to 0).
#[derive(Clone, Copy, Default)]
struct Moment {
    p: f32,
    forward: bool,
    /// How far a held thing is lifted (0 resting, 1 held), on its own spring.
    lift: f32,
}

/// The loop: rest on the first state, go forward, rest, come back, rest.
fn timeline(seconds: f32) -> Vec<Moment> {
    let motion = Character::Snappy.travel();
    let mut s = Spring::at(0.0);
    let frames = (seconds * FPS) as usize;
    (0..frames)
        .map(|f| {
            let t = f as f32 / FPS;
            let forward = (0.6..1.9).contains(&t);
            s.step(if forward { 1.0 } else { 0.0 }, 1.0 / FPS, motion);
            Moment {
                p: s.x,
                forward,
                lift: 0.0,
            }
        })
        .collect()
}

/// A swipe: the fingers drag from 0 to 0.6 over 0.8 s (`forward` while they are down), then
/// let go and the spring finishes the move to 1; it rests, then starts over.
fn swipe_timeline(seconds: f32) -> Vec<Moment> {
    let motion = Character::Snappy.travel();
    let mut s = Spring::at(0.0);
    let frames = (seconds * FPS) as usize;
    (0..frames)
        .map(|f| {
            let t = f as f32 / FPS;
            if t < 0.5 {
                s = Spring::at(0.0);
                Moment {
                    p: 0.0,
                    forward: false,
                    lift: 0.0,
                }
            } else if t < 1.3 {
                let u = (t - 0.5) / 0.8;
                let p = 0.6 * (1.0 - (1.0 - u) * (1.0 - u));
                s = Spring {
                    x: p,
                    v: 0.6 * 2.0 * (1.0 - u) / 0.8,
                };
                Moment {
                    p,
                    forward: true,
                    lift: 0.0,
                }
            } else {
                s.step(1.0, 1.0 / FPS, motion);
                Moment {
                    p: s.x,
                    forward: false,
                    lift: 0.0,
                }
            }
        })
        .collect()
}

type Draw = fn(&Painter, &Look, usize, Rect, bool, Moment);

/// A video board: `options` side by side, each twice (English above, Hebrew below).
fn motion_board(
    name: &str,
    size: Vec2,
    options: &'static [(&'static str, &'static str)],
    draw: Draw,
) {
    motion_board_with(name, size, options, draw, timeline(3.2));
}

fn motion_board_with(
    name: &str,
    size: Vec2,
    options: &'static [(&'static str, &'static str)],
    draw: Draw,
    moments: Vec<Moment>,
) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("options");
    std::fs::create_dir_all(&dir).expect("options dir");
    let frames_dir = std::env::temp_dir().join(format!("photophore-board-{name}"));
    let _ = std::fs::remove_dir_all(&frames_dir);
    std::fs::create_dir_all(&frames_dir).expect("frames dir");
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui_state(
            move |ui: &mut Ui, m: &mut Moment| {
                photophore::install(ui.ctx(), Theme::default().mode(Mode::Dark));
                let look = photophore::look(ui);
                let t = look.tokens;
                let full = ui.max_rect();
                ui.painter().rect_filled(full, 0.0, t.bg);
                let n = options.len() as f32;
                let gap = 22.0;
                let col = (full.width() - 48.0 - gap * (n - 1.0)) / n;
                for (k, (title, what)) in options.iter().enumerate() {
                    let x = full.left() + 24.0 + k as f32 * (col + gap);
                    let top = full.top() + 20.0;
                    paint_text(
                        ui.painter(),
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
                    let body = Rect::from_min_max(
                        pos2(x, top + 78.0),
                        pos2(x + col, full.bottom() - 16.0),
                    );
                    let half = (body.height() - 18.0) / 2.0;
                    for (r, rtl) in [(0, false), (1, true)] {
                        let label_y = body.top() + r as f32 * (half + 18.0);
                        let (at, anchor, words) = if rtl {
                            (pos2(body.right(), label_y), Align2::RIGHT_TOP, "עברית")
                        } else {
                            (pos2(body.left(), label_y), Align2::LEFT_TOP, "English")
                        };
                        paint_text(ui.painter(), at, anchor, words, TextStyle::Caption, t.muted);
                        let area = Rect::from_min_size(
                            pos2(body.left(), label_y + 20.0),
                            vec2(col, half - 20.0),
                        );
                        let painter = ui.painter().with_clip_rect(area);
                        draw(&painter, &look, k, area, rtl, *m);
                    }
                }
            },
            Moment::default(),
        );
    for (f, m) in moments.iter().enumerate() {
        *harness.state_mut() = *m;
        harness.run_steps(1);
        let image = harness.render().expect("render");
        image
            .save(frames_dir.join(format!("frame_{f:03}.png")))
            .expect("save frame");
    }
    let out = dir.join(format!("{name}.mp4"));
    let status = std::process::Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-framerate", "30", "-i"])
        .arg(frames_dir.join("frame_%03d.png"))
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20"])
        .arg(&out)
        .status()
        .expect("ffmpeg");
    assert!(status.success(), "ffmpeg");
    // A still of the middle of the way forward, for a quick look.
    let mid = moments.iter().position(|m| m.p >= 0.45).unwrap_or(0);
    let _ = std::fs::copy(
        frames_dir.join(format!("frame_{mid:03}.png")),
        dir.join(format!("{name}_mid.png")),
    );
    let _ = std::fs::remove_dir_all(&frames_dir);
}

// ---------- a page, drawn at a place, a size and an opacity ----------

fn faded(c: Color32, alpha: f32) -> Color32 {
    c.gamma_multiply(alpha.clamp(0.0, 1.0))
}

/// One of two pages of an app, in `rect`: 0 is the list of shows, 1 is one show.
fn page(p: &Painter, look: &Look, rect: Rect, which: usize, rtl: bool, alpha: f32) {
    if alpha <= 0.01 {
        return;
    }
    let t = look.tokens;
    p.add(egui::Shape::convex_polygon(
        outline(rect, 14.0, look.softness),
        faded(t.surface, alpha),
        Stroke::new(1.0, faded(t.line, alpha)),
    ));
    let inner = rect.shrink2(vec2(16.0, 14.0));
    let start = |x: f32, w: f32| {
        if rtl {
            inner.right() - x - w
        } else {
            inner.left() + x
        }
    };
    let (title, rows): (&str, &[&str]) = match (which, rtl) {
        (0, false) => (
            "Shows",
            &["Friday night", "Saturday late", "Warehouse 4am", "Rooftop"],
        ),
        (0, true) => ("מופעים", &["ערב שישי", "מוצאי שבת", "מחסן 4 בבוקר", "גג"]),
        (_, false) => ("Friday night", &[]),
        (_, true) => ("ערב שישי", &[]),
    };
    let (at, anchor) = if rtl {
        (pos2(inner.right(), inner.top()), Align2::RIGHT_TOP)
    } else {
        (pos2(inner.left(), inner.top()), Align2::LEFT_TOP)
    };
    paint_text(
        p,
        at,
        anchor,
        title,
        TextStyle::Heading,
        faded(t.text, alpha),
    );
    let mut y = inner.top() + 36.0;
    if which == 0 {
        for (i, row) in rows.iter().enumerate() {
            let r = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), 30.0));
            if i == 0 {
                p.add(egui::Shape::convex_polygon(
                    outline(r, 8.0, look.softness),
                    faded(mix(t.surface, t.text, 0.07), alpha),
                    Stroke::NONE,
                ));
            }
            let (at, anchor) = if rtl {
                (pos2(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER)
            } else {
                (pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER)
            };
            paint_text(p, at, anchor, row, TextStyle::Body, faded(t.text, alpha));
            y += 34.0;
        }
    } else {
        let hero = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), 64.0));
        p.add(egui::Shape::convex_polygon(
            outline(hero, 10.0, look.softness),
            faded(mix(t.surface, t.accent, 0.45), alpha),
            Stroke::NONE,
        ));
        y += 76.0;
        for w in [0.8, 0.6, 0.7] {
            let line = Rect::from_min_size(
                pos2(start(0.0, inner.width() * w), y),
                vec2(inner.width() * w, 8.0),
            );
            p.rect_filled(line, 4.0, faded(mix(t.surface, t.text, 0.12), alpha));
            y += 18.0;
        }
    }
}

/// `rect` grown or shrunk about its middle.
fn scaled(rect: Rect, s: f32) -> Rect {
    Rect::from_center_size(rect.center(), rect.size() * s)
}

// ---------- 1. between pages ----------

#[test]
#[ignore = "writes option boards for Sagi"]
fn page_transition_options() {
    motion_board(
        "transition_page",
        vec2(1240.0, 640.0),
        &[
            (
                "1  Push",
                "The new page slides over from the reading end; the old drifts back a little and dims",
            ),
            (
                "2  Fade through",
                "The old page fades out, then the new fades in, growing a touch",
            ),
            (
                "3  Lift",
                "The new page rises in from slightly smaller; the old grows a touch as it fades",
            ),
            (
                "4  Shared axis",
                "Both move a short way along the reading direction as they cross-fade",
            ),
        ],
        |p, look, k, area, rtl, m| {
            let page_rect = area.shrink(2.0);
            let w = page_rect.width();
            let dir = if rtl { -1.0 } else { 1.0 };
            let q = m.p;
            match k {
                0 => {
                    let old = page_rect.translate(vec2(-dir * 0.3 * w * q, 0.0));
                    page(p, look, old, 0, rtl, 1.0);
                    // The old page dims under the new one.
                    p.rect_filled(
                        page_rect,
                        14.0,
                        Color32::BLACK.gamma_multiply(0.35 * q.clamp(0.0, 1.0)),
                    );
                    let new = page_rect.translate(vec2(dir * w * (1.0 - q), 0.0));
                    page(p, look, new, 1, rtl, 1.0);
                }
                1 => {
                    let a_old = 1.0 - q / 0.4;
                    let b = ((q - 0.4) / 0.6).clamp(0.0, 1.0);
                    page(p, look, page_rect, 0, rtl, a_old);
                    page(p, look, scaled(page_rect, 0.97 + 0.03 * b), 1, rtl, b);
                }
                2 => {
                    page(p, look, scaled(page_rect, 1.0 + 0.04 * q), 0, rtl, 1.0 - q);
                    page(p, look, scaled(page_rect, 0.94 + 0.06 * q), 1, rtl, q);
                }
                _ => {
                    let old = page_rect.translate(vec2(-dir * 30.0 * q, 0.0));
                    page(p, look, old, 0, rtl, 1.0 - q * 2.0);
                    let new = page_rect.translate(vec2(dir * 30.0 * (1.0 - q), 0.0));
                    page(p, look, new, 1, rtl, (q - 0.3) / 0.7);
                }
            }
            let _ = Pos2::ZERO;
        },
    );
}

// ---------- 2. between tabs ----------

/// Two tabs over a panel; the chosen one's raised piece moves on the spring.
fn tabs(p: &Painter, look: &Look, rect: Rect, rtl: bool, q: f32) {
    let t = look.tokens;
    p.add(egui::Shape::convex_polygon(
        outline(rect, rect.height() * 0.32, look.softness),
        t.well,
        Stroke::new(1.0, t.line),
    ));
    let half = (rect.width() - 8.0) / 2.0;
    let from = |i: f32| {
        let x = if rtl {
            rect.right() - 4.0 - half * (i + 1.0)
        } else {
            rect.left() + 4.0 + half * i
        };
        Rect::from_min_size(pos2(x, rect.top() + 4.0), vec2(half, rect.height() - 8.0))
    };
    let (a, b) = (from(0.0), from(1.0));
    let raised = a.translate((b.min - a.min) * q.clamp(-0.1, 1.1));
    p.add(egui::Shape::convex_polygon(
        outline(raised, raised.height() * 0.3, look.softness),
        t.surface,
        Stroke::new(1.0, t.line),
    ));
    let names = if rtl {
        ["רשימה", "פרטים"]
    } else {
        ["List", "Details"]
    };
    for (r, name) in [(a, names[0]), (b, names[1])] {
        paint_text(
            p,
            r.center(),
            Align2::CENTER_CENTER,
            name,
            TextStyle::Label,
            t.text,
        );
    }
}

/// What a tab holds: 0 a list of three rows, 1 a block and a line (shorter).
fn tab_content(p: &Painter, look: &Look, rect: Rect, which: usize, rtl: bool, alpha: f32) {
    if alpha <= 0.01 {
        return;
    }
    let t = look.tokens;
    let mut y = rect.top() + 12.0;
    if which == 0 {
        let rows = if rtl {
            ["מנורה 1", "מנורה 2", "מנורה 3"]
        } else {
            ["Light 1", "Light 2", "Light 3"]
        };
        for row in rows {
            let r =
                Rect::from_min_size(pos2(rect.left() + 12.0, y), vec2(rect.width() - 24.0, 28.0));
            p.add(egui::Shape::convex_polygon(
                outline(r, 7.0, look.softness),
                faded(mix(t.surface, t.text, 0.06), alpha),
                Stroke::NONE,
            ));
            let (at, anchor) = if rtl {
                (pos2(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER)
            } else {
                (pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER)
            };
            paint_text(p, at, anchor, row, TextStyle::Body, faded(t.text, alpha));
            y += 34.0;
        }
    } else {
        let hero =
            Rect::from_min_size(pos2(rect.left() + 12.0, y), vec2(rect.width() - 24.0, 46.0));
        p.add(egui::Shape::convex_polygon(
            outline(hero, 9.0, look.softness),
            faded(mix(t.surface, t.accent, 0.45), alpha),
            Stroke::NONE,
        ));
        let w = (rect.width() - 24.0) * 0.7;
        let x = if rtl {
            rect.right() - 12.0 - w
        } else {
            rect.left() + 12.0
        };
        p.rect_filled(
            Rect::from_min_size(pos2(x, y + 58.0), vec2(w, 8.0)),
            4.0,
            faded(mix(t.surface, t.text, 0.12), alpha),
        );
    }
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn tab_transition_options() {
    motion_board(
        "transition_tabs",
        vec2(1240.0, 640.0),
        &[
            (
                "1  Slide",
                "The content slides the whole width, the way the chosen tab moved",
            ),
            ("2  Crossfade", "A quick cross-fade; nothing moves"),
            (
                "3  Shared axis",
                "As between pages: a short move along the reading direction, cross-fading",
            ),
            (
                "4  Height and fade",
                "The panel grows or shrinks to what it now holds as the content cross-fades",
            ),
        ],
        |p, look, k, area, rtl, m| {
            let t = look.tokens;
            let q = m.p;
            let bar = Rect::from_min_size(
                area.min + vec2(0.0, 4.0),
                vec2(area.width().min(260.0), 36.0),
            );
            let bar = if rtl {
                bar.translate(vec2(area.width() - bar.width(), 0.0))
            } else {
                bar
            };
            tabs(p, look, bar, rtl, q);
            let tall = 120.0;
            let short = 84.0;
            let height = if k == 3 {
                tall + (short - tall) * q
            } else {
                tall
            };
            let panel = Rect::from_min_size(
                pos2(area.left(), bar.bottom() + 12.0),
                vec2(area.width(), height),
            );
            p.add(egui::Shape::convex_polygon(
                outline(panel, 12.0, look.softness),
                t.surface,
                Stroke::new(1.0, t.line),
            ));
            let inside = p.with_clip_rect(panel.intersect(p.clip_rect()));
            let dir = if rtl { -1.0 } else { 1.0 };
            let w = panel.width();
            match k {
                0 => {
                    tab_content(
                        &inside,
                        look,
                        panel.translate(vec2(-dir * w * q, 0.0)),
                        0,
                        rtl,
                        1.0,
                    );
                    tab_content(
                        &inside,
                        look,
                        panel.translate(vec2(dir * w * (1.0 - q), 0.0)),
                        1,
                        rtl,
                        1.0,
                    );
                }
                1 => {
                    tab_content(&inside, look, panel, 0, rtl, 1.0 - q);
                    tab_content(&inside, look, panel, 1, rtl, q);
                }
                2 => {
                    tab_content(
                        &inside,
                        look,
                        panel.translate(vec2(-dir * 30.0 * q, 0.0)),
                        0,
                        rtl,
                        1.0 - q * 2.0,
                    );
                    tab_content(
                        &inside,
                        look,
                        panel.translate(vec2(dir * 30.0 * (1.0 - q), 0.0)),
                        1,
                        rtl,
                        (q - 0.3) / 0.7,
                    );
                }
                _ => {
                    tab_content(&inside, look, panel, 0, rtl, 1.0 - q * 1.6);
                    tab_content(&inside, look, panel, 1, rtl, (q - 0.35) / 0.65);
                }
            }
        },
    );
}

// ---------- 3. swiping back ----------

/// The two fingers on the trackpad, while they are down.
fn fingers(p: &Painter, look: &Look, area: Rect, rtl: bool, m: Moment) {
    if !m.forward {
        return;
    }
    let dir = if rtl { -1.0 } else { 1.0 };
    let x = area.center().x + dir * (m.p * area.width() * 0.6 - area.width() * 0.15);
    for dy in [-9.0, 9.0] {
        p.circle(
            pos2(x, area.center().y + 40.0 + dy),
            8.0,
            look.tokens.text.gamma_multiply(0.18),
            Stroke::new(1.0, look.tokens.text.gamma_multiply(0.35)),
        );
    }
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn swipe_back_options() {
    motion_board_with(
        "gesture_swipe_back",
        vec2(1240.0, 640.0),
        &[
            (
                "1  Follow",
                "The page goes with the fingers all the way; the list waits under it, dimmed",
            ),
            (
                "2  Arrow",
                "The page stays; a round back arrow grows from the edge with the fingers; letting go plays the page move",
            ),
            (
                "3  Shared axis, held",
                "The page move you picked, held by the fingers: a short move and a cross-fade; letting go finishes it",
            ),
        ],
        |p, look, k, area, rtl, m| {
            let page_rect = area.shrink(2.0);
            let w = page_rect.width();
            // Back runs toward the reading end of the page: right in English, left in Hebrew.
            let dir = if rtl { -1.0 } else { 1.0 };
            let q = m.p;
            match k {
                0 => {
                    let under = page_rect.translate(vec2(-dir * 30.0 * (1.0 - q), 0.0));
                    page(p, look, under, 0, rtl, 1.0);
                    p.rect_filled(
                        page_rect,
                        14.0,
                        Color32::BLACK.gamma_multiply(0.35 * (1.0 - q).clamp(0.0, 1.0)),
                    );
                    page(
                        p,
                        look,
                        page_rect.translate(vec2(dir * w * q, 0.0)),
                        1,
                        rtl,
                        1.0,
                    );
                }
                1 => {
                    // While the fingers are down the page stays; after, the page move plays.
                    let (shown, arrow) = if m.forward {
                        (0.0, q / 0.6)
                    } else {
                        (q, 1.0 - q)
                    };
                    if shown <= 0.0 {
                        page(p, look, page_rect, 1, rtl, 1.0);
                    } else {
                        page(
                            p,
                            look,
                            page_rect.translate(vec2(dir * 30.0 * shown, 0.0)),
                            1,
                            rtl,
                            1.0 - shown * 2.0,
                        );
                        page(
                            p,
                            look,
                            page_rect.translate(vec2(-dir * 30.0 * (1.0 - shown), 0.0)),
                            0,
                            rtl,
                            (shown - 0.3) / 0.7,
                        );
                    }
                    let a = arrow.clamp(0.0, 1.0);
                    if a > 0.02 {
                        let edge = if rtl {
                            page_rect.right()
                        } else {
                            page_rect.left()
                        };
                        let c = pos2(edge + dir * (8.0 + 30.0 * a), page_rect.center().y);
                        let full = m.forward && q >= 0.55;
                        let fill = if full {
                            look.tokens.accent
                        } else {
                            mix(look.tokens.surface, look.tokens.text, 0.12)
                        };
                        p.circle_filled(c, 20.0 * a.max(0.3), fill);
                        let icon = if rtl { "arrow-right" } else { "arrow-left" };
                        photophore::icon::Icon::new(icon).paint_on(
                            p,
                            Rect::from_center_size(c, Vec2::splat(18.0 * a.max(0.3))),
                            if full {
                                look.tokens.on_accent
                            } else {
                                look.tokens.text
                            },
                            false,
                        );
                    }
                }
                _ => {
                    page(
                        p,
                        look,
                        page_rect.translate(vec2(dir * 30.0 * q, 0.0)),
                        1,
                        rtl,
                        1.0 - q * 2.0,
                    );
                    page(
                        p,
                        look,
                        page_rect.translate(vec2(-dir * 30.0 * (1.0 - q), 0.0)),
                        0,
                        rtl,
                        (q - 0.3) / 0.7,
                    );
                }
            }
            fingers(p, look, area, rtl, m);
        },
        swipe_timeline(3.0),
    );
}

// ---------- 4. dragging to reorder ----------

/// A drag: pressed at 0.5 s, carried from slot 0 to slot 2 by 1.7 s (`p` 0 to 1 is the
/// pointer's way), let go, and the row settles on the spring; `lift` rises and falls on its own.
fn drag_timeline(seconds: f32) -> Vec<Moment> {
    let motion = Character::Snappy.touch();
    let travel = Character::Snappy.travel();
    let (mut lift, mut settle) = (Spring::at(0.0), Spring::at(0.0));
    let frames = (seconds * FPS) as usize;
    (0..frames)
        .map(|f| {
            let t = f as f32 / FPS;
            let held = (0.5..1.7).contains(&t);
            lift.step(if held { 1.0 } else { 0.0 }, 1.0 / FPS, motion);
            let p = if t < 0.65 {
                settle = Spring::at(0.0);
                0.0
            } else if t < 1.7 {
                let u = ((t - 0.65) / 1.05).clamp(0.0, 1.0);
                let p = u * u * (3.0 - 2.0 * u) * 1.08;
                settle = Spring::at(p);
                p
            } else {
                settle.step(1.0, 1.0 / FPS, travel);
                settle.x
            };
            Moment {
                p,
                forward: held,
                lift: lift.x,
            }
        })
        .collect()
}

const CUES: [&str; 4] = ["Opening", "Lights up", "Drop", "Encore"];
const CUES_HE: [&str; 4] = ["פתיחה", "האורות עולים", "הדרופ", "הדרן"];

/// A row of the cue list at `top`, with its grip at the start.
fn cue(
    p: &Painter,
    look: &Look,
    area: Rect,
    top: f32,
    i: usize,
    rtl: bool,
    fill: Color32,
    alpha: f32,
) {
    let t = look.tokens;
    let r = Rect::from_min_size(pos2(area.left(), top), vec2(area.width(), 32.0));
    p.add(egui::Shape::convex_polygon(
        outline(r, 8.0, look.softness),
        faded(fill, alpha),
        Stroke::new(1.0, faded(t.line, alpha)),
    ));
    let grip_x = if rtl {
        r.right() - 16.0
    } else {
        r.left() + 16.0
    };
    photophore::icon::Icon::new("grip").paint_on(
        p,
        Rect::from_center_size(pos2(grip_x, r.center().y), Vec2::splat(14.0)),
        faded(t.muted, alpha),
        false,
    );
    let name = if rtl { CUES_HE[i] } else { CUES[i] };
    let (at, anchor) = if rtl {
        (pos2(r.right() - 34.0, r.center().y), Align2::RIGHT_CENTER)
    } else {
        (pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER)
    };
    paint_text(p, at, anchor, name, TextStyle::Body, faded(t.text, alpha));
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn reorder_options() {
    motion_board_with(
        "gesture_reorder",
        vec2(1240.0, 620.0),
        &[
            (
                "1  Lift",
                "The row rises off the list with a shadow and follows the pointer; the others slide aside",
            ),
            (
                "2  Line",
                "The row stays, faded; a faint copy follows the pointer; an accent line shows where it lands; nothing else moves",
            ),
            (
                "3  Ghost",
                "A faint copy follows the pointer; the others slide aside around an empty dashed place",
            ),
        ],
        |p, look, k, area, _rtl_unused, m| {
            let t = look.tokens;
            let rtl = _rtl_unused;
            let step = 38.0;
            let top = area.top() + 8.0;
            let list =
                Rect::from_x_y_ranges(area.left() + 4.0..=area.right() - 4.0, area.y_range());
            // Where the carried row is, in slots (0 to 2).
            let at = (m.p * 2.0).clamp(-0.2, 2.2);
            let others_shift = |i: usize| -> f32 {
                // Rows 1 and 2 move up a slot as the carried row passes their middle.
                if i == 0 || i == 3 {
                    0.0
                } else {
                    ((at - (i as f32 - 0.5)) * 2.5).clamp(0.0, 1.0)
                }
            };
            let fill = mix(t.surface, t.text, 0.03);
            let held_y = top + at * step - 4.0 * m.lift;
            match k {
                0 => {
                    for i in 1..4 {
                        cue(
                            p,
                            look,
                            list,
                            top + (i as f32 - others_shift(i)) * step,
                            i,
                            rtl,
                            fill,
                            1.0,
                        );
                    }
                    let r =
                        Rect::from_min_size(pos2(list.left(), held_y), vec2(list.width(), 32.0));
                    let lifted = scaled(r, 1.0 + 0.03 * m.lift);
                    p.add(egui::Shape::convex_polygon(
                        outline(
                            lifted
                                .translate(vec2(0.0, 6.0 * m.lift))
                                .expand(2.0 * m.lift),
                            10.0,
                            look.softness,
                        ),
                        Color32::BLACK.gamma_multiply((0.28 * m.lift).max(0.0)),
                        Stroke::NONE,
                    ));
                    cue(
                        p,
                        look,
                        lifted,
                        lifted.top(),
                        0,
                        rtl,
                        mix(fill, t.text, 0.06 * m.lift),
                        1.0,
                    );
                }
                1 => {
                    for i in 1..4 {
                        cue(p, look, list, top + i as f32 * step, i, rtl, fill, 1.0);
                    }
                    let carrying = m.forward || m.lift > 0.05;
                    if carrying && m.forward {
                        cue(p, look, list, top, 0, rtl, fill, 0.35);
                        // The line between the rows it would land between.
                        let slot = at.round().clamp(0.0, 3.0);
                        let line_y =
                            top + (slot + 1.0) * step - 3.0 + if slot >= 1.0 { 0.0 } else { -step };
                        p.rect_filled(
                            Rect::from_min_size(
                                pos2(list.left() + 4.0, line_y - 1.5),
                                vec2(list.width() - 8.0, 3.0),
                            ),
                            1.5,
                            t.accent,
                        );
                        let ghost = Rect::from_min_size(
                            pos2(list.left() + if rtl { -10.0 } else { 10.0 }, held_y),
                            vec2(list.width(), 32.0),
                        );
                        cue(p, look, ghost, ghost.top(), 0, rtl, fill, 0.55);
                    } else if m.p > 0.5 {
                        // Dropped: the rows take their new order.
                        for (slot, i) in [1usize, 2, 0, 3].iter().enumerate() {
                            cue(p, look, list, top + slot as f32 * step, *i, rtl, fill, 1.0);
                        }
                    } else {
                        cue(p, look, list, top, 0, rtl, fill, 1.0);
                    }
                }
                _ => {
                    for i in 1..4 {
                        cue(
                            p,
                            look,
                            list,
                            top + (i as f32 - others_shift(i)) * step,
                            i,
                            rtl,
                            fill,
                            1.0,
                        );
                    }
                    let slot = at.round().clamp(0.0, 2.0);
                    if m.forward {
                        let place = Rect::from_min_size(
                            pos2(list.left(), top + slot * step),
                            vec2(list.width(), 32.0),
                        );
                        let mut pts = outline(place.shrink(1.0), 8.0, look.softness);
                        if let Some(first) = pts.first().copied() {
                            pts.push(first);
                        }
                        p.extend(egui::Shape::dashed_line(
                            &pts,
                            Stroke::new(1.2, t.muted),
                            5.0,
                            4.0,
                        ));
                        let ghost = Rect::from_min_size(
                            pos2(list.left() + if rtl { -10.0 } else { 10.0 }, held_y),
                            vec2(list.width(), 32.0),
                        );
                        cue(p, look, ghost, ghost.top(), 0, rtl, fill, 0.55);
                    } else {
                        cue(p, look, list, top + at * step, 0, rtl, fill, 1.0);
                    }
                }
            }
            let _ = Pos2::ZERO;
        },
        drag_timeline(3.0),
    );
}

// ---------- 5. icons that move ----------

/// An icon as strokes (each from a to b) and filled shapes; pairs that morph have as many of
/// each, so one can bend into the other.
#[derive(Clone)]
struct Glyph {
    lines: Vec<[Vec2; 2]>,
    shapes: Vec<[Vec2; 4]>,
}

fn play() -> Glyph {
    Glyph {
        lines: vec![],
        shapes: vec![
            [
                vec2(-5.0, -8.0),
                vec2(8.0, 0.0),
                vec2(8.0, 0.0),
                vec2(-5.0, 0.0),
            ],
            [
                vec2(-5.0, 0.0),
                vec2(8.0, 0.0),
                vec2(8.0, 0.0),
                vec2(-5.0, 8.0),
            ],
        ],
    }
}

fn pause() -> Glyph {
    Glyph {
        lines: vec![],
        shapes: vec![
            [
                vec2(-7.0, -8.0),
                vec2(-2.0, -8.0),
                vec2(-2.0, 8.0),
                vec2(-7.0, 8.0),
            ],
            [
                vec2(2.0, -8.0),
                vec2(7.0, -8.0),
                vec2(7.0, 8.0),
                vec2(2.0, 8.0),
            ],
        ],
    }
}

fn menu() -> Glyph {
    Glyph {
        lines: vec![
            [vec2(-8.0, -6.0), vec2(8.0, -6.0)],
            [vec2(-8.0, 0.0), vec2(8.0, 0.0)],
            [vec2(-8.0, 6.0), vec2(8.0, 6.0)],
        ],
        shapes: vec![],
    }
}

fn cross() -> Glyph {
    Glyph {
        lines: vec![
            [vec2(-6.0, -6.0), vec2(6.0, 6.0)],
            [vec2(0.0, 0.0), vec2(0.0, 0.0)],
            [vec2(-6.0, 6.0), vec2(6.0, -6.0)],
        ],
        shapes: vec![],
    }
}

fn plus() -> Glyph {
    Glyph {
        lines: vec![
            [vec2(-7.0, 0.0), vec2(7.0, 0.0)],
            [vec2(0.0, -7.0), vec2(0.0, 7.0)],
        ],
        shapes: vec![],
    }
}

fn check() -> Glyph {
    Glyph {
        lines: vec![
            [vec2(-7.0, 0.5), vec2(-2.5, 5.0)],
            [vec2(-2.5, 5.0), vec2(7.0, -5.0)],
        ],
        shapes: vec![],
    }
}

fn lerp2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

fn morphed(a: &Glyph, b: &Glyph, t: f32) -> Glyph {
    Glyph {
        lines: a
            .lines
            .iter()
            .zip(&b.lines)
            .map(|(x, y)| [lerp2(x[0], y[0], t), lerp2(x[1], y[1], t)])
            .collect(),
        shapes: a
            .shapes
            .iter()
            .zip(&b.shapes)
            .map(|(x, y)| {
                [
                    lerp2(x[0], y[0], t),
                    lerp2(x[1], y[1], t),
                    lerp2(x[2], y[2], t),
                    lerp2(x[3], y[3], t),
                ]
            })
            .collect(),
    }
}

/// Draws `g` at `c`, turned by `turn` (radians), at `scale`, its lines drawn as far as `drawn`
/// (0 to 1), at `alpha`.
fn draw_glyph(
    p: &Painter,
    g: &Glyph,
    c: Pos2,
    turn: f32,
    scale: f32,
    drawn: f32,
    ink: Color32,
    alpha: f32,
) {
    if alpha <= 0.01 || scale <= 0.01 {
        return;
    }
    let (s, co) = turn.sin_cos();
    let at = |v: Vec2| c + vec2(v.x * co - v.y * s, v.x * s + v.y * co) * scale * 1.3;
    let ink = faded(ink, alpha);
    for [a, b] in &g.lines {
        if (*a - *b).length() < 0.01 {
            continue;
        }
        let end = lerp2(*a, *b, drawn.clamp(0.0, 1.0));
        if drawn > 0.01 {
            p.line_segment([at(*a), at(end)], Stroke::new(2.0 * scale.max(0.3), ink));
            p.circle_filled(at(*a), 1.0 * scale, ink);
            p.circle_filled(at(end), 1.0 * scale, ink);
        }
    }
    for q in &g.shapes {
        let pts: Vec<Pos2> = q.iter().map(|v| at(*v)).collect();
        p.add(egui::Shape::convex_polygon(pts, ink, Stroke::NONE));
    }
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn icon_motion_options() {
    motion_board(
        "icons_motion",
        vec2(1240.0, 560.0),
        &[
            ("1  Morph", "The lines themselves bend into the new icon"),
            (
                "2  Spin swap",
                "The old turns a quarter and fades; the new turns in",
            ),
            (
                "3  Draw",
                "The old lines are erased; the new ones draw themselves",
            ),
            ("4  Pop", "The old shrinks away; the new springs in"),
        ],
        |p, look, k, area, _rtl, m| {
            let t = look.tokens;
            let q = m.p;
            let pairs = [(play(), pause()), (menu(), cross()), (plus(), check())];
            let n = pairs.len() as f32;
            for (i, (a, b)) in pairs.iter().enumerate() {
                let c = pos2(
                    area.left() + area.width() * (i as f32 + 0.5) / n,
                    area.top() + area.height() * 0.45,
                );
                p.circle_filled(c, 26.0, mix(t.surface, t.text, 0.06));
                let ink = t.text;
                match k {
                    0 => draw_glyph(p, &morphed(a, b, q), c, 0.0, 1.0, 1.0, ink, 1.0),
                    1 => {
                        let quarter = std::f32::consts::FRAC_PI_2;
                        draw_glyph(p, a, c, quarter * q, 1.0 - 0.3 * q, 1.0, ink, 1.0 - q * 1.6);
                        draw_glyph(
                            p,
                            b,
                            c,
                            -quarter * (1.0 - q),
                            0.7 + 0.3 * q,
                            1.0,
                            ink,
                            (q - 0.35) / 0.65,
                        );
                    }
                    2 => {
                        let out = (1.0 - q * 2.0).clamp(0.0, 1.0);
                        let into = ((q - 0.45) / 0.55).clamp(0.0, 1.0);
                        if out > 0.0 {
                            let mut g = a.clone();
                            // Filled shapes fade, as they have no lines to undraw.
                            if !g.shapes.is_empty() {
                                draw_glyph(p, &g, c, 0.0, 1.0, 1.0, ink, out);
                            } else {
                                g.shapes.clear();
                                draw_glyph(p, &g, c, 0.0, 1.0, out, ink, 1.0);
                            }
                        }
                        if into > 0.0 {
                            if !b.shapes.is_empty() {
                                draw_glyph(p, b, c, 0.0, 1.0, 1.0, ink, into);
                            } else {
                                draw_glyph(p, b, c, 0.0, 1.0, into, ink, 1.0);
                            }
                        }
                    }
                    _ => {
                        let out = (1.0 - q * 2.2).clamp(0.0, 1.0);
                        let into = ((q - 0.4) / 0.6).max(0.0);
                        draw_glyph(p, a, c, 0.0, out, 1.0, ink, out);
                        draw_glyph(p, b, c, 0.0, into, 1.0, ink, into.min(1.0));
                    }
                }
            }
        },
    );
}
