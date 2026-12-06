//! Buttons: Solid, in four roles and four sizes.

use egui::{
    Context, Event, Id, Key, Modifiers, Pos2, RawInput, Rect, Response, Ui, Vec2, pos2, vec2,
};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::layout::{Piece, Space};
use photophore::text::install_fonts;
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::{Button, ButtonRole, ControlSize, IconButton};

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
    fn frame(
        &mut self,
        events: Vec<Event>,
        add: impl FnOnce(&mut Ui) -> Response,
    ) -> (Response, Vec<egui::epaint::ClippedShape>) {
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

fn key(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// The font size of the first text shape painted.
fn label_size(shapes: &[egui::epaint::ClippedShape]) -> f32 {
    shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.job.sections[0].format.font_id.size),
            _ => None,
        })
        .expect("a label")
}

#[test]
fn the_heights_and_the_label_size() {
    let mut p = Page::new(Theme::default());
    for (size, height, text) in [
        (ControlSize::Small, 30.0, 12.5),
        (ControlSize::Medium, 38.0, 12.54),
        (ControlSize::Regular, 44.0, 14.52),
        (ControlSize::Large, 48.0, 15.5),
    ] {
        let (r, shapes) = p.frame(vec![], |ui| ui.add(Button::new("Save").size(size)));
        assert_eq!(r.rect.height(), height, "{size:?}");
        assert!(
            (label_size(&shapes) - text).abs() < 0.01,
            "{size:?}: {}",
            label_size(&shapes)
        );
    }
}

#[test]
fn space_and_enter_press_it() {
    for k in [Key::Space, Key::Enter] {
        let mut p = Page::new(Theme::default());
        let add = |ui: &mut Ui| ui.add(Button::new("Save"));
        p.frame(vec![key(Key::Tab, true)], add);
        p.frame(vec![key(Key::Tab, false)], add);
        let (r1, _) = p.frame(vec![key(k, true)], add);
        let (r2, _) = p.frame(vec![key(k, false)], add);
        assert!(r1.clicked() || r2.clicked(), "{k:?}");
    }
}

#[test]
fn a_disabled_or_busy_button_does_not_click() {
    for (enabled, busy) in [(false, false), (true, true)] {
        let mut p = Page::new(Theme::default());
        let add = move |ui: &mut Ui| ui.add(Button::new("Save").enabled(enabled).busy(busy));
        let (r, _) = p.frame(vec![], add);
        let at = r.rect.center();
        p.frame(vec![Event::PointerMoved(at)], add);
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        p.frame(vec![button(true)], add);
        let (r, _) = p.frame(vec![button(false)], add);
        assert!(!r.clicked(), "enabled={enabled} busy={busy}");
    }
}

#[test]
fn it_says_what_it_is() {
    let harness = Harness::new_ui(|ui| {
        ui.add(Button::new("Save"));
        ui.add(IconButton::new("settings", "Settings"));
        ui.add(Button::new("Delete").enabled(false));
    });
    harness.get_by_role_and_label(egui::accesskit::Role::Button, "Save");
    harness.get_by_role_and_label(egui::accesskit::Role::Button, "Settings");
    let off = harness.get_by_role_and_label(egui::accesskit::Role::Button, "Delete");
    assert!(off.accesskit_node().is_disabled());
}

#[test]
fn from_the_right_the_icon_leads_on_the_right() {
    for (direction, icon_right) in [(Direction::Ltr, false), (Direction::Rtl, true)] {
        let mut p = Page::new(Theme::default().direction(direction));
        let (_, shapes) = p.frame(vec![], |ui| ui.add(Button::new("שמירה").icon("check")));
        let icon_x = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Mesh(m) if !m.vertices.is_empty() => {
                    Some(m.vertices.iter().map(|v| v.pos.x).sum::<f32>() / m.vertices.len() as f32)
                }
                _ => None,
            })
            .expect("an icon");
        let text_x = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.pos.x + t.galley.size().x / 2.0),
                _ => None,
            })
            .expect("a label");
        assert_eq!(
            icon_x > text_x,
            icon_right,
            "{direction:?}: icon {icon_x}, label {text_x}"
        );
    }
}

#[test]
fn a_long_label_stays_inside() {
    let mut p = Page::new(Theme::default().direction(Direction::Rtl));
    let long = "שמירה ".repeat(400);
    let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(200.0, 44.0));
    let (_, shapes) = p.frame(vec![], |ui| {
        let mut b = Button::new(&long).icon("check");
        let id = Id::unique("long");
        let _ = b.measure(ui, id, vec2(200.0, f32::INFINITY));
        b.show(ui, id, rect);
        ui.allocate_response(Vec2::ZERO, egui::Sense::hover())
    });
    for s in &shapes {
        if let egui::Shape::Text(_) = &s.shape {
            assert!(
                s.clip_rect.left() >= rect.left() - 0.01
                    && s.clip_rect.right() <= rect.right() + 0.01,
                "{:?}",
                s.clip_rect
            );
        }
    }
}

#[test]
fn buttons_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [(Mode::Dark, "buttons_night"), (Mode::Light, "buttons_day")] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 400.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let at = |ui: &mut Ui,
                          x: f32,
                          y: f32,
                          w: f32,
                          h: f32,
                          mut piece: Box<dyn Piece + '_>| {
                    let id = Id::unique(("snap", x as i32, y as i32));
                    let rect = Rect::from_min_size(pos2(x, y), vec2(w, h));
                    let _ = piece.measure(ui, id, vec2(w, h));
                    piece.show(ui, id, rect);
                };
                let mut y = 16.0;
                for role in [
                    ButtonRole::Primary,
                    ButtonRole::Secondary,
                    ButtonRole::Quiet,
                    ButtonRole::Danger,
                ] {
                    at(
                        ui,
                        16.0,
                        y,
                        96.0,
                        44.0,
                        Box::new(Button::new("Save").role(role)),
                    );
                    at(
                        ui,
                        124.0,
                        y,
                        120.0,
                        44.0,
                        Box::new(Button::new("Upload").role(role).icon("upload")),
                    );
                    at(
                        ui,
                        256.0,
                        y,
                        96.0,
                        44.0,
                        Box::new(Button::new("Off").role(role).enabled(false)),
                    );
                    at(
                        ui,
                        364.0,
                        y,
                        44.0,
                        44.0,
                        Box::new(IconButton::new("settings", "Settings").role(role)),
                    );
                    y += 56.0;
                }
                let mut x = 16.0;
                for size in [
                    ControlSize::Small,
                    ControlSize::Medium,
                    ControlSize::Regular,
                    ControlSize::Large,
                ] {
                    let h = size.height();
                    at(ui, x, y, 92.0, h, Box::new(Button::new("Size").size(size)));
                    x += 104.0;
                }
                y += 64.0;
                at(
                    ui,
                    16.0,
                    y,
                    170.0,
                    44.0,
                    Box::new(Button::new("שמירת מופע").icon("check")),
                );
                at(
                    ui,
                    200.0,
                    y,
                    140.0,
                    44.0,
                    Box::new(Button::new("Saving").busy(true).role(ButtonRole::Secondary)),
                );
                let _ = Space::S8;
                let _ = Vec2::ZERO;
            });
        harness.run_steps(2);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
