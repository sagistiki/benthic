//! The floating layer: where a floating thing stands, open and closed, its arrival.

use egui::epaint::ClippedShape;
use egui::{
    Color32, Context, Event, Id, LayerId, Order, Pos2, RawInput, Rect, Shape, Ui, pos2, vec2,
};
use photophore::overlay::{Side, close, is_open, open, open_from, place, show_floating, toggle};
use photophore::text::install_fonts;
use photophore::theme::Theme;
use photophore::widgets::Button;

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
    fn frame(&mut self, events: Vec<Event>, add: impl FnOnce(&mut Ui)) -> Vec<ClippedShape> {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
            events,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut add = Some(add);
        let mut out = self.ctx.run_ui(input, |ui| (add.take().unwrap())(ui));
        out.textures_delta.clear();
        out.shapes
    }
}

const SCREEN: Rect = Rect {
    min: Pos2::ZERO,
    max: Pos2 { x: 800.0, y: 600.0 },
};

#[test]
fn place_below_from_the_reading_side() {
    let anchor = Rect::from_min_max(pos2(100.0, 100.0), pos2(200.0, 140.0));
    let ltr = place(anchor, vec2(160.0, 120.0), SCREEN, Side::Below, false, 8.0);
    assert_eq!(ltr.min, pos2(100.0, 148.0));
    assert_eq!(ltr.size(), vec2(160.0, 120.0));
    let rtl = place(anchor, vec2(160.0, 120.0), SCREEN, Side::Below, true, 8.0);
    assert_eq!(rtl.max.x, 200.0);
    assert_eq!(rtl.min.y, 148.0);
}

#[test]
fn place_flips_and_stays_on_screen() {
    let low = Rect::from_min_max(pos2(100.0, 560.0), pos2(200.0, 590.0));
    let r = place(low, vec2(160.0, 120.0), SCREEN, Side::Below, false, 8.0);
    assert!(r.max.y <= 592.0, "{r:?}");
    assert!(r.min.y < 560.0, "above: {r:?}");
    let right = Rect::from_min_max(pos2(760.0, 100.0), pos2(800.0, 140.0));
    let r = place(right, vec2(160.0, 120.0), SCREEN, Side::Below, false, 8.0);
    assert!(r.max.x <= 792.0, "{r:?}");
    // Larger than the screen: shrunk to it less 16.
    let r = place(right, vec2(2000.0, 120.0), SCREEN, Side::Below, false, 8.0);
    assert_eq!(r.width(), 784.0);
    assert!(r.min.x >= 8.0 && r.max.x <= 792.0, "{r:?}");
}

#[test]
fn place_end_opens_toward_reading_end_and_flips() {
    let row = Rect::from_min_max(pos2(300.0, 100.0), pos2(480.0, 134.0));
    let ltr = place(row, vec2(180.0, 120.0), SCREEN, Side::End, false, 4.0);
    assert!(ltr.min.x >= 480.0, "{ltr:?}");
    assert_eq!(ltr.min.y, 100.0);
    let rtl = place(row, vec2(180.0, 120.0), SCREEN, Side::End, true, 4.0);
    assert!(rtl.max.x <= 300.0, "{rtl:?}");
    let edge = Rect::from_min_max(pos2(620.0, 100.0), pos2(780.0, 134.0));
    let r = place(edge, vec2(180.0, 120.0), SCREEN, Side::End, false, 4.0);
    assert!(r.max.x <= 620.0, "the other side: {r:?}");
}

#[test]
fn open_close_toggle() {
    let mut p = Page::new(Theme::default());
    let id = Id::unique("menu");
    p.frame(vec![], |_| {});
    assert!(!is_open(&p.ctx, id));
    open(&p.ctx, id);
    assert!(is_open(&p.ctx, id));
    toggle(&p.ctx, id);
    assert!(!is_open(&p.ctx, id));
    toggle(&p.ctx, id);
    assert!(is_open(&p.ctx, id));
    close(&p.ctx, id);
    assert!(!is_open(&p.ctx, id));
}

#[test]
fn close_returns_focus_to_the_opener() {
    let mut p = Page::new(Theme::default());
    let mut button = None;
    p.frame(vec![], |ui| button = Some(ui.add(Button::new("Open")).id));
    let button = button.unwrap();
    let id = Id::unique("menu");
    open_from(&p.ctx, id, button);
    p.frame(vec![], |ui| {
        ui.add(Button::new("Open"));
        show_floating(
            ui.ctx(),
            id,
            Rect::from_min_size(pos2(10.0, 60.0), vec2(100.0, 50.0)),
            false,
            |ui| {
                ui.label("in it");
            },
        );
    });
    close(&p.ctx, id);
    p.frame(vec![], |ui| {
        ui.add(Button::new("Open"));
    });
    assert_eq!(p.ctx.memory(|m| m.focused()), Some(button));
}

fn white_alpha(shapes: &[ClippedShape]) -> Option<u8> {
    fn walk(s: &Shape) -> Option<u8> {
        match s {
            Shape::Rect(r)
                if r.fill.r() == r.fill.g() && r.fill.r() == r.fill.a() && r.fill.a() > 0 =>
            {
                Some(r.fill.a())
            }
            Shape::Vec(v) => v.iter().find_map(walk),
            _ => None,
        }
    }
    shapes.iter().find_map(|c| walk(&c.shape))
}

#[test]
fn a_floating_rect_fades_in_and_holds_still_without_motion() {
    let id = Id::unique("floating");
    let layer = LayerId::new(Order::Foreground, id);
    let draw = |ui: &mut Ui| {
        show_floating(
            ui.ctx(),
            id,
            Rect::from_min_size(pos2(100.0, 100.0), vec2(120.0, 80.0)),
            false,
            |ui| {
                ui.painter().rect_filled(
                    Rect::from_min_size(pos2(110.0, 110.0), vec2(20.0, 20.0)),
                    0.0,
                    Color32::WHITE,
                );
            },
        );
    };
    let mut p = Page::new(Theme::default());
    open(&p.ctx, id);
    p.frame(vec![], draw);
    let shapes = p.frame(vec![], draw);
    let alpha = white_alpha(&shapes).expect("drawn");
    assert!(alpha > 0 && alpha < 255, "on its way in: {alpha}");
    let scale = p
        .ctx
        .layer_transform_to_global(layer)
        .map_or(1.0, |t| t.scaling);
    assert!((0.96..1.0).contains(&scale), "growing: {scale}");

    let mut p = Page::new(Theme::default().reduced_motion(true));
    open(&p.ctx, id);
    for _ in 0..3 {
        p.frame(vec![], draw);
        let scale = p
            .ctx
            .layer_transform_to_global(layer)
            .map_or(1.0, |t| t.scaling);
        assert_eq!(scale, 1.0, "no growing with reduced motion");
    }
}
