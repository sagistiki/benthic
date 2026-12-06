//! Option boards for Sagi: the skeleton, and success and failure. Not part of the kit until he picks.
//! `cargo test -p photophore-gallery --test options_1e -- --ignored` writes `options/*.png`.

use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Ui, Vec2, pos2, vec2,
};
use egui_kittest::Harness;
use photophore::icon::Icon;
use photophore::palette::mix;
use photophore::shape::{Softness, outline};
use photophore::surface::{Role, surface};
use photophore::theme::{Look, Mode, Theme};
use photophore::widgets::{Button, ButtonRole, hollow};

fn write(name: &str, size: Vec2, draw: impl Fn(&mut Ui, &Look) + Clone + 'static) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("options");
    std::fs::create_dir_all(&dir).expect("options dir");
    for (mode, suffix) in [(Mode::Dark, "night"), (Mode::Light, "day")] {
        let draw = draw.clone();
        let mut harness = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(2.0)
            // (A board, not the kit: its mark-only buttons are drawings of a moment.)
            .with_accessibility_check(false)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                draw(ui, &look);
            });
        harness.run_steps(3);
        let image = harness.render().expect("render");
        image
            .save(dir.join(format!("{name}_{suffix}.png")))
            .expect("save");
    }
}

fn words(ui: &Ui, at: Pos2, anchor: Align2, text: &str, size: f32, strong: bool, colour: Color32) {
    let family = if strong {
        photophore::text::TextStyle::Label
    } else {
        photophore::text::TextStyle::Body
    }
    .font_id()
    .family;
    ui.painter()
        .text(at, anchor, text, FontId::new(size, family), colour);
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

/// A caption wrapped to its column.
fn caption(ui: &Ui, at: Pos2, text: &str, width: f32, colour: Color32) {
    let galley = ui
        .painter()
        .layout(text.to_owned(), FontId::proportional(10.5), colour, width);
    ui.painter().galley(at, galley, colour);
}

/// The kit's Soft sheen across `over`, caught as it crosses (a still picture of it).
fn band(ui: &Ui, over: Rect, _at: f32, _peak: f32) {
    photophore::feedback::sheen(ui.painter(), over, 0.45, false);
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn skeleton_options() {
    write("skeleton", vec2(1000.0, 520.0), |ui, look| {
        let t = look.tokens;
        let names = [
            (
                "1  Wash",
                "Blocks in a soft grey; one slow band of light crosses all of them together",
            ),
            (
                "2  Pulse",
                "The blocks breathe between two greys, 1.6 s a breath (shown mid-breath: the top rows dark, the rest light)",
            ),
            (
                "3  Hollow",
                "The blocks as small hollows in the page, still",
            ),
            (
                "4  Lines",
                "Only the lines of text, as fine round bars, light running along each",
            ),
        ];
        let col = 230.0;
        for (k, (name, what)) in names.into_iter().enumerate() {
            let x = 24.0 + k as f32 * (col + 14.0);
            words(
                ui,
                pos2(x, 20.0),
                Align2::LEFT_TOP,
                name,
                16.0,
                true,
                t.text,
            );
            caption(ui, pos2(x, 44.0), what, col, t.muted);
            // A list row and a card, as they would wait for their content.
            let card = Rect::from_min_size(pos2(x, 96.0), vec2(col, 380.0));
            surface(ui, look, card, 20.0, Role::Surface, 0.3);
            let base = mix(t.surface, t.text, 0.08);
            let light = mix(t.surface, t.text, 0.04);
            let mut shapes: Vec<(Rect, f32)> = Vec::new();
            let mut y = card.top() + 20.0;
            for _ in 0..2 {
                shapes.push((
                    Rect::from_center_size(pos2(card.left() + 38.0, y + 18.0), vec2(36.0, 36.0)),
                    18.0,
                ));
                shapes.push((
                    Rect::from_min_size(pos2(card.left() + 68.0, y + 4.0), vec2(90.0, 12.0)),
                    6.0,
                ));
                shapes.push((
                    Rect::from_min_size(pos2(card.left() + 68.0, y + 22.0), vec2(130.0, 10.0)),
                    5.0,
                ));
                y += 56.0;
            }
            shapes.push((
                Rect::from_min_size(pos2(card.left() + 20.0, y + 6.0), vec2(col - 40.0, 110.0)),
                14.0,
            ));
            y += 130.0;
            for w in [0.9, 0.75, 0.6] {
                shapes.push((
                    Rect::from_min_size(pos2(card.left() + 20.0, y), vec2((col - 40.0) * w, 10.0)),
                    5.0,
                ));
                y += 20.0;
            }
            match k {
                0 => {
                    for (r, rad) in &shapes {
                        block(ui, *r, *rad, base);
                    }
                    for (r, _) in &shapes {
                        band(ui, *r, 0.45, 0.22 + 0.1 * look.night);
                    }
                }
                1 => {
                    for (i, (r, rad)) in shapes.iter().enumerate() {
                        block(ui, *r, *rad, if i < 6 { base } else { light });
                    }
                }
                2 => {
                    for (r, rad) in &shapes {
                        hollow(ui, look, *r, *rad, t.well);
                    }
                }
                _ => {
                    for (r, _) in shapes.iter().filter(|(r, _)| r.height() <= 12.0) {
                        let thin = Rect::from_center_size(r.center(), vec2(r.width(), 6.0));
                        block(ui, thin, 3.0, base);
                        band(ui, thin, 0.35, 0.35);
                    }
                }
            }
        }
    });
}

/// A field drawn as the Well, with an edge of `edge` (or none) and a note under it.
fn field(
    ui: &Ui,
    look: &Look,
    rect: Rect,
    text: &str,
    edge: Option<(Color32, f32)>,
    tint: Option<(Color32, f32)>,
    note: Option<(&str, Color32, &str)>,
) {
    let t = look.tokens;
    let fill = tint.map_or(t.well, |(c, a)| mix(t.well, c, a));
    hollow(ui, look, rect, 13.2, fill);
    if let Some((c, w)) = edge {
        ui.painter().add(Shape::closed_line(
            outline(rect.shrink(w / 2.0), 13.2 - w / 2.0, look.softness),
            Stroke::new(w, c),
        ));
    }
    words(
        ui,
        pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        14.0,
        false,
        t.text,
    );
    if let Some((note, c, icon)) = note {
        Icon::new(icon).paint(
            ui,
            Rect::from_center_size(
                pos2(rect.left() + 7.0, rect.bottom() + 15.0),
                vec2(14.0, 14.0),
            ),
            c,
        );
        words(
            ui,
            pos2(rect.left() + 19.0, rect.bottom() + 15.0),
            Align2::LEFT_CENTER,
            note,
            11.5,
            false,
            c,
        );
    }
}

#[test]
#[ignore = "writes option boards for Sagi"]
fn states_options() {
    write("states", vec2(1240.0, 640.0), |ui, look| {
        let t = look.tokens;
        let green = mix(
            mix(Color32::from_rgb(0x60, 0xd3, 0x94), Color32::BLACK, 0.42),
            Color32::from_rgb(0x60, 0xd3, 0x94),
            look.night,
        );
        let red = mix(
            mix(Color32::from_rgb(0xee, 0x60, 0x55), Color32::BLACK, 0.25),
            mix(Color32::from_rgb(0xee, 0x60, 0x55), Color32::WHITE, 0.18),
            look.night,
        );
        let looks = [
            (
                "1  Mark",
                "The button's label becomes a mark for 1.2 s; the field's edge and a note say it",
            ),
            (
                "2  Tint",
                "The plate washes toward green or red and back; the field's well tints",
            ),
            (
                "3  Shake",
                "Failure shakes the control 3 times, 4 points; success lifts it a little; a note under the field",
            ),
        ];
        let col = 392.0;
        let frames = ["before", "as it happens", "after"];
        for (k, (name, what)) in looks.into_iter().enumerate() {
            let x0 = 24.0 + k as f32 * (col + 18.0);
            words(
                ui,
                pos2(x0, 20.0),
                Align2::LEFT_TOP,
                name,
                16.0,
                true,
                t.text,
            );
            caption(ui, pos2(x0, 44.0), what, col, t.muted);
            for (f, frame) in frames.iter().enumerate() {
                ui.painter().text(
                    pos2(x0 + f as f32 * 130.0, 76.0),
                    Align2::LEFT_TOP,
                    *frame,
                    FontId::proportional(10.0),
                    t.muted,
                );
            }
            for (row, good) in [(0, true), (1, false)] {
                let y = 100.0 + row as f32 * 64.0;
                for f in 0..3 {
                    let at = Rect::from_min_size(pos2(x0 + f as f32 * 130.0, y), vec2(118.0, 44.0));
                    let during = f == 1;
                    let (dx, scale) = match (k, during, good) {
                        (2, true, false) => (4.0, 1.0),
                        (2, true, true) => (0.0, 1.03),
                        _ => (0.0, 1.0),
                    };
                    let rect =
                        Rect::from_center_size(at.center() + vec2(dx, 0.0), at.size() * scale);
                    let mut piece = match (k, during, good) {
                        (0, true, true) => Button::new("").icon("check"),
                        (0, true, false) => Button::danger("").icon("close"),
                        _ => Button::new(if f == 2 && good { "Saved" } else { "Save" }),
                    };
                    if k == 1 && during {
                        // (The words are drawn over the tint below.)
                        piece = Button::new("").role(ButtonRole::Primary);
                    }
                    let id = egui::Id::unique(("states", k, row, f));
                    use photophore::layout::Piece;
                    let _ = piece.measure(ui, id, rect.size());
                    piece.show(ui, id, rect);
                    if k == 1 && during {
                        let c = if good { green } else { red };
                        ui.painter().add(Shape::convex_polygon(
                            outline(rect, rect.height() * 0.3, look.softness),
                            c.gamma_multiply(0.55),
                            Stroke::NONE,
                        ));
                        words(
                            ui,
                            rect.center(),
                            Align2::CENTER_CENTER,
                            if good { "Saved" } else { "Failed" },
                            14.5,
                            true,
                            Color32::WHITE,
                        );
                    }
                    if k == 2 && during && !good {
                        for ghost in [-1.0, 1.0] {
                            ui.painter().add(Shape::closed_line(
                                outline(
                                    rect.translate(vec2(ghost * 4.0, 0.0)),
                                    13.2,
                                    look.softness,
                                ),
                                Stroke::new(1.0, t.muted.gamma_multiply(0.4)),
                            ));
                        }
                    }
                }
            }
            for (row, good) in [(0, true), (1, false)] {
                let y = 250.0 + row as f32 * 110.0;
                for f in 0..3 {
                    let rect =
                        Rect::from_min_size(pos2(x0 + f as f32 * 130.0, y), vec2(118.0, 44.0));
                    let c = if good { green } else { red };
                    let (edge, tint, note) = match (k, f) {
                        (_, 0) => (None, None, None),
                        (0, _) | (2, _) => (
                            Some((c, 1.5)),
                            None,
                            Some((
                                if good { "Saved" } else { "Too short" },
                                c,
                                if good { "success" } else { "warning" },
                            )),
                        ),
                        (1, 1) => (None, Some((c, 0.28)), None),
                        _ => (
                            None,
                            Some((c, 0.08)),
                            Some((
                                if good { "Saved" } else { "Too short" },
                                c,
                                if good { "success" } else { "warning" },
                            )),
                        ),
                    };
                    let rect = if k == 2 && f == 1 && !good {
                        rect.translate(vec2(4.0, 0.0))
                    } else {
                        rect
                    };
                    field(ui, look, rect, "Friday", edge, tint, note);
                }
            }
            ui.painter().text(
                pos2(x0, 232.0),
                Align2::LEFT_TOP,
                "A field: success above, failure below",
                FontId::proportional(10.0),
                t.muted,
            );
        }
        ui.painter().text(pos2(24.0, 600.0), Align2::LEFT_TOP, "Buttons: success (row 1) and failure (row 2). The moving frames show the middle of the motion.", FontId::proportional(10.5), t.muted);
    });
}
