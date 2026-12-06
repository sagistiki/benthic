//! Setting a line in reading order.

use egui::{Align2, Color32, Context, RawInput, pos2, vec2};
use egui_kittest::Harness;
use photophore::palette::Scheme;
use photophore::text::{TextStyle, draw_runs, install_fonts, paint_text, set_line, visual_map};

fn ready() -> Context {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut out = ctx.run_ui(RawInput::default(), |_| {});
    out.textures_delta.clear();
    ctx
}

/// The letters of a laid-out row, left to right, leaving out the empty tails epaint adds.
fn drawn(ctx: &Context, text: &str) -> Vec<char> {
    let galley = ctx.fonts_mut(|f| {
        f.layout_no_wrap(text.to_owned(), TextStyle::Body.font_id(), Color32::WHITE)
    });
    galley.rows[0]
        .glyphs
        .iter()
        .filter(|g| g.advance_width > 0.0)
        .map(|g| g.chr)
        .collect()
}

#[test]
fn egui_sets_a_hebrew_word_from_the_right_by_itself() {
    let ctx = ready();
    let hebrew = drawn(&ctx, "שלום");
    assert_eq!(hebrew.first(), Some(&'ם'));
    assert_eq!(hebrew.last(), Some(&'ש'));
    assert_eq!(drawn(&ctx, "abc").first(), Some(&'a'));
}

#[test]
fn runs_of_a_mixed_line() {
    let line = "שלום abc";
    let runs = draw_runs(line, &visual_map(line, None));
    assert_eq!(
        runs.iter()
            .map(|r| (r.text.as_str(), r.hebrew))
            .collect::<Vec<_>>(),
        [("abc ", false), ("שלום", true)]
    );
    assert_eq!(runs[1].places, [3, 2, 1, 0]);
}

#[test]
fn brackets_are_turned_and_steering_marks_are_not_drawn() {
    let line = "\u{200F}(abc)";
    let runs = draw_runs(line, &visual_map(line, None));
    let text: String = runs.iter().map(|r| r.text.as_str()).collect();
    assert!(!text.contains('\u{200F}'));
    // the mark still has its place
    assert_eq!(runs.iter().map(|r| r.places.len()).sum::<usize>(), 6);
    let line = "(שלום)";
    let runs = draw_runs(line, &visual_map(line, None));
    // the typed ')' is drawn first, turned
    assert_eq!(runs.first().unwrap().text, "(");
    assert_eq!(runs.last().unwrap().text, ")");
}

#[test]
fn a_set_line_puts_the_latin_left_of_the_hebrew() {
    let ctx = ready();
    let set = set_line(
        &ctx,
        "שלום abc",
        &TextStyle::Body.font_id(),
        Color32::WHITE,
        None,
    );
    assert!(set.map.from_right);
    assert_eq!(set.runs.len(), 2);
    let (x0, first) = &set.runs[0];
    let (x1, second) = &set.runs[1];
    assert_eq!(first.text(), "abc ");
    assert_eq!(*x0, 0.0);
    assert_eq!(second.text(), "שלום");
    assert_eq!(*x1, first.size().x);
    assert_eq!(set.width, first.size().x + second.size().x);
    assert!(set.height > 0.0);
}

const SPECIMEN: [&str; 9] = [
    "Hello, world",
    "שלום עולם",
    "שלום world",
    "Hello עולם 123",
    "המחיר הוא 120 ₪ (כולל מע״מ)",
    "שָׁלוֹם עֲלֵיכֶם",
    "Rust 1.95 ו-egui 0.38",
    "\u{200F}(טקסט)",
    "a\u{2067}שלום\u{2069}b",
];

#[test]
fn every_line_of_the_specimen() {
    let tokens = Scheme::BLUE.tokens(true);
    let mut harness = Harness::builder()
        .with_size(vec2(440.0, 320.0))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui(move |ui| {
            install_fonts(ui.ctx());
            let full = ui.max_rect();
            ui.painter().rect_filled(full, 0.0, tokens.bg);
            let mut y = full.top() + 16.0;
            for line in SPECIMEN {
                let right = visual_map(line, None).from_right;
                let (x, anchor) = if right {
                    (full.right() - 20.0, Align2::RIGHT_TOP)
                } else {
                    (full.left() + 20.0, Align2::LEFT_TOP)
                };
                let took = paint_text(
                    ui.painter(),
                    pos2(x, y),
                    anchor,
                    line,
                    TextStyle::Body,
                    tokens.text,
                );
                y = took.bottom() + 12.0;
            }
        });
    harness.run();
    harness.snapshot("text_lines_night");
}

#[test]
fn a_space_between_hebrew_words_paints_no_broken_shape() {
    let ctx = ready();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        paint_text(
            ui.painter(),
            pos2(300.0, 20.0),
            Align2::RIGHT_TOP,
            "שלום עולם יפה",
            TextStyle::Body,
            Color32::WHITE,
        );
    });
    out.textures_delta.clear();
    assert!(!out.shapes.is_empty());
    for shape in &out.shapes {
        let r = shape.shape.visual_bounding_rect();
        let coords = [r.min.x, r.min.y, r.max.x, r.max.y];
        assert!(
            !coords.iter().any(|v| v.is_nan()),
            "{r:?} of {:?}",
            shape.shape
        );
    }
}

/// The letters drawn by a set line, left to right, without epaint's empty tails.
fn drawn_line(ctx: &Context, line: &str) -> Vec<char> {
    let set = set_line(ctx, line, &TextStyle::Body.font_id(), Color32::WHITE, None);
    let mut glyphs: Vec<(f32, char)> = set
        .runs
        .iter()
        .flat_map(|(x, g)| {
            g.rows
                .iter()
                .flat_map(|r| r.glyphs.iter())
                .filter(|gl| gl.advance_width > 0.0)
                .map(move |gl| (x + gl.pos.x, gl.chr))
                .collect::<Vec<_>>()
        })
        .collect();
    glyphs.sort_by(|a, b| a.0.total_cmp(&b.0));
    glyphs.into_iter().map(|(_, c)| c).collect()
}

#[test]
fn the_arabic_letter_mark_is_not_drawn() {
    let ctx = ready();
    let line = "ב\u{061C}ב";
    let runs = draw_runs(line, &visual_map(line, None));
    assert!(
        runs.iter().all(|r| !r.text.contains('\u{061C}')),
        "{runs:?}"
    );
    let with = set_line(&ctx, line, &TextStyle::Body.font_id(), Color32::WHITE, None).width;
    let without = set_line(&ctx, "בב", &TextStyle::Body.font_id(), Color32::WHITE, None).width;
    assert!((with - without).abs() < 0.5, "{with} vs {without}");
}

#[test]
fn a_hebrew_stretch_under_an_override_is_drawn_as_overridden() {
    let ctx = ready();
    // forced left to right: the letters stand in the order typed, from the left
    assert_eq!(
        drawn_line(&ctx, "\u{202D}שלום\u{202C}"),
        ['ש', 'ל', 'ו', 'ם']
    );
    // and without the override, as read
    assert_eq!(drawn_line(&ctx, "שלום"), ['ם', 'ו', 'ל', 'ש']);
}
