//! Badge, Chip, counts, Divider, Tooltip.

use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Response, Ui, vec2};
use egui_kittest::{Harness, SnapshotResults};
use photophore::palette::{Scheme, contrast};
use photophore::text::install_fonts;
use photophore::theme::{Mode, Theme};
use photophore::widgets::{Badge, Chip, Divider, Tone, count_on, tone_colours, tooltip};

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
    fn frame<R>(
        &mut self,
        events: Vec<Event>,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> (R, Vec<egui::epaint::ClippedShape>) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            events,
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

fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, f32, Rect)> {
    shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some((
                t.galley.text().to_owned(),
                t.galley
                    .job
                    .sections
                    .first()
                    .map_or(0.0, |s| s.format.font_id.size),
                Rect::from_min_size(t.pos, t.galley.size()),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn badge_heights_and_text_size() {
    let mut p = Page::new(Theme::default());
    for (h, size) in [(20.0, 11.0), (22.0, 12.0), (24.0, 12.0), (28.0, 12.0)] {
        let (r, shapes) = p.frame(vec![], |ui| ui.add(Badge::new("New").height(h)));
        assert_eq!(r.rect.height(), h);
        assert_eq!(texts(&shapes)[0].1, size, "{h}");
    }
}

#[test]
fn the_text_on_a_badge_reads() {
    for (name, scheme) in Scheme::ALL {
        for dark in [true, false] {
            let ctx = Context::default();
            photophore::install(
                &ctx,
                Theme::new(scheme).mode(if dark { Mode::Dark } else { Mode::Light }),
            );
            let mut look = None;
            for _ in 0..3 {
                let mut out =
                    ctx.run_ui(RawInput::default(), |ui| look = Some(photophore::look(ui)));
                out.textures_delta.clear();
            }
            let look = look.unwrap();
            for tone in [Tone::Plain, Tone::Accent, Tone::Good, Tone::Care, Tone::Bad] {
                let (fill, ink) = tone_colours(&look, tone);
                let ratio = contrast(ink, fill);
                assert!(ratio >= 4.5, "{name} dark={dark} {tone:?}: {ratio:.2}");
            }
        }
    }
}

#[test]
fn a_chip_removes_by_click_and_by_key() {
    let mut p = Page::new(Theme::default());
    let (chip, _) = p.frame(vec![], |ui| Chip::new("Techno").removable(true).show(ui));
    // the close mark is at the chip's far end as read: the right
    let at = Pos2::new(
        chip.response.rect.right() - 12.0,
        chip.response.rect.center().y,
    );
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    p.frame(vec![Event::PointerMoved(at)], |ui| {
        Chip::new("Techno").removable(true).show(ui)
    });
    p.frame(vec![button(true)], |ui| {
        Chip::new("Techno").removable(true).show(ui)
    });
    let (chip, _) = p.frame(vec![button(false)], |ui| {
        Chip::new("Techno").removable(true).show(ui)
    });
    assert!(chip.removed, "a click on the close mark");

    let mut p = Page::new(Theme::default());
    let key = |k, pressed| Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let mut removed = false;
    for e in [
        key(Key::Tab, true),
        key(Key::Tab, false),
        key(Key::Enter, true),
        key(Key::Enter, false),
    ] {
        let (chip, _) = p.frame(vec![e], |ui| Chip::new("Techno").removable(true).show(ui));
        removed |= chip.removed;
    }
    assert!(removed, "Tab to the close mark, then Enter");
}

#[test]
fn counts() {
    let mut p = Page::new(Theme::default());
    for (n, width, text) in [(1, 18.0, "1"), (12, 24.0, "12"), (120, 30.0, "99+")] {
        let (_, shapes) = p.frame(vec![], |ui| count_on(ui, Pos2::new(100.0, 100.0), 24.0, n));
        let red = egui::Color32::from_rgb(0xee, 0x60, 0x55);
        let pill = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Path(path) if path.fill == red => {
                    let (lo, hi) = path
                        .points
                        .iter()
                        .fold((f32::MAX, f32::MIN), |(lo, hi), q| {
                            (lo.min(q.x), hi.max(q.x))
                        });
                    Some(hi - lo)
                }
                _ => None,
            })
            .expect("a red pill");
        assert!((pill - width).abs() < 0.6, "{n}: {pill}");
        assert_eq!(texts(&shapes)[0].0, text);
    }
}

#[test]
fn a_divider_is_a_line_from_the_scale() {
    let mut p = Page::new(Theme::default());
    let (r, shapes) = p.frame(vec![], |ui| ui.add(Divider::new()));
    assert_eq!(r.rect.height(), 1.0);
    assert!(!shapes.is_empty());
    let (r, _) = p.frame(vec![], |ui| ui.add(Divider::vertical()));
    assert_eq!(r.rect.width(), 1.0);
}

#[test]
fn a_tooltip_shows_after_the_delay_and_stays_on_screen() {
    let mut p = Page::new(Theme::default());
    let place = |ui: &mut Ui| -> Response {
        let rect = Rect::from_min_size(Pos2::new(340.0, 270.0), vec2(50.0, 24.0));
        let r = ui.interact(rect, egui::Id::unique("anchor"), egui::Sense::hover());
        tooltip(&r, "Duplicate the show", Some("D"));
        r
    };
    let at = Pos2::new(360.0, 280.0);
    let (_, shapes) = p.frame(vec![Event::PointerMoved(at)], place);
    assert!(
        texts(&shapes).iter().all(|t| t.0 != "Duplicate the show"),
        "not before the delay"
    );
    let mut shown = Vec::new();
    for _ in 0..90 {
        shown = p.frame(vec![], place).1;
    }
    let tip = texts(&shown)
        .into_iter()
        .find(|t| t.0 == "Duplicate the show")
        .expect("shown after the delay");
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
    assert!(screen.contains_rect(tip.2), "{:?}", tip.2);
    for s in &shown {
        if let egui::Shape::Path(path) = &s.shape {
            for q in &path.points {
                assert!(screen.expand(0.5).contains(*q), "{q:?}");
            }
        }
    }
}

#[test]
fn small_pieces_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [(Mode::Dark, "small_night"), (Mode::Light, "small_day")] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 300.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    for (tone, text) in [
                        (Tone::Plain, "Draft"),
                        (Tone::Accent, "Live"),
                        (Tone::Good, "Done"),
                        (Tone::Care, "Late"),
                        (Tone::Bad, "Failed"),
                    ] {
                        ui.add(Badge::new(text).tone(tone));
                        ui.add_space(8.0);
                    }
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.add(Badge::new("3").height(20.0));
                    ui.add_space(8.0);
                    ui.add(Badge::new("Owner").height(22.0).icon("star"));
                    ui.add_space(8.0);
                    Chip::new("Techno").removable(true).show(ui);
                    ui.add_space(8.0);
                    Chip::new("הופעה")
                        .tone(Tone::Accent)
                        .removable(true)
                        .show(ui);
                    ui.add_space(8.0);
                    Chip::new("Add tag").icon("plus").show(ui);
                });
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::hover());
                    photophore::icon::Icon::new("bell").paint(
                        ui,
                        Rect::from_center_size(rect.center(), vec2(24.0, 24.0)),
                        look.tokens.text,
                    );
                    count_on(ui, rect.center(), 24.0, 3);
                    ui.add_space(24.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::hover());
                    photophore::icon::Icon::new("mail").paint(
                        ui,
                        Rect::from_center_size(rect.center(), vec2(24.0, 24.0)),
                        look.tokens.text,
                    );
                    count_on(ui, rect.center(), 24.0, 128);
                });
                ui.add_space(12.0);
                ui.add(Divider::new());
                ui.add_space(40.0);
                let rect = Rect::from_min_size(Pos2::new(60.0, 200.0), vec2(80.0, 24.0));
                let r = ui.interact(rect, egui::Id::unique("tip anchor"), egui::Sense::hover());
                photophore::widgets::paint_tooltip(ui.ctx(), &r, "Duplicate the show", Some("D"));
            });
        harness.run_steps(3);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}

#[test]
fn a_chips_close_mark_takes_a_finger() {
    let harness = Harness::new_ui(|ui| {
        Chip::new("Techno").removable(true).show(ui);
    });
    use egui_kittest::kittest::Queryable;
    let close = harness
        .get_by_role_and_label(egui::accesskit::Role::Button, "Remove Techno")
        .rect();
    assert!(close.width() >= 24.0 && close.height() >= 24.0, "{close:?}");
}
