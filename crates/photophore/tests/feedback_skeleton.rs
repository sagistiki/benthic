//! The skeleton, as Wash: blocks in a soft grey, one slow band of light crossing all of them
//! together.

use egui::epaint::ClippedShape;
use egui::{Context, Pos2, RawInput, Rect, Shape, Ui, vec2};
use photophore::feedback::Skeleton;
use photophore::layout::Piece;
use photophore::palette::mix;
use photophore::text::{TextStyle, install_fonts};
use photophore::theme::{Direction, Theme};

struct Page {
    ctx: Context,
}

impl Page {
    fn new(theme: Theme) -> Self {
        let ctx = Context::default();
        install_fonts(&ctx);
        photophore::install(&ctx, theme);
        Self { ctx }
    }
    fn frame(&mut self, time: f64, add: impl FnOnce(&mut Ui)) -> Vec<ClippedShape> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            time: Some(time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut add = Some(add);
        let mut out = self.ctx.run_ui(input, |ui| (add.take().unwrap())(ui));
        out.textures_delta.clear();
        out.shapes
    }
}

fn meshes(shapes: &[ClippedShape]) -> Vec<egui::epaint::Mesh> {
    fn walk(s: &Shape, out: &mut Vec<egui::epaint::Mesh>) {
        match s {
            Shape::Mesh(m) => out.push((**m).clone()),
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|c| walk(&c.shape, &mut out));
    out
}

fn fills(shapes: &[ClippedShape]) -> Vec<egui::Color32> {
    fn walk(s: &Shape, out: &mut Vec<egui::Color32>) {
        match s {
            Shape::Path(p) => out.push(p.fill),
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|c| walk(&c.shape, &mut out));
    out
}

/// Where the band is brightest, across every mesh.
fn brightest_x(shapes: &[ClippedShape]) -> f32 {
    meshes(shapes)
        .iter()
        .flat_map(|m| m.vertices.iter())
        .max_by_key(|v| v.color.a())
        .map(|v| v.pos.x)
        .expect("a band")
}

#[test]
fn lines_of_text_wait_at_the_body_rows_height() {
    let mut p = Page::new(Theme::default());
    p.frame(0.0, |ui| {
        let row = ui.fonts_mut(|f| f.row_height(&TextStyle::Body.font_id()));
        let size = Skeleton::text(3).measure(ui, egui::Id::unique("s"), vec2(300.0, f32::INFINITY));
        assert_eq!(size, vec2(300.0, 3.0 * row));
        let size =
            Skeleton::circle(36.0).measure(ui, egui::Id::unique("c"), vec2(300.0, f32::INFINITY));
        assert_eq!(size, vec2(36.0, 36.0));
        let size =
            Skeleton::block(110.0).measure(ui, egui::Id::unique("b"), vec2(300.0, f32::INFINITY));
        assert_eq!(size, vec2(300.0, 110.0));
        let size = Skeleton::block(110.0).width(120.0).measure(
            ui,
            egui::Id::unique("b"),
            vec2(300.0, f32::INFINITY),
        );
        assert_eq!(size, vec2(120.0, 110.0));
    });
}

#[test]
fn blocks_are_a_soft_grey() {
    let mut p = Page::new(Theme::default());
    let shapes = p.frame(0.0, |ui| {
        ui.add(Skeleton::block(60.0));
    });
    let look = {
        let mut got = None;
        p.frame(0.0, |ui| got = Some(photophore::look(ui)));
        got.unwrap()
    };
    let grey = mix(look.tokens.surface, look.tokens.text, 0.08);
    assert!(fills(&shapes).contains(&grey), "{:?}", fills(&shapes));
}

#[test]
fn the_last_lines_of_a_paragraph_grow_shorter() {
    let mut p = Page::new(Theme::default());
    let shapes = p.frame(0.0, |ui| {
        ui.set_width(300.0);
        ui.add(Skeleton::text(4));
    });
    let mut widths: Vec<f32> = Vec::new();
    fn walk(s: &Shape, out: &mut Vec<f32>) {
        match s {
            Shape::Path(p) if p.fill.a() > 0 => {
                let r = Rect::from_points(&p.points);
                out.push(r.width());
            }
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    shapes.iter().for_each(|c| walk(&c.shape, &mut widths));
    assert_eq!(widths.len(), 4, "{widths:?}");
    let w: Vec<f32> = widths.iter().map(|w| (w / 300.0 * 100.0).round()).collect();
    assert_eq!(w, vec![100.0, 90.0, 75.0, 60.0]);
}

#[test]
fn one_band_crosses_all_the_blocks_together() {
    let mut p = Page::new(Theme::default());
    // (Two blocks one above the other: the band stands at the same place in both.)
    let shapes = p.frame(0.5, |ui| {
        ui.add(Skeleton::block(40.0));
        ui.add(Skeleton::block(40.0).width(200.0));
    });
    let m = meshes(&shapes);
    assert_eq!(m.len(), 2, "a band over each block");
    let at = |mesh: &egui::epaint::Mesh| {
        mesh.vertices
            .iter()
            .max_by_key(|v| v.color.a())
            .map(|v| v.pos.x)
            .unwrap()
    };
    assert!(
        (at(&m[0]) - at(&m[1])).abs() < 4.0,
        "{} {}",
        at(&m[0]),
        at(&m[1])
    );
}

#[test]
fn the_band_reads_in_the_direction_of_the_page() {
    // A little way into its crossing, the band is near where reading starts.
    let mut ltr = Page::new(Theme::default());
    let x = brightest_x(&ltr.frame(0.48, |ui| {
        ui.add(Skeleton::block(40.0));
    }));
    assert!(x < 200.0, "from the left: {x}");
    let mut rtl = Page::new(Theme::default().direction(Direction::Rtl));
    let x = brightest_x(&rtl.frame(0.48, |ui| {
        ui.add(Skeleton::block(40.0));
    }));
    assert!(x > 200.0, "from the right: {x}");
}

#[test]
fn with_reduced_motion_the_blocks_stand_still() {
    let mut p = Page::new(Theme::default().reduced_motion(true));
    let shapes = p.frame(0.5, |ui| {
        ui.add(Skeleton::text(2));
    });
    assert!(meshes(&shapes).is_empty(), "no band");
    assert!(!fills(&shapes).is_empty(), "the blocks");
}

#[test]
fn a_circle_is_round_and_crossed_too() {
    let mut p = Page::new(Theme::default());
    let shapes = p.frame(0.4, |ui| {
        ui.add(Skeleton::circle(36.0));
    });
    let any = meshes(&shapes)
        .iter()
        .flat_map(|m| m.vertices.clone())
        .any(|v| v.color.a() > 0);
    // (Early in the crossing the band is at the left, where the circle stands.)
    assert!(any, "the band crosses the circle");
}

#[test]
fn the_skeleton_looks_like_this() {
    use egui_kittest::{Harness, SnapshotResults};
    use photophore::layout::{Align, Column, Item, Row, Space};
    use photophore::surface::Role;
    use photophore::theme::Mode;
    use photophore::widgets::Surface;
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "skeleton_night"),
        (Mode::Light, Direction::Ltr, "skeleton_day"),
        (Mode::Light, Direction::Rtl, "skeleton_day_rtl"),
    ] {
        let mut harness = Harness::builder()
            .with_size(vec2(300.0, 380.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                Column::new()
                    .padding(Space::S16)
                    .align(Align::Stretch)
                    .add(
                        Surface::new(Role::Surface).padding(Space::S16).add(
                            Column::new()
                                .gap(Space::S16)
                                .align(Align::Stretch)
                                .add(
                                    Row::new()
                                        .gap(Space::S12)
                                        .align(Align::Center)
                                        .add_item(Skeleton::circle(36.0), Item::new().shrink(0.0))
                                        .add_item(Skeleton::text(2), Item::new().grow(1.0)),
                                )
                                .add(Skeleton::block(110.0))
                                .add(Skeleton::text(3)),
                        ),
                    )
                    .show(ui);
            });
        // (At 0.75 s into a crossing: the band is halfway across.)
        harness.run_steps(3);
        harness.input_mut().time = Some(7.2 + 0.75);
        harness.step();
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}

#[test]
fn a_squeezed_circle_stays_round() {
    let mut p = Page::new(Theme::default().reduced_motion(true));
    let shapes = p.frame(0.0, |ui| {
        let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), vec2(27.0, 36.0));
        Skeleton::circle(36.0).show(ui, egui::Id::unique("c"), rect);
    });
    let mut boxes = Vec::new();
    fn walk(s: &Shape, out: &mut Vec<Rect>) {
        match s {
            Shape::Path(p) if p.fill.a() > 0 => out.push(Rect::from_points(&p.points)),
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    shapes.iter().for_each(|c| walk(&c.shape, &mut boxes));
    let b = boxes[0];
    assert!((b.width() - b.height()).abs() < 0.5, "{b:?}");
    assert!((b.center().y - 28.0).abs() < 0.5, "centred: {b:?}");
}

#[test]
fn the_band_fades_out_at_a_blocks_ends() {
    let mut p = Page::new(Theme::default());
    let shapes = p.frame(0.5, |ui| {
        ui.add(Skeleton::block(40.0).width(60.0));
    });
    let m = meshes(&shapes);
    let (left, right) = m[0]
        .vertices
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, r), v| {
            (l.min(v.pos.x), r.max(v.pos.x))
        });
    for v in &m[0].vertices {
        if (v.pos.x - left).abs() < 0.01 || (v.pos.x - right).abs() < 0.01 {
            assert_eq!(v.color.a(), 0, "no light at the very end: {v:?}");
        }
    }
    assert!(
        m[0].vertices.iter().any(|v| v.color.a() > 20),
        "light in the middle"
    );
}
