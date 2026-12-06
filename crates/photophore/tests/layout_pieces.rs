//! Pieces: the spacing scale, what text and fields measure, and egui widgets inside.

use egui::{Context, Id, RawInput, Rect, Vec2, pos2, vec2};
use photophore::layout::{Egui, Piece, Space};
use photophore::text::{Text, TextField, install_fonts};

fn context() -> Context {
    let ctx = Context::default();
    install_fonts(&ctx);
    ctx.options_mut(|o| o.max_passes = std::num::NonZeroUsize::new(1).unwrap());
    let mut out = ctx.run_ui(RawInput::default(), |_| {});
    out.textures_delta.clear();
    ctx
}

/// One frame: the piece is measured with room `max`, then shown at the top left in the size it asked for.
/// Returns the size it measured and whether the frame asked to be discarded.
fn piece_frame(ctx: &Context, piece: &mut dyn Piece, max: Vec2) -> (Vec2, bool) {
    let mut measured = Vec2::ZERO;
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let id = Id::unique("the piece");
        measured = piece.measure(ui, id, max);
        piece.show(ui, id, Rect::from_min_size(pos2(10.0, 10.0), measured));
    });
    out.textures_delta.clear();
    (
        measured,
        !out.platform_output.request_discard_reasons.is_empty(),
    )
}

#[test]
fn the_scale() {
    let points: Vec<f32> = [
        Space::None,
        Space::S4,
        Space::S8,
        Space::S12,
        Space::S16,
        Space::S24,
        Space::S32,
    ]
    .iter()
    .map(|s| s.points())
    .collect();
    assert_eq!(points, [0.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0]);
}

#[test]
fn text_measures_what_it_draws() {
    let ctx = context();
    let mut measured = Vec2::ZERO;
    let mut allocated = Vec2::ZERO;
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let mut text = Text::new("שלום world");
        measured = text.measure(ui, Id::unique("t"), Vec2::INFINITY);
        allocated = ui.add(Text::new("שלום world")).rect.size();
    });
    out.textures_delta.clear();
    assert!(measured.x > 20.0);
    assert_eq!(measured, allocated);
}

#[test]
fn a_field_measures_its_well() {
    let ctx = context();
    let mut text = String::from("Friday night");
    let mut sizes = Vec::new();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let id = Id::unique("f");
        sizes.push(
            TextField::singleline(&mut text)
                .desired_width(240.0)
                .measure(ui, id, vec2(400.0, f32::INFINITY)),
        );
        sizes.push(
            TextField::singleline(&mut text)
                .desired_width(240.0)
                .measure(ui, id, vec2(180.0, f32::INFINITY)),
        );
        sizes.push(TextField::singleline(&mut text).measure(ui, id, vec2(300.0, f32::INFINITY)));
        sizes.push(TextField::singleline(&mut text).measure(
            ui,
            id,
            vec2(f32::INFINITY, f32::INFINITY),
        ));
        sizes.push(
            TextField::singleline(&mut text)
                .desired_width(400.0)
                .measure(ui, id, vec2(f32::INFINITY, f32::INFINITY)),
        );
    });
    out.textures_delta.clear();
    // a field with no width of its own asks for 240 (it grows only when told to); its own width holds with endless room
    assert_eq!(
        sizes,
        [
            vec2(240.0, 44.0),
            vec2(180.0, 44.0),
            vec2(240.0, 44.0),
            vec2(240.0, 44.0),
            vec2(400.0, 44.0)
        ]
    );
}

#[test]
fn an_egui_widget_settles_after_one_discarded_frame() {
    let ctx = context();
    let (first, discarded) = piece_frame(
        &ctx,
        &mut Egui::new(|ui| {
            let _ = ui.button("Save");
        }),
        vec2(400.0, 400.0),
    );
    assert!(
        discarded,
        "the first frame guessed {first:?}, and should be thrown away"
    );
    let (second, discarded) = piece_frame(
        &ctx,
        &mut Egui::new(|ui| {
            let _ = ui.button("Save");
        }),
        vec2(400.0, 400.0),
    );
    assert!(!discarded, "the second frame knows the size: {second:?}");
    assert!(
        second.x > 20.0 && second.x < 120.0 && second.y > 10.0,
        "{second:?}"
    );
}

#[test]
fn a_widget_that_keeps_changing_does_not_loop() {
    let ctx = context();
    let mut asked = Vec::new();
    for frame in 0..8 {
        let label = if frame % 2 == 0 {
            "a"
        } else {
            "a much longer label"
        };
        let (_, discarded) = piece_frame(
            &ctx,
            &mut Egui::new(move |ui| {
                ui.label(label);
            }),
            vec2(400.0, 400.0),
        );
        asked.push(discarded);
    }
    assert!(asked[2..].iter().all(|d| !d), "{asked:?}");
}
