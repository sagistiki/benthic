//! Faults found by the review of phase 1d.

use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Ui, vec2};
use photophore::layout::{Egui, Piece, Row};
use photophore::text::install_fonts;
use photophore::theme::Theme;
use photophore::widgets::{Button, Segmented, Slider, Toggle};

fn frame(
    ctx: &Context,
    t: &mut f64,
    events: Vec<Event>,
    mut add: impl FnMut(&mut Ui),
) -> Vec<egui::epaint::ClippedShape> {
    *t += 1.0 / 60.0;
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
        events,
        time: Some(*t),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| add(ui));
    out.textures_delta.clear();
    out.shapes
}

fn key(k: Key, pressed: bool) -> Event {
    Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn focus_survives_a_scroll() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut t = 0.0;
    let top = std::cell::Cell::new(0.0f32);
    let offset = std::cell::Cell::new(0.0f32);
    let page = |ui: &mut Ui| {
        egui::ScrollArea::vertical()
            .max_height(200.0)
            .vertical_scroll_offset(offset.get())
            .show(ui, |ui| {
                ui.add_space(40.0);
                top.set(ui.add(Button::new("Save")).rect.top());
                ui.add_space(600.0);
            });
    };
    frame(&ctx, &mut t, vec![key(Key::Tab, true)], page);
    frame(&ctx, &mut t, vec![key(Key::Tab, false)], page);
    assert!(ctx.memory(|m| m.focused()).is_some(), "focused");
    let before = top.get();
    offset.set(30.0);
    for _ in 0..3 {
        frame(&ctx, &mut t, vec![], page);
    }
    assert!(
        top.get() < before - 10.0,
        "it scrolled: {before} -> {}",
        top.get()
    );
    assert!(
        ctx.memory(|m| m.focused()).is_some(),
        "focus kept after the scroll"
    );
}

#[test]
fn focus_survives_a_relabel_from_the_right() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut t = 0.0;
    let mut long = false;
    let page = |ui: &mut Ui, long: &mut bool| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(Button::new(if *long { "Hide everything" } else { "Show" }))
                .clicked()
            {
                *long = !*long;
            }
        });
    };
    frame(&ctx, &mut t, vec![key(Key::Tab, true)], |ui| {
        page(ui, &mut long)
    });
    frame(&ctx, &mut t, vec![key(Key::Tab, false)], |ui| {
        page(ui, &mut long)
    });
    frame(&ctx, &mut t, vec![key(Key::Enter, true)], |ui| {
        page(ui, &mut long)
    });
    frame(&ctx, &mut t, vec![key(Key::Enter, false)], |ui| {
        page(ui, &mut long)
    });
    for _ in 0..3 {
        frame(&ctx, &mut t, vec![], |ui| page(ui, &mut long));
    }
    assert!(long, "pressed");
    assert!(
        ctx.memory(|m| m.focused()).is_some(),
        "focus kept after the label changed"
    );
}

#[test]
fn a_short_slider_with_ticks_does_not_panic() {
    let ctx = Context::default();
    let mut t = 0.0;
    for length in [10.0, 18.0, 4.0] {
        let mut v = 0.5;
        let shapes = frame(&ctx, &mut t, vec![], |ui| {
            let mut small = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(
                Pos2::new(10.0, 10.0),
                vec2(length, length),
            )));
            small.add(Slider::new(&mut v, 0.0..=1.0).ticks(5).label("Short"));
            small.add(
                Slider::new(&mut v, 0.0..=1.0)
                    .ticks(5)
                    .vertical()
                    .label("Short up"),
            );
        });
        assert!(!shapes.is_empty());
    }
}

/// Whether anything soft (a blurred shadow) was painted.
fn has_shadow(shapes: &[egui::epaint::ClippedShape]) -> bool {
    shapes
        .iter()
        .any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.blur_width > 0.0))
}

#[test]
fn the_knob_and_the_chosen_segment_cast_a_shadow() {
    let ctx = Context::default();
    install_fonts(&ctx);
    photophore::install(&ctx, Theme::default());
    let mut t = 0.0;
    let mut on = true;
    let shapes = frame(&ctx, &mut t, vec![], |ui| {
        ui.add(Toggle::new(&mut on).name("Wi-Fi"));
    });
    assert!(has_shadow(&shapes), "the knob");
    let mut chosen = 0;
    let shapes = frame(&ctx, &mut t, vec![], |ui| {
        ui.add(Segmented::new(&mut chosen).item(0, "One").item(1, "Two"));
    });
    assert!(has_shadow(&shapes), "the chosen segment");
}

#[test]
fn an_egui_widget_is_cut_at_its_own_edge() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut t = 0.0;
    let mut shapes = Vec::new();
    for _ in 0..3 {
        shapes = frame(&ctx, &mut t, vec![], |ui| {
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0))),
            );
            let mut row = Row::new()
                .add_item(
                    Egui::new(|ui| {
                        ui.add(
                            egui::Label::new("a long line that will not wrap at all here")
                                .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    }),
                    photophore::layout::Item::new().shrink(1.0),
                )
                .add(Button::new("Go"));
            let id = egui::Id::unique("row");
            let size = row.measure(&child, id, vec2(200.0, f32::INFINITY));
            Piece::show(
                &mut row,
                &mut child,
                id,
                Rect::from_min_size(Pos2::ZERO, vec2(200.0, size.y)),
            );
        });
    }
    // the plain label's visible part ends before the button starts
    let button_left = shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(tx) if tx.galley.text() == "Go" => Some(tx.pos.x),
            _ => None,
        })
        .next()
        .expect("the button's label");
    for s in &shapes {
        if let egui::Shape::Text(tx) = &s.shape
            && tx.galley.text().starts_with("a long line")
        {
            let seen = s.shape.visual_bounding_rect().intersect(s.clip_rect);
            assert!(
                seen.right() <= button_left,
                "{seen:?} runs over the button at {button_left}"
            );
        }
    }
}
