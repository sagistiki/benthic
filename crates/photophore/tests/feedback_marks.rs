//! Success and failure, as Mark: a button's label becomes a mark for 1.2 s; a field's edge
//! and a note under it say how it went.

use egui::epaint::ClippedShape;
use egui::{Color32, Context, Pos2, RawInput, Rect, Response, Shape, Ui, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photophore::feedback::{Outcome, mark};
use photophore::layout::Piece;
use photophore::record;
use photophore::text::{TextField, install_fonts};
use photophore::theme::{Direction, Theme};
use photophore::widgets::{Button, ButtonRole};

struct Page {
    ctx: Context,
    time: f64,
}

impl Page {
    fn new(theme: Theme) -> Self {
        let ctx = Context::default();
        install_fonts(&ctx);
        photophore::install(&ctx, theme);
        Self { ctx, time: 0.0 }
    }
    fn frame(&mut self, add: impl FnOnce(&mut Ui) -> Response) -> (Response, Vec<ClippedShape>) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut add = Some(add);
        let mut got = None;
        let mut out = self
            .ctx
            .run_ui(input, |ui| got = Some((add.take().unwrap())(ui)));
        out.textures_delta.clear();
        (got.expect("drawn"), out.shapes)
    }
}

fn has_text(shapes: &[ClippedShape]) -> bool {
    fn walk(s: &Shape) -> bool {
        match s {
            Shape::Text(_) => true,
            Shape::Vec(v) => v.iter().any(walk),
            _ => false,
        }
    }
    shapes.iter().any(|c| walk(&c.shape))
}

fn reddish(c: Color32) -> bool {
    c.a() > 200 && c.r() > 180 && (c.r() as f32) > 1.6 * c.g() as f32
}

fn greenish(c: Color32) -> bool {
    c.a() > 200 && (c.g() as f32) > 1.2 * c.r() as f32
}

/// Every fill and stroke colour painted.
fn colours(shapes: &[ClippedShape]) -> Vec<(Color32, f32)> {
    fn walk(s: &Shape, out: &mut Vec<(Color32, f32)>) {
        match s {
            Shape::Path(p) => {
                out.push((p.fill, 0.0));
                if let egui::epaint::PathStroke {
                    color: egui::epaint::ColorMode::Solid(c),
                    width,
                    ..
                } = p.stroke
                {
                    out.push((c, width));
                }
            }
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|c| walk(&c.shape, &mut out));
    out
}

#[test]
fn a_marked_button_shows_the_mark_for_a_moment_then_its_label() {
    let mut p = Page::new(Theme::default());
    let (r, shapes) = p.frame(|ui| ui.add(Button::new("Save")));
    assert!(has_text(&shapes), "the label at first");
    mark(&p.ctx, r.id, Outcome::Good);
    let (_, shapes) = p.frame(|ui| ui.add(Button::new("Save")));
    assert!(!has_text(&shapes), "the mark stands in the label's place");
    p.time += 1.0;
    let (_, shapes) = p.frame(|ui| ui.add(Button::new("Save")));
    assert!(!has_text(&shapes), "still, before 1.2 s");
    p.time += 0.25;
    let (_, shapes) = p.frame(|ui| ui.add(Button::new("Save")));
    assert!(has_text(&shapes), "the label again after 1.2 s");
}

#[test]
fn a_failed_button_turns_red_and_a_good_one_keeps_its_plate() {
    let mut p = Page::new(Theme::default());
    let (r, shapes) = p.frame(|ui| ui.add(Button::new("Save")));
    let before: Vec<_> = colours(&shapes);
    assert!(!before.iter().any(|(c, _)| reddish(*c)));
    mark(&p.ctx, r.id, Outcome::Good);
    let (_, shapes) = p.frame(|ui| ui.add(Button::new("Save")));
    assert!(
        !colours(&shapes).iter().any(|(c, _)| reddish(*c)),
        "success keeps the plate"
    );
    mark(&p.ctx, r.id, Outcome::Bad);
    let (_, shapes) = p.frame(|ui| ui.add(Button::new("Save")));
    assert!(
        colours(&shapes).iter().any(|(c, _)| reddish(*c)),
        "failure is red"
    );
}

#[test]
fn a_quiet_button_says_it_in_its_ink() {
    let mut p = Page::new(Theme::default());
    let (r, _) = p.frame(|ui| ui.add(Button::quiet("Save")));
    mark(&p.ctx, r.id, Outcome::Bad);
    let (_, shapes) = p.frame(|ui| ui.add(Button::quiet("Save").role(ButtonRole::Quiet)));
    // (No plate: the mark alone, drawn as an icon mesh or lines in red.)
    let mut found = false;
    fn walk(s: &Shape, found: &mut bool) {
        match s {
            Shape::Mesh(m) if m.vertices.iter().any(|v| reddish(v.color)) => *found = true,
            Shape::Path(p) => {
                if reddish(p.fill) {
                    *found = true;
                }
                if let egui::epaint::ColorMode::Solid(c) = p.stroke.color
                    && reddish(c)
                {
                    *found = true;
                }
            }
            Shape::LineSegment { stroke, .. } if reddish(stroke.color) => *found = true,
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, found)),
            _ => {}
        }
    }
    shapes.iter().for_each(|c| walk(&c.shape, &mut found));
    assert!(found, "a red mark");
}

#[test]
fn a_marked_button_keeps_its_name_and_its_size() {
    let mut p = Page::new(Theme::default());
    let (r, _) = p.frame(|ui| ui.add(Button::new("Save changes")));
    mark(&p.ctx, r.id, Outcome::Good);
    let (r2, _) = p.frame(|ui| ui.add(Button::new("Save changes")));
    assert_eq!(r.rect, r2.rect);
    let mut harness = Harness::builder().build_ui(|ui| {
        photophore::install(ui.ctx(), Theme::default());
        let r = ui.add(Button::new("Save changes"));
        mark(ui.ctx(), r.id, Outcome::Good);
    });
    harness.run_steps(2);
    let _ = harness.get_by_label("Save changes");
}

#[test]
fn a_field_with_a_bad_note_has_a_red_edge_and_the_note_under_it() {
    let mut p = Page::new(Theme::default());
    record::start(&p.ctx);
    let mut text = String::from("Fr");
    let (r, shapes) = p.frame(|ui| {
        let r = ui.add(TextField::singleline(&mut text).note(Outcome::Bad, "Too short"));
        assert!(
            (ui.min_rect().height() - (r.rect.height() + 26.0)).abs() < 0.5,
            "the note takes 26 points under the field: {:?} {:?}",
            ui.min_rect(),
            r.rect
        );
        r
    });
    assert_eq!(
        r.rect.height(),
        44.0,
        "the field itself stays the Well's height"
    );
    assert!(
        colours(&shapes)
            .iter()
            .any(|(c, w)| reddish(*c) && (*w - 1.5).abs() < 0.01),
        "a 1.5-point red edge"
    );
    let texts = record::take(&p.ctx);
    let note = texts
        .iter()
        .find(|t| t.text == "Too short")
        .expect("the note is recorded");
    assert!(note.rect.top() >= r.rect.bottom(), "under the field");
    assert!(note.rect.left() > r.rect.left() + 14.0, "after its icon");
    assert!((note.size - 11.5).abs() < 0.01, "Caption");
    assert!(reddish(note.ink), "in red: {:?}", note.ink);
}

#[test]
fn a_good_note_is_green() {
    let mut p = Page::new(Theme::default());
    record::start(&p.ctx);
    let mut text = String::from("Friday");
    let (_, shapes) =
        p.frame(|ui| ui.add(TextField::singleline(&mut text).note(Outcome::Good, "Saved")));
    assert!(
        colours(&shapes)
            .iter()
            .any(|(c, w)| greenish(*c) && (*w - 1.5).abs() < 0.01),
        "a 1.5-point green edge"
    );
    let texts = record::take(&p.ctx);
    assert!(texts.iter().any(|t| t.text == "Saved"));
}

#[test]
fn the_note_stands_at_the_reading_side() {
    let mut p = Page::new(Theme::default().direction(Direction::Rtl));
    record::start(&p.ctx);
    let mut text = String::from("שישי");
    let (r, _) =
        p.frame(|ui| ui.add(TextField::singleline(&mut text).note(Outcome::Bad, "קצר מדי")));
    let texts = record::take(&p.ctx);
    let note = texts.iter().find(|t| t.text == "קצר מדי").expect("note");
    assert!(
        note.rect.right() < r.rect.right() - 14.0 && note.rect.right() > r.rect.right() - 30.0,
        "right of it is the icon: {:?} in {:?}",
        note.rect,
        r.rect
    );
}

#[test]
fn a_note_counts_in_the_fields_measure_and_is_read_aloud() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut text = String::new();
    let mut harness = Harness::builder().build_ui(|ui| {
        photophore::install(ui.ctx(), Theme::default());
        let mut field = TextField::singleline(&mut text).note(Outcome::Bad, "Too short");
        let size = field.measure(ui, egui::Id::unique("f"), vec2(300.0, f32::INFINITY));
        assert_eq!(size.y, 44.0 + 26.0);
        ui.add(
            TextField::singleline(&mut String::new())
                .label("Day")
                .note(Outcome::Bad, "Too short"),
        );
    });
    harness.run_steps(2);
    let _ = harness.get_by_label("Too short");
    let _ = ctx;
}

#[test]
fn marks_look_like_this() {
    use egui_kittest::SnapshotResults;
    use photophore::layout::{Column, Egui, Space};
    use photophore::theme::Mode;
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "marks_night"),
        (Mode::Light, Direction::Ltr, "marks_day"),
        (Mode::Light, Direction::Rtl, "marks_day_rtl"),
    ] {
        let rtl = direction == Direction::Rtl;
        let say = move |en: &'static str, he: &'static str| if rtl { he } else { en };
        let mut harness = Harness::builder()
            .with_size(vec2(420.0, 250.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let (mut good, mut bad) =
                    (say("Friday", "שישי").to_owned(), say("Al", "אל").to_owned());
                Column::new()
                    .gap(Space::S16)
                    .padding(Space::S16)
                    .add(Egui::new(|ui| {
                        ui.horizontal(|ui| {
                            let a = ui.add(Button::new(say("Save", "שמירה")));
                            mark(ui.ctx(), a.id, Outcome::Good);
                            let b = ui.add(Button::secondary(say("Send", "שליחה")));
                            mark(ui.ctx(), b.id, Outcome::Bad);
                            let c = ui.add(Button::quiet(say("Retry", "שוב")));
                            mark(ui.ctx(), c.id, Outcome::Bad);
                            ui.add(Button::secondary(say("Cancel", "ביטול")));
                        });
                    }))
                    .add(
                        TextField::singleline(&mut good)
                            .label("Day")
                            .desired_width(280.0)
                            .note(Outcome::Good, say("Saved", "נשמר")),
                    )
                    .add(
                        TextField::singleline(&mut bad)
                            .label("Name")
                            .desired_width(280.0)
                            .note(Outcome::Bad, say("Too short", "קצר מדי")),
                    )
                    .show(ui);
            });
        harness.run_steps(4);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
