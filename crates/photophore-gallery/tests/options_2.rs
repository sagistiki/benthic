//! Option boards for Sagi: the ten pieces of phase 2 that have no look yet. Pictures only;
//! none of them is in the kit until he picks.
//! `cargo test -p photophore-gallery --test options_2 -- --ignored` writes `options/*.png`.

#![allow(clippy::too_many_arguments)]

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Shape, Stroke, Ui, Vec2, pos2, vec2};
use egui_kittest::Harness;
use photophore::icon::Icon;
use photophore::layout::Piece;
use photophore::palette::mix;
use photophore::shape::{Softness, outline};
use photophore::surface::{Role, floating, surface};
use photophore::text::{TextStyle, paint_text};
use photophore::theme::{Look, Mode, Theme};
use photophore::widgets::{Button, ButtonRole, ControlSize, Tone, hollow, tone_colours};

// ---------- the frame of a board ----------

type Draw = fn(&mut Ui, &Look, usize, Rect, bool);

/// A board of `options` side by side; each column shows its option twice: from the left
/// (English) above, from the right (Hebrew) below, unless `rows` names the two rows otherwise.
fn board(
    name: &str,
    size: Vec2,
    options: &'static [(&'static str, &'static str)],
    rows: [&'static str; 2],
    draw: Draw,
) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("options");
    std::fs::create_dir_all(&dir).expect("options dir");
    for (mode, suffix) in [(Mode::Dark, "night"), (Mode::Light, "day")] {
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
                let n = options.len() as f32;
                let gap = 22.0;
                let col = (full.width() - 48.0 - gap * (n - 1.0)) / n;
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
                    let body = Rect::from_min_max(
                        pos2(x, top + 78.0),
                        pos2(x + col, full.bottom() - 16.0),
                    );
                    let half = (body.height() - 18.0) / 2.0;
                    for (r, rtl) in [(0, false), (1, true)] {
                        let label_y = body.top() + r as f32 * (half + 18.0);
                        let (at, anchor) = if rtl {
                            (pos2(body.right(), label_y), Align2::RIGHT_TOP)
                        } else {
                            (pos2(body.left(), label_y), Align2::LEFT_TOP)
                        };
                        text(ui, at, anchor, rows[r], TextStyle::Caption, t.muted);
                        let area = Rect::from_min_size(
                            pos2(body.left(), label_y + 20.0),
                            vec2(col, half - 20.0),
                        );
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
                        draw(&mut child, &look, k, area, rtl);
                    }
                }
            });
        harness.run_steps(3);
        let image = harness.render().expect("render");
        image
            .save(dir.join(format!("{name}_{suffix}.png")))
            .expect("save");
    }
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

fn end_text(
    ui: &Ui,
    x0: f32,
    x1: f32,
    y: f32,
    rtl: bool,
    words: &str,
    style: TextStyle,
    colour: Color32,
) -> Rect {
    start_text(ui, x0, x1, y, !rtl, words, style, colour)
}

/// A span of width `w` that starts `from` points in from the start side of `r`.
fn span(r: Rect, rtl: bool, from: f32, w: f32) -> (f32, f32) {
    if rtl {
        (r.right() - from - w, r.right() - from)
    } else {
        (r.left() + from, r.left() + from + w)
    }
}

fn block(ui: &Ui, rect: Rect, radius: f32, fill: Color32) {
    let softness = if (rect.width() - rect.height()).abs() < 0.5 && radius * 2.0 >= rect.height() {
        Softness::Round
    } else {
        Softness::Soft
    };
    ui.painter().add(Shape::convex_polygon(
        outline(rect, radius, softness),
        fill,
        Stroke::NONE,
    ));
}

fn edge(ui: &Ui, look: &Look, rect: Rect, radius: f32, colour: Color32, width: f32) {
    ui.painter().add(Shape::closed_line(
        outline(
            rect.shrink(width / 2.0),
            radius - width / 2.0,
            look.softness,
        ),
        Stroke::new(width, colour),
    ));
}

fn icon(ui: &Ui, name: &str, centre: Pos2, size: f32, colour: Color32) {
    Icon::new(name).paint(
        ui,
        Rect::from_center_size(centre, Vec2::splat(size)),
        colour,
    );
}

fn accent_text(look: &Look) -> Color32 {
    let a = look.tokens.accent;
    mix(
        mix(a, Color32::BLACK, 0.25),
        mix(a, Color32::WHITE, 0.48),
        look.night,
    )
}

fn focus_colour(look: &Look) -> Color32 {
    mix(
        look.tokens.accent,
        mix(look.tokens.accent, Color32::WHITE, 0.28),
        look.night,
    )
}

fn wash(look: &Look, under: Color32) -> Color32 {
    mix(under, look.tokens.text, 0.08)
}

fn button(
    ui: &mut Ui,
    rect: Rect,
    mut piece: Button<'_>,
    salt: impl std::hash::Hash + std::fmt::Debug,
) {
    let id = egui::Id::unique(("board-button", salt, rect.min.x as i32, rect.min.y as i32));
    let _ = piece.measure(ui, id, rect.size());
    piece.show(ui, id, rect);
}

/// A Well field with words, and the accent edge when `focused`.
fn well(ui: &Ui, look: &Look, rect: Rect, words: &str, rtl: bool, focused: bool) {
    hollow(ui, look, rect, 13.2, look.tokens.well);
    if focused {
        edge(ui, look, rect, 13.2, focus_colour(look), 1.5);
    }
    if !words.is_empty() {
        start_text(
            ui,
            rect.left() + 14.0,
            rect.right() - 14.0,
            rect.center().y,
            rtl,
            words,
            TextStyle::Body,
            look.tokens.text,
        );
    }
}

/// A typing cursor after `after`.
fn cursor(ui: &Ui, look: &Look, after: Rect, rtl: bool) {
    let x = if rtl {
        after.left() - 2.0
    } else {
        after.right() + 2.0
    };
    let y = after.center().y;
    ui.painter().line_segment(
        [pos2(x, y - 9.0), pos2(x, y + 9.0)],
        Stroke::new(1.6, look.tokens.accent),
    );
}

/// The page behind a window or a sheet: a few quiet cards.
fn page(ui: &Ui, look: &Look, r: Rect) {
    let t = look.tokens;
    ui.painter().rect_filled(r, 12.0, t.bg);
    let mut y = r.top() + 14.0;
    while y + 60.0 < r.bottom() {
        let card = Rect::from_min_size(pos2(r.left() + 14.0, y), vec2(r.width() - 28.0, 52.0));
        surface(ui, look, card, 14.0, Role::Surface, 0.2);
        block(
            ui,
            Rect::from_min_size(
                card.left_top() + vec2(14.0, 14.0),
                vec2(card.width() * 0.4, 9.0),
            ),
            4.5,
            mix(t.surface, t.text, 0.16),
        );
        block(
            ui,
            Rect::from_min_size(
                card.left_top() + vec2(14.0, 31.0),
                vec2(card.width() * 0.6, 7.0),
            ),
            3.5,
            mix(t.surface, t.text, 0.08),
        );
        y += 64.0;
    }
}

fn scrim(ui: &Ui, look: &Look, r: Rect) {
    let a = 96.0 + (150.0 - 96.0) * look.night;
    ui.painter()
        .rect_filled(r, 12.0, Color32::from_black_alpha(a as u8));
}

/// A menu panel as chosen (Wash): rows of (icon, label, shortcut letter), `active` washed.
fn menu_panel(
    ui: &Ui,
    look: &Look,
    at: Pos2,
    width: f32,
    rows: &[(Option<&str>, &str, Option<&str>)],
    active: Option<usize>,
    separator_before: Option<usize>,
    rtl: bool,
) -> Rect {
    let t = look.tokens;
    let (pad, row) = (5.0, 34.0);
    let height =
        2.0 * pad + rows.len() as f32 * row + if separator_before.is_some() { 9.0 } else { 0.0 };
    let panel = Rect::from_min_size(at, vec2(width, height));
    let fill = mix(t.surface, mix(t.surface, t.raised, 0.5), look.night);
    floating(ui, look, panel, 14.0, Role::Surface, 0.9);
    ui.painter().add(Shape::convex_polygon(
        outline(panel.shrink(1.0), 13.0, look.softness),
        fill,
        Stroke::NONE,
    ));
    let mut y = panel.top() + pad;
    for (i, (ic, label, key)) in rows.iter().enumerate() {
        if separator_before == Some(i) {
            ui.painter().line_segment(
                [
                    pos2(panel.left() + 12.0, y + 4.5),
                    pos2(panel.right() - 12.0, y + 4.5),
                ],
                Stroke::new(1.0, t.line.gamma_multiply(0.8)),
            );
            y += 9.0;
        }
        let r = Rect::from_min_size(pos2(panel.left() + pad, y), vec2(width - 2.0 * pad, row));
        if active == Some(i) {
            block(ui, r, 9.5, wash(look, fill));
        }
        let mut from = 10.0;
        if let Some(name) = ic {
            let (a, b) = span(r, rtl, from, 17.0);
            icon(
                ui,
                name,
                pos2((a + b) / 2.0, r.center().y),
                17.0,
                if active == Some(i) { t.text } else { t.muted },
            );
            from += 26.0;
        }
        let (a, b) = span(r, rtl, from, 0.0);
        start_text(ui, a, b, r.center().y, rtl, label, TextStyle::Body, t.text);
        if let Some(k) = key {
            // A shortcut reads left to right in any language.
            let (ex0, ex1) = (r.left() + 10.0, r.right() - 10.0);
            let letter = if rtl {
                text(
                    ui,
                    pos2(ex0 + 16.0, r.center().y),
                    Align2::LEFT_CENTER,
                    k,
                    TextStyle::Caption,
                    t.muted,
                )
            } else {
                text(
                    ui,
                    pos2(ex1, r.center().y),
                    Align2::RIGHT_CENTER,
                    k,
                    TextStyle::Caption,
                    t.muted,
                )
            };
            icon(
                ui,
                "command",
                pos2(letter.left() - 8.0, r.center().y),
                12.5,
                t.muted,
            );
        }
        y += row;
    }
    panel
}

/// A small switch (Inset), on or off.
fn switch(ui: &Ui, look: &Look, centre: Pos2, on: bool) {
    let t = look.tokens;
    let track = Rect::from_center_size(centre, vec2(40.0, 24.0));
    if on {
        block(ui, track, 12.0, t.accent);
    } else {
        hollow(ui, look, track, 12.0, t.well);
    }
    let knob_x = if on {
        track.right() - 12.0
    } else {
        track.left() + 12.0
    };
    let knob = Rect::from_center_size(pos2(knob_x, centre.y), vec2(18.0, 18.0));
    floating(ui, look, knob, 9.0, Role::Raised, 0.1);
    // (The kit's knob: white when on; by night a lighter grey when off.)
    let fill = if on {
        Color32::WHITE
    } else {
        mix(
            Color32::WHITE,
            mix(t.raised, Color32::WHITE, 0.36),
            look.night,
        )
    };
    block(ui, knob, 9.0, fill);
}

fn say<'a>(rtl: bool, english: &'a str, hebrew: &'a str) -> &'a str {
    if rtl { hebrew } else { english }
}

// ---------- the boards ----------

const LANGS: [&str; 2] = ["English", "עברית"];

#[test]
#[ignore = "writes option boards for Sagi"]
fn sheet_options() {
    board(
        "sheet",
        vec2(1240.0, 760.0),
        &[
            (
                "1  Side",
                "From the reading end, the whole height of the window; the page dims",
            ),
            (
                "2  Bottom",
                "Up from the bottom, with a grabber; the page dims",
            ),
            (
                "3  Inset",
                "A floating card from the reading end, 12 points off every edge",
            ),
        ],
        LANGS,
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            page(ui, look, area);
            scrim(ui, look, area);
            let old = ui.clip_rect();
            ui.set_clip_rect(area);
            let sheet = match k {
                0 => {
                    let w = area.width() * 0.66;
                    let (a, b) = if rtl {
                        (area.left() - 24.0, area.left() + w)
                    } else {
                        (area.right() - w, area.right() + 24.0)
                    };
                    Rect::from_x_y_ranges(a..=b, area.top() - 24.0..=area.bottom() + 24.0)
                }
                1 => Rect::from_x_y_ranges(
                    area.left() - 24.0..=area.right() + 24.0,
                    area.bottom() - area.height() * 0.68..=area.bottom() + 24.0,
                ),
                _ => {
                    let w = area.width() * 0.66;
                    let (a, b) = if rtl {
                        (area.left() + 12.0, area.left() + 12.0 + w)
                    } else {
                        (area.right() - 12.0 - w, area.right() - 12.0)
                    };
                    Rect::from_x_y_ranges(a..=b, area.top() + 12.0..=area.bottom() - 12.0)
                }
            };
            floating(ui, look, sheet, 22.0, Role::Surface, 1.2);
            let inner = Rect::from_x_y_ranges(
                sheet.left().max(area.left()) + 18.0..=sheet.right().min(area.right()) - 18.0,
                sheet.top().max(area.top()) + 16.0..=sheet.bottom().min(area.bottom()) - 14.0,
            );
            let mut y = inner.top();
            if k == 1 {
                block(
                    ui,
                    Rect::from_center_size(
                        pos2(inner.center().x, sheet.top() + 9.0),
                        vec2(38.0, 4.5),
                    ),
                    2.25,
                    mix(t.line, t.muted, 0.5),
                );
                y += 6.0;
            }
            start_text(
                ui,
                inner.left(),
                inner.right(),
                y + 10.0,
                rtl,
                say(rtl, "Filters", "מסננים"),
                TextStyle::Heading,
                t.text,
            );
            let close_x = if rtl {
                inner.left() + 9.0
            } else {
                inner.right() - 9.0
            };
            icon(ui, "close", pos2(close_x, y + 10.0), 18.0, t.muted);
            y += 38.0;
            for (en, he, on) in [
                ("Only shows with lights", "רק מופעים עם תאורה", true),
                ("Hide drafts", "הסתרת טיוטות", false),
            ] {
                start_text(
                    ui,
                    inner.left(),
                    inner.right(),
                    y + 12.0,
                    rtl,
                    say(rtl, en, he),
                    TextStyle::Body,
                    t.text,
                );
                let sx = if rtl {
                    inner.left() + 20.0
                } else {
                    inner.right() - 20.0
                };
                switch(ui, look, pos2(sx, y + 12.0), on);
                y += 36.0;
            }
            let bw = 96.0;
            let (a, b) = if rtl {
                (inner.left(), inner.left() + bw)
            } else {
                (inner.right() - bw, inner.right())
            };
            let by = inner.bottom() - 38.0;
            if by > y {
                button(
                    ui,
                    Rect::from_x_y_ranges(a..=b, by..=by + 38.0),
                    Button::new(say(rtl, "Apply", "החלה")).size(ControlSize::Medium),
                    (k, rtl),
                );
            }
            ui.set_clip_rect(old);
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn popover_options() {
    board(
        "popover",
        vec2(1240.0, 680.0),
        &[
            (
                "1  Card with a point",
                "A raised card with a small point toward what opened it",
            ),
            (
                "2  Card",
                "The same card, no point, 8 under what opened it, as a menu",
            ),
            (
                "3  Ink",
                "The tooltip's colours turned round, for a few words and a link",
            ),
        ],
        LANGS,
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            let (a, b) = span(area, rtl, 0.0, 110.0);
            let anchor = Rect::from_x_y_ranges(a..=b, area.top() + 4.0..=area.top() + 42.0);
            button(
                ui,
                anchor,
                Button::secondary(say(rtl, "Share", "שיתוף"))
                    .icon("share")
                    .size(ControlSize::Medium),
                (k, rtl),
            );
            let (w, h) = if k == 2 {
                (230.0, 76.0)
            } else {
                (290.0, 158.0)
            };
            let gap = if k == 1 { 8.0 } else { 12.0 };
            let (a, b) = span(area, rtl, 0.0, w);
            let card =
                Rect::from_x_y_ranges(a..=b, anchor.bottom() + gap..=anchor.bottom() + gap + h);
            let (fill, ink) = if k == 2 {
                (t.text, t.bg)
            } else {
                (t.surface, t.text)
            };
            if k == 2 {
                floating(ui, look, card, 12.0, Role::Surface, 0.5);
                block(ui, card, 12.0, fill);
            } else {
                floating(ui, look, card, 18.0, Role::Surface, 0.9);
            }
            if k != 1 {
                let x = anchor.center().x;
                let tip = [
                    pos2(x - 7.0, card.top() + 0.5),
                    pos2(x, card.top() - 6.5),
                    pos2(x + 7.0, card.top() + 0.5),
                ];
                ui.painter()
                    .add(Shape::convex_polygon(tip.to_vec(), fill, Stroke::NONE));
            }
            let inner = card.shrink2(vec2(16.0, 14.0));
            if k == 2 {
                start_text(
                    ui,
                    inner.left(),
                    inner.right(),
                    inner.top() + 10.0,
                    rtl,
                    say(
                        rtl,
                        "Anyone with the link can view.",
                        "כל מי שיש לו קישור יכול לצפות.",
                    ),
                    TextStyle::Label,
                    ink,
                );
                let link = mix(
                    mix(t.accent, Color32::WHITE, 0.25),
                    mix(t.accent, Color32::BLACK, 0.1),
                    look.night,
                );
                start_text(
                    ui,
                    inner.left(),
                    inner.right(),
                    inner.top() + 34.0,
                    rtl,
                    say(rtl, "Learn more", "מידע נוסף"),
                    TextStyle::Label,
                    link,
                );
            } else {
                start_text(
                    ui,
                    inner.left(),
                    inner.right(),
                    inner.top() + 10.0,
                    rtl,
                    say(rtl, "Share link", "שיתוף קישור"),
                    TextStyle::Label,
                    t.text,
                );
                let field = Rect::from_min_size(
                    pos2(inner.left(), inner.top() + 30.0),
                    vec2(inner.width(), 40.0),
                );
                hollow(ui, look, field, 12.0, t.well);
                text(
                    ui,
                    pos2(field.left() + 12.0, field.center().y),
                    Align2::LEFT_CENTER,
                    "photophore.app/s/24",
                    TextStyle::Label,
                    t.text,
                );
                let cx = field.right() - 18.0;
                icon(ui, "copy", pos2(cx, field.center().y), 16.0, t.muted);
                start_text(
                    ui,
                    inner.left(),
                    inner.right(),
                    inner.bottom() - 14.0,
                    rtl,
                    say(rtl, "Anyone can view", "כולם יכולים לצפות"),
                    TextStyle::Body,
                    t.text,
                );
                let sx = if rtl {
                    inner.left() + 20.0
                } else {
                    inner.right() - 20.0
                };
                switch(ui, look, pos2(sx, inner.bottom() - 14.0), true);
            }
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn menubar_options() {
    board(
        "menubar",
        vec2(1240.0, 700.0),
        &[
            ("1  Plain", "Words on the page; the open one washed"),
            (
                "2  Floating",
                "A raised strip over the work, as the toolbar",
            ),
            (
                "3  Hollow",
                "A hollow track; the open one a raised piece in it, as Segmented",
            ),
        ],
        LANGS,
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            let words: [&str; 4] = if rtl {
                ["קובץ", "עריכה", "תצוגה", "עזרה"]
            } else {
                ["File", "Edit", "View", "Help"]
            };
            let strip = match k {
                0 => Rect::from_min_size(area.min, vec2(area.width(), 36.0)),
                1 => {
                    let r = Rect::from_min_size(area.min, vec2(area.width(), 44.0));
                    floating(ui, look, r, 14.0, Role::Surface, 0.6);
                    r
                }
                _ => {
                    let r = Rect::from_min_size(area.min, vec2(area.width(), 40.0));
                    hollow(ui, look, r, 13.0, t.well);
                    r
                }
            };
            if k == 0 {
                ui.painter().line_segment(
                    [
                        pos2(strip.left(), strip.bottom()),
                        pos2(strip.right(), strip.bottom()),
                    ],
                    Stroke::new(1.0, t.line),
                );
            }
            let mut from = 8.0;
            let mut open_rect = strip;
            for (i, w) in words.iter().enumerate() {
                let width = 22.0 + 9.0 * w.chars().count() as f32;
                let (a, b) = span(strip, rtl, from, width);
                let r = Rect::from_x_y_ranges(a..=b, strip.top() + 5.0..=strip.bottom() - 5.0);
                if i == 1 {
                    match k {
                        2 => {
                            floating(ui, look, r, 9.0, Role::Raised, 0.1);
                        }
                        _ => block(
                            ui,
                            r,
                            8.0,
                            wash(look, if k == 1 { t.surface } else { t.bg }),
                        ),
                    }
                    open_rect = r;
                }
                text(
                    ui,
                    r.center(),
                    Align2::CENTER_CENTER,
                    w,
                    TextStyle::Label,
                    t.text,
                );
                from += width + 4.0;
            }
            let rows: [(Option<&str>, &str, Option<&str>); 5] = if rtl {
                [
                    (Some("undo"), "ביטול", Some("Z")),
                    (Some("redo"), "חזרה", None),
                    (Some("copy"), "העתקה", Some("C")),
                    (None, "הדבקה", Some("V")),
                    (None, "בחירת הכול", Some("A")),
                ]
            } else {
                [
                    (Some("undo"), "Undo", Some("Z")),
                    (Some("redo"), "Redo", None),
                    (Some("copy"), "Copy", Some("C")),
                    (None, "Paste", Some("V")),
                    (None, "Select all", Some("A")),
                ]
            };
            let w = 210.0;
            let x = if rtl {
                open_rect.right() - w
            } else {
                open_rect.left()
            };
            menu_panel(
                ui,
                look,
                pos2(x, strip.bottom() + 6.0),
                w,
                &rows,
                Some(2),
                Some(2),
                rtl,
            );
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn combobox_options() {
    board(
        "combobox",
        vec2(1240.0, 680.0),
        &[
            (
                "1  Field",
                "Typed inside the Well; the list under it filters as you type",
            ),
            (
                "2  Search in the list",
                "Closed it is a Select; open, the list has a search field at its top",
            ),
            (
                "3  Bare",
                "Open, what you type is written large on the panel, as the command palette",
            ),
        ],
        LANGS,
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            let typed = say(rtl, "Man", "א");
            let names: [&str; 3] = if rtl {
                ["אסיסטנט", "אלף", "אמטיקה"]
            } else {
                ["Manrope", "Mandali", "Manjari"]
            };
            let label_y = area.top() + 6.0;
            start_text(
                ui,
                area.left(),
                area.right(),
                label_y,
                rtl,
                say(rtl, "Font", "גופן"),
                TextStyle::Label,
                t.muted,
            );
            let field = Rect::from_min_size(
                pos2(area.left(), label_y + 16.0),
                vec2(area.width().min(300.0), 44.0),
            );
            let field = if rtl {
                field.translate(vec2(area.width() - field.width(), 0.0))
            } else {
                field
            };
            let rows: Vec<(Option<&str>, &str, Option<&str>)> =
                names.iter().map(|n| (None, *n, None)).collect();
            match k {
                0 => {
                    well(ui, look, field, "", rtl, true);
                    let at = start_text(
                        ui,
                        field.left() + 14.0,
                        field.right() - 14.0,
                        field.center().y,
                        rtl,
                        typed,
                        TextStyle::Body,
                        t.text,
                    );
                    cursor(ui, look, at, rtl);
                    menu_panel(
                        ui,
                        look,
                        pos2(field.left(), field.bottom() + 8.0),
                        field.width(),
                        &rows,
                        Some(0),
                        None,
                        rtl,
                    );
                }
                1 => {
                    well(ui, look, field, names[0], rtl, true);
                    let cx = if rtl {
                        field.left() + 23.0
                    } else {
                        field.right() - 23.0
                    };
                    icon(
                        ui,
                        "chevrons-vertical",
                        pos2(cx, field.center().y),
                        18.0,
                        t.muted,
                    );
                    let panel = menu_panel(
                        ui,
                        look,
                        pos2(field.left(), field.bottom() + 8.0),
                        field.width(),
                        &[(None, "", None), rows[0], rows[1], rows[2]],
                        Some(1),
                        None,
                        rtl,
                    );
                    let search = Rect::from_min_size(
                        panel.min + vec2(7.0, 6.0),
                        vec2(panel.width() - 14.0, 32.0),
                    );
                    hollow(ui, look, search, 10.0, t.well);
                    let (a, b) = span(search, rtl, 10.0, 16.0);
                    icon(
                        ui,
                        "search",
                        pos2((a + b) / 2.0, search.center().y),
                        15.0,
                        t.muted,
                    );
                    let (a, b) = span(search, rtl, 32.0, 0.0);
                    let at = start_text(
                        ui,
                        a,
                        b,
                        search.center().y,
                        rtl,
                        typed,
                        TextStyle::Label,
                        t.text,
                    );
                    cursor(ui, look, at, rtl);
                }
                _ => {
                    well(ui, look, field, names[0], rtl, false);
                    let panel = Rect::from_min_size(
                        pos2(field.left(), field.bottom() + 8.0),
                        vec2(field.width(), 166.0),
                    );
                    floating(ui, look, panel, 14.0, Role::Surface, 0.9);
                    let top = Rect::from_min_size(
                        panel.min + vec2(16.0, 10.0),
                        vec2(panel.width() - 32.0, 34.0),
                    );
                    let at = start_text(
                        ui,
                        top.left(),
                        top.right(),
                        top.center().y,
                        rtl,
                        typed,
                        TextStyle::Heading,
                        t.text,
                    );
                    cursor(ui, look, at, rtl);
                    ui.painter().line_segment(
                        [
                            pos2(panel.left() + 12.0, top.bottom() + 6.0),
                            pos2(panel.right() - 12.0, top.bottom() + 6.0),
                        ],
                        Stroke::new(1.0, t.line),
                    );
                    let mut y = top.bottom() + 14.0;
                    for (i, n) in names.iter().enumerate() {
                        let r = Rect::from_min_size(
                            pos2(panel.left() + 5.0, y),
                            vec2(panel.width() - 10.0, 34.0),
                        );
                        if i == 0 {
                            block(ui, r, 9.5, wash(look, t.surface));
                        }
                        start_text(
                            ui,
                            r.left() + 12.0,
                            r.right() - 12.0,
                            r.center().y,
                            rtl,
                            n,
                            TextStyle::Body,
                            t.text,
                        );
                        y += 36.0;
                    }
                }
            }
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn stepper_options() {
    board(
        "stepper",
        vec2(1240.0, 560.0),
        &[
            ("1  Ends", "Minus and plus inside the Well, one at each end"),
            (
                "2  Stack",
                "Small up and down chevrons at the far end of the Well",
            ),
            (
                "3  Beside",
                "The field, and two Secondary icon buttons next to it",
            ),
        ],
        LANGS,
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            let mut y = area.top() + 4.0;
            for (en, he, value) in [("Copies", "עותקים", "3"), ("Width", "רוחב", "240 px")]
            {
                start_text(
                    ui,
                    area.left(),
                    area.right(),
                    y + 6.0,
                    rtl,
                    say(rtl, en, he),
                    TextStyle::Label,
                    t.muted,
                );
                let w = if k == 2 { 120.0 } else { 170.0 };
                let (a, b) = span(area, rtl, 0.0, w);
                let field = Rect::from_x_y_ranges(a..=b, y + 22.0..=y + 66.0);
                hollow(ui, look, field, 13.2, t.well);
                let cy = field.center().y;
                match k {
                    0 => {
                        let (s, e) = if rtl {
                            (field.right() - 22.0, field.left() + 22.0)
                        } else {
                            (field.left() + 22.0, field.right() - 22.0)
                        };
                        block(
                            ui,
                            Rect::from_center_size(pos2(s, cy), vec2(30.0, 30.0)),
                            9.0,
                            wash(look, t.well),
                        );
                        block(
                            ui,
                            Rect::from_center_size(pos2(e, cy), vec2(30.0, 30.0)),
                            9.0,
                            wash(look, t.well),
                        );
                        icon(ui, "minus", pos2(s, cy), 16.0, t.text);
                        icon(ui, "plus", pos2(e, cy), 16.0, t.text);
                        text(
                            ui,
                            field.center(),
                            Align2::CENTER_CENTER,
                            value,
                            TextStyle::Body,
                            t.text,
                        );
                    }
                    1 => {
                        start_text(
                            ui,
                            field.left() + 14.0,
                            field.right() - 14.0,
                            cy,
                            rtl,
                            value,
                            TextStyle::Body,
                            t.text,
                        );
                        let x = if rtl {
                            field.left() + 18.0
                        } else {
                            field.right() - 18.0
                        };
                        let line_x = if rtl {
                            field.left() + 36.0
                        } else {
                            field.right() - 36.0
                        };
                        ui.painter().line_segment(
                            [
                                pos2(line_x, field.top() + 8.0),
                                pos2(line_x, field.bottom() - 8.0),
                            ],
                            Stroke::new(1.0, t.line),
                        );
                        icon(ui, "chevron-up", pos2(x, cy - 9.0), 13.0, t.muted);
                        icon(ui, "chevron-down", pos2(x, cy + 9.0), 13.0, t.muted);
                    }
                    _ => {
                        start_text(
                            ui,
                            field.left() + 14.0,
                            field.right() - 14.0,
                            cy,
                            rtl,
                            value,
                            TextStyle::Body,
                            t.text,
                        );
                        for (i, name) in ["minus", "plus"].iter().enumerate() {
                            let (a, b) = span(area, rtl, w + 8.0 + i as f32 * 52.0, 44.0);
                            let r = Rect::from_x_y_ranges(a..=b, field.top()..=field.bottom());
                            button(
                                ui,
                                r,
                                Button::new("").icon(name).role(ButtonRole::Secondary),
                                (k, rtl, i, en),
                            );
                        }
                    }
                }
                y += 92.0;
            }
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn range_options() {
    board(
        "range",
        vec2(1240.0, 460.0),
        &[
            (
                "1  Bar",
                "The Bar, two small handles, the fill between them",
            ),
            (
                "2  Bar with values",
                "As 1; while a handle is dragged, its value stands over it in Ink",
            ),
            (
                "3  Thin",
                "A thin hollow track, the fill between, two raised round knobs",
            ),
        ],
        LANGS,
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            let y = area.top() + 4.0;
            start_text(
                ui,
                area.left(),
                area.right(),
                y + 6.0,
                rtl,
                say(rtl, "Price", "מחיר"),
                TextStyle::Label,
                t.muted,
            );
            end_text(
                ui,
                area.left(),
                area.right(),
                y + 6.0,
                rtl,
                "₪40 – ₪120",
                TextStyle::Label,
                t.text,
            );
            let track_y = y + (if k == 1 { 72.0 } else { 44.0 });
            let (lo, hi) = (0.2, 0.6);
            let at = |f: f32| {
                if rtl {
                    area.right() - area.width() * f
                } else {
                    area.left() + area.width() * f
                }
            };
            let (x0, x1) = (at(lo).min(at(hi)), at(lo).max(at(hi)));
            if k == 2 {
                let track = Rect::from_x_y_ranges(
                    area.left()..=area.right(),
                    track_y - 3.0..=track_y + 3.0,
                );
                hollow(ui, look, track, 3.0, t.well);
                block(
                    ui,
                    Rect::from_x_y_ranges(x0..=x1, track_y - 3.0..=track_y + 3.0),
                    3.0,
                    t.accent,
                );
                for x in [x0, x1] {
                    let knob = Rect::from_center_size(pos2(x, track_y), vec2(22.0, 22.0));
                    floating(ui, look, knob, 11.0, Role::Raised, 0.2);
                    block(ui, knob, 11.0, Color32::WHITE);
                }
            } else {
                let track = Rect::from_x_y_ranges(
                    area.left()..=area.right(),
                    track_y - 16.0..=track_y + 16.0,
                );
                hollow(ui, look, track, 10.0, t.well);
                let fill = Rect::from_x_y_ranges(x0..=x1, track.top() + 4.0..=track.bottom() - 4.0);
                block(ui, fill, 7.0, t.accent);
                for x in [x0 + 7.0, x1 - 7.0] {
                    block(
                        ui,
                        Rect::from_center_size(pos2(x, track_y), vec2(3.0, 14.0)),
                        1.5,
                        t.on_accent,
                    );
                }
                if k == 1 {
                    let bubble = Rect::from_center_size(
                        pos2(x1 - 7.0, track.top() - 22.0),
                        vec2(52.0, 26.0),
                    );
                    floating(ui, look, bubble, 8.0, Role::Surface, 0.5);
                    block(ui, bubble, 8.0, t.text);
                    text(
                        ui,
                        bubble.center(),
                        Align2::CENTER_CENTER,
                        if rtl { "₪40" } else { "₪120" },
                        TextStyle::Label,
                        t.bg,
                    );
                }
            }
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn tags_options() {
    board(
        "tags",
        vec2(1240.0, 600.0),
        &[
            (
                "1  Solid",
                "Solid chips in the accent, inside the Well, the typing after them",
            ),
            (
                "2  Soft",
                "Quiet chips of the Well's own colour, inside the Well",
            ),
            ("3  Under", "The field alone; the chips in a row under it"),
        ],
        LANGS,
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            let tags: [&str; 3] = if rtl {
                ["טכנו", "האוס", "אמביינט"]
            } else {
                ["Techno", "House", "Ambient"]
            };
            let y = area.top() + 4.0;
            start_text(
                ui,
                area.left(),
                area.right(),
                y + 6.0,
                rtl,
                say(rtl, "Genres", "ז'אנרים"),
                TextStyle::Label,
                t.muted,
            );
            let field = Rect::from_min_size(
                pos2(area.left(), y + 22.0),
                vec2(area.width(), if k == 2 { 44.0 } else { 84.0 }),
            );
            well(ui, look, field, "", rtl, true);
            let (solid_fill, solid_ink) = tone_colours(look, Tone::Accent);
            let soft_fill = mix(t.well, t.text, 0.12);
            let (plain_fill, plain_ink) = tone_colours(look, Tone::Plain);
            let (fill, ink) = match k {
                0 => (solid_fill, solid_ink),
                1 => (soft_fill, t.text),
                _ => (plain_fill, plain_ink),
            };
            let row_top = if k == 2 {
                field.bottom() + 10.0
            } else {
                field.top() + 8.0
            };
            let mut from = if k == 2 { 0.0 } else { 8.0 };
            let mut line = 0.0;
            let room = if k == 2 { area } else { field };
            for tag in tags {
                let w = 46.0 + 8.0 * tag.chars().count() as f32;
                if from + w > room.width() - 8.0 {
                    from = if k == 2 { 0.0 } else { 8.0 };
                    line += 34.0;
                }
                let (a, b) = span(room, rtl, from, w);
                let chip = Rect::from_x_y_ranges(a..=b, row_top + line..=row_top + line + 28.0);
                block(ui, chip, 14.0, fill);
                let (ta, tb) = span(chip, rtl, 12.0, 0.0);
                start_text(ui, ta, tb, chip.center().y, rtl, tag, TextStyle::Label, ink);
                let (ca, cb) = span(chip, rtl, w - 22.0, 14.0);
                icon(
                    ui,
                    "close",
                    pos2((ca + cb) / 2.0, chip.center().y),
                    12.0,
                    ink.gamma_multiply(0.75),
                );
                from += w + 6.0;
            }
            let typing = say(rtl, "Dis", "דיס");
            if k == 2 {
                let at = start_text(
                    ui,
                    field.left() + 14.0,
                    field.right() - 14.0,
                    field.center().y,
                    rtl,
                    typing,
                    TextStyle::Body,
                    t.text,
                );
                cursor(ui, look, at, rtl);
            } else {
                let (a, b) = span(field, rtl, from + 4.0, 0.0);
                let at = start_text(
                    ui,
                    a,
                    b,
                    row_top + line + 14.0,
                    rtl,
                    typing,
                    TextStyle::Body,
                    t.text,
                );
                cursor(ui, look, at, rtl);
            }
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn drop_options() {
    board(
        "drop",
        vec2(1240.0, 720.0),
        &[
            (
                "1  Dashed",
                "A dashed hollow with an icon; a file over it turns the dashes to the accent",
            ),
            (
                "2  Well",
                "A Well with an icon tile; a file over it lights the accent edge",
            ),
            (
                "3  The page",
                "Any file over the window dims it, and a big card says where it goes",
            ),
        ],
        ["At rest", "A file over it (in Hebrew)"],
        |ui, look, k, area, over| {
            let t = look.tokens;
            let rtl = over;
            let zone = Rect::from_min_size(area.min, vec2(area.width(), area.height().min(190.0)));
            let accent = accent_text(look);
            match k {
                0 => {
                    hollow(
                        ui,
                        look,
                        zone,
                        18.0,
                        if over {
                            mix(t.well, t.accent, 0.08)
                        } else {
                            t.well
                        },
                    );
                    let pts = outline(zone.shrink(3.0), 15.0, look.softness);
                    let mut closed = pts.clone();
                    closed.push(pts[0]);
                    let colour = if over { accent } else { t.muted };
                    ui.painter().extend(Shape::dashed_line(
                        &closed,
                        Stroke::new(1.5, colour),
                        7.0,
                        5.0,
                    ));
                    icon(ui, "upload", zone.center() - vec2(0.0, 26.0), 28.0, colour);
                }
                1 => {
                    hollow(ui, look, zone, 18.0, t.well);
                    if over {
                        edge(ui, look, zone, 18.0, focus_colour(look), 1.5);
                    }
                    let tile =
                        Rect::from_center_size(zone.center() - vec2(0.0, 26.0), vec2(48.0, 48.0));
                    block(
                        ui,
                        tile,
                        14.0,
                        mix(t.surface, t.accent, 0.12 + 0.12 * look.night),
                    );
                    icon(ui, "upload", tile.center(), 24.0, accent);
                }
                _ => {
                    page(ui, look, area);
                    if over {
                        scrim(ui, look, area);
                        let card =
                            Rect::from_center_size(area.center(), vec2(area.width() * 0.7, 150.0));
                        floating(ui, look, card, 22.0, Role::Surface, 1.2);
                        icon(ui, "upload", card.center() - vec2(0.0, 26.0), 30.0, accent);
                        text(
                            ui,
                            card.center() + vec2(0.0, 18.0),
                            Align2::CENTER_CENTER,
                            "שחררו כדי להוסיף",
                            TextStyle::Heading,
                            t.text,
                        );
                        text(
                            ui,
                            card.center() + vec2(0.0, 44.0),
                            Align2::CENTER_CENTER,
                            "לתיקייה ״מופעים״",
                            TextStyle::Label,
                            t.muted,
                        );
                    }
                    return;
                }
            }
            let line = if over {
                say(rtl, "Drop to add", "שחררו כדי להוסיף")
            } else {
                say(rtl, "Drop files here", "גררו קבצים לכאן")
            };
            text(
                ui,
                zone.center() + vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                line,
                TextStyle::Body,
                t.text,
            );
            if !over {
                text(
                    ui,
                    zone.center() + vec2(0.0, 36.0),
                    Align2::CENTER_CENTER,
                    say(rtl, "or choose files", "או בחרו קבצים"),
                    TextStyle::Label,
                    accent,
                );
            }
        },
    );
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn shortcut_options() {
    board(
        "shortcut",
        vec2(1240.0, 560.0),
        &[
            ("1  Chips", "The keys as quiet chips in a Well"),
            ("2  Keycaps", "The keys as small raised keycaps in a Well"),
            (
                "3  Plain",
                "The keys written plainly; a pulsing dot while it listens",
            ),
        ],
        ["Recorded", "Listening (in Hebrew)"],
        |ui, look, k, area, listening| {
            let t = look.tokens;
            let rtl = listening;
            let y = area.top() + 4.0;
            start_text(
                ui,
                area.left(),
                area.right(),
                y + 6.0,
                rtl,
                say(rtl, "Play and pause", "ניגון והשהיה"),
                TextStyle::Label,
                t.muted,
            );
            let w = area.width().min(280.0);
            let (a, b) = span(area, rtl, 0.0, w);
            let field = Rect::from_x_y_ranges(a..=b, y + 22.0..=y + 66.0);
            well(ui, look, field, "", rtl, listening);
            let cy = field.center().y;
            if listening {
                let (a, b) = span(field, rtl, 14.0, 0.0);
                let at = start_text(
                    ui,
                    a,
                    b,
                    cy,
                    rtl,
                    "הקישו צירוף מקשים…",
                    TextStyle::Body,
                    t.muted,
                );
                if k == 2 {
                    let x = if rtl {
                        at.left() - 14.0
                    } else {
                        at.right() + 14.0
                    };
                    block(
                        ui,
                        Rect::from_center_size(pos2(x, cy), vec2(8.0, 8.0)),
                        4.0,
                        Color32::from_rgb(0xee, 0x60, 0x55),
                    );
                }
                return;
            }
            // Keys read left to right in any language.
            let mut x = field.left() + 12.0;
            for key in ["⌘", "Shift", "P"] {
                let kw = if key == "⌘" {
                    26.0
                } else {
                    14.0 + 8.0 * key.len() as f32
                };
                let r = Rect::from_min_size(pos2(x, cy - 13.0), vec2(kw, 26.0));
                match k {
                    0 => block(ui, r, 7.0, mix(t.well, t.text, 0.12)),
                    1 => {
                        floating(ui, look, r, 7.0, Role::Raised, 0.15);
                    }
                    _ => {}
                }
                if key == "⌘" {
                    icon(ui, "command", r.center(), 13.0, t.text);
                } else {
                    text(
                        ui,
                        r.center(),
                        Align2::CENTER_CENTER,
                        key,
                        TextStyle::Label,
                        t.text,
                    );
                }
                x += kw + if k == 2 { 2.0 } else { 6.0 };
            }
            icon(ui, "close", pos2(field.right() - 20.0, cy), 14.0, t.muted);
        },
    );
}

/// Mac window buttons at the left of `strip`'s middle line.
fn lights(ui: &Ui, left: f32, y: f32) {
    for (i, c) in [0xff5f57u32, 0xfebc2e, 0x28c840].iter().enumerate() {
        let colour = Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8);
        block(
            ui,
            Rect::from_center_size(pos2(left + 7.0 + i as f32 * 20.0, y), vec2(12.0, 12.0)),
            6.0,
            colour,
        );
    }
}

/// Windows' minimise, maximise and close from `x` (their left end), 46 apart; mirrored
/// (close first) in a right-to-left app, as Windows draws them.
fn caption_buttons(ui: &Ui, look: &Look, x: f32, y: f32, rtl: bool) {
    let ink = look.tokens.text;
    let s = Stroke::new(1.0, ink);
    let (min_x, close_x) = if rtl {
        (x + 115.0, x + 23.0)
    } else {
        (x + 23.0, x + 115.0)
    };
    ui.painter()
        .line_segment([pos2(min_x - 5.0, y), pos2(min_x + 5.0, y)], s);
    ui.painter().rect_stroke(
        Rect::from_center_size(pos2(x + 69.0, y), vec2(10.0, 10.0)),
        1.0,
        s,
        egui::StrokeKind::Inside,
    );
    icon(ui, "close", pos2(close_x, y), 14.0, ink);
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn frame_options() {
    board(
        "frame",
        vec2(1240.0, 760.0),
        &[
            (
                "1  Plain",
                "A title strip that is part of the page, set off by a fine line",
            ),
            (
                "2  Unified",
                "No strip: the page's toolbar is the title bar",
            ),
            (
                "3  Floating",
                "The window's own corner and shadow; the sidebar an inset panel",
            ),
        ],
        ["Mac, English", "Windows, Hebrew"],
        |ui, look, k, area, rtl| {
            let t = look.tokens;
            let win = area.shrink(4.0);
            if k == 2 {
                floating(ui, look, win, 14.0, Role::Surface, 0.8);
                block(ui, win, 14.0, t.bg);
            } else {
                block(ui, win, 10.0, t.bg);
                edge(ui, look, win, 10.0, t.line, 1.0);
            }
            let mac = !rtl;
            let title = say(rtl, "Friday night — Noctiluca", "ערב שישי — Noctiluca");
            let strip_h = if k == 1 { 0.0 } else { 34.0 };
            let y = win.top() + 17.0;
            if k != 1 {
                text(
                    ui,
                    pos2(win.center().x, y),
                    Align2::CENTER_CENTER,
                    title,
                    TextStyle::Label,
                    t.muted,
                );
                if k == 0 {
                    ui.painter().line_segment(
                        [
                            pos2(win.left(), win.top() + strip_h),
                            pos2(win.right(), win.top() + strip_h),
                        ],
                        Stroke::new(1.0, t.line),
                    );
                }
            }
            // The window's buttons: the Mac's at the left in any language; Windows' at the right,
            // and at the left in a right-to-left app, as Windows mirrors them.
            let body =
                Rect::from_x_y_ranges(win.left()..=win.right(), win.top() + strip_h..=win.bottom());
            let side_w = 92.0;
            let (sa, sb) = span(body, rtl, 0.0, side_w);
            let side = if k == 2 {
                let r = Rect::from_x_y_ranges(sa..=sb, body.top() + 8.0..=body.bottom() - 8.0)
                    .translate(vec2(if rtl { -8.0 } else { 8.0 }, 0.0));
                surface(ui, look, r, 12.0, Role::Surface, 0.2);
                r
            } else {
                let r = Rect::from_x_y_ranges(sa..=sb, body.top()..=body.bottom());
                let lx = if rtl { r.left() } else { r.right() };
                ui.painter().line_segment(
                    [pos2(lx, r.top()), pos2(lx, r.bottom())],
                    Stroke::new(1.0, t.line),
                );
                r
            };
            let mut ry = side.top() + if k == 1 { 40.0 } else { 14.0 };
            for (i, (en, he)) in [
                ("Shows", "מופעים"),
                ("Scenes", "סצנות"),
                ("Lights", "פנסים"),
            ]
            .iter()
            .enumerate()
            {
                let row = Rect::from_min_size(
                    pos2(side.left() + 6.0, ry),
                    vec2(side.width() - 12.0, 26.0),
                );
                if i == 0 {
                    floating(ui, look, row, 8.0, Role::Raised, 0.1);
                }
                start_text(
                    ui,
                    row.left() + 8.0,
                    row.right() - 8.0,
                    row.center().y,
                    rtl,
                    say(rtl, en, he),
                    TextStyle::Caption,
                    t.text,
                );
                ry += 30.0;
            }
            let (wa, wb) = span(body, rtl, side_w + 10.0, body.width() - side_w - 20.0);
            let bar_top = if k == 1 {
                win.top() + 6.0
            } else {
                body.top() + 8.0
            };
            let mut bar = Rect::from_x_y_ranges(wa..=wb, bar_top..=bar_top + 30.0);
            if k == 1 && !mac {
                // (Windows' buttons share the toolbar's row, at the window's far edge.)
                bar.min.x += 140.0;
            }
            floating(ui, look, bar, 10.0, Role::Surface, 0.5);
            let (ba, bb) = span(bar, rtl, 10.0, 0.0);
            let crumb = if k == 1 {
                title
            } else {
                say(rtl, "Shows  ›  Friday night", "מופעים  ›  ערב שישי")
            };
            start_text(
                ui,
                ba,
                bb,
                bar.center().y,
                rtl,
                crumb,
                TextStyle::Caption,
                t.text,
            );
            // Where the buttons go.
            let by = if k == 1 { bar.center().y } else { y };
            if mac {
                lights(ui, win.left() + 10.0, by);
            } else {
                caption_buttons(ui, look, win.left() - 6.0, by, rtl);
            }
        },
    );
}
