//! Recording what the kit paints: the words, their ink, what is under them, how much was cut.

use egui::{Context, Id, Pos2, RawInput, Rect, vec2};
use photophore::layout::Piece;
use photophore::record;
use photophore::text::{Text, install_fonts};
use photophore::widgets::{Badge, Button, Checkbox, Segmented, Toggle};

fn frame(ctx: &Context, mut add: impl FnMut(&mut egui::Ui)) {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| add(ui));
    out.textures_delta.clear();
}

fn ready() -> Context {
    let ctx = Context::default();
    install_fonts(&ctx);
    frame(&ctx, |_| {});
    ctx
}

#[test]
fn nothing_is_kept_unless_asked() {
    let ctx = ready();
    frame(&ctx, |ui| {
        ui.add(Button::new("Save"));
    });
    assert!(record::take(&ctx).is_empty());
}

#[test]
fn a_button_records_its_label() {
    let ctx = ready();
    record::start(&ctx);
    let look = std::cell::Cell::new(None);
    frame(&ctx, |ui| {
        look.set(Some(photophore::look(ui)));
        ui.add(Button::new("Save"));
    });
    let look = look.get().unwrap();
    let texts = record::take(&ctx);
    let save = texts.iter().find(|t| t.text == "Save").expect("the label");
    assert_eq!(save.ink, look.tokens.on_accent);
    assert_eq!(save.under, Some(look.tokens.accent));
    assert!(save.strong && save.cut == 0.0);
    assert!(record::take(&ctx).is_empty(), "taken");
}

#[test]
fn a_cut_label_says_how_much() {
    let ctx = ready();
    record::start(&ctx);
    let long = "words ".repeat(300);
    frame(&ctx, |ui| {
        let mut b = Button::new(&long);
        let id = Id::unique("long");
        let _ = b.measure(ui, id, vec2(200.0, 44.0));
        b.show(
            ui,
            id,
            Rect::from_min_size(Pos2::new(10.0, 10.0), vec2(200.0, 44.0)),
        );
        let mut t = Text::new(&long);
        let _ = t.measure(ui, id, vec2(200.0, 44.0));
        t.show(
            ui,
            id.with(1),
            Rect::from_min_size(Pos2::new(10.0, 80.0), vec2(200.0, 20.0)),
        );
    });
    let texts = record::take(&ctx);
    assert!(texts.len() >= 2);
    assert!(
        texts.iter().all(|t| t.cut > 100.0),
        "{:?}",
        texts.iter().map(|t| t.cut).collect::<Vec<_>>()
    );
}

#[test]
fn every_component_with_words_records_them() {
    let ctx = ready();
    record::start(&ctx);
    let (mut on, mut checked, mut chosen) = (true, false, 0);
    frame(&ctx, |ui| {
        ui.add(Text::new("A label"));
        ui.add(Toggle::new(&mut on).label("Wi-Fi"));
        ui.add(Checkbox::new(&mut checked).label("Remember"));
        ui.add(Segmented::new(&mut chosen).item(0, "One").item(1, "Two"));
        ui.add(Badge::new("Live"));
    });
    let texts: Vec<String> = record::take(&ctx).into_iter().map(|t| t.text).collect();
    for word in ["A label", "Wi-Fi", "Remember", "One", "Two", "Live"] {
        assert!(texts.iter().any(|t| t == word), "{word} not in {texts:?}");
    }
}

#[test]
fn disabled_words_say_so_and_painted_text_is_recorded() {
    let ctx = ready();
    record::start(&ctx);
    let mut on = false;
    frame(&ctx, |ui| {
        ui.add(Toggle::new(&mut on).label("Off").enabled(false));
        ui.add(Button::new("Gone").enabled(false));
        photophore::text::paint_text(
            ui.painter(),
            Pos2::new(10.0, 300.0),
            egui::Align2::LEFT_TOP,
            "Painted",
            photophore::text::TextStyle::Body,
            egui::Color32::WHITE,
        );
    });
    let texts = record::take(&ctx);
    for word in ["Off", "Gone"] {
        let t = texts.iter().find(|t| t.text == word).expect(word);
        assert!(t.inactive, "{word}");
    }
    assert!(texts.iter().any(|t| t.text == "Painted" && !t.inactive));
}

#[test]
fn a_box_label_is_not_cut() {
    let ctx = ready();
    record::start(&ctx);
    let (mut a, mut b) = (true, 0);
    frame(&ctx, |ui| {
        ui.add(Checkbox::new(&mut a).label("Remember me"));
        ui.add(photophore::widgets::Radio::new(&mut b, 0, "Night"));
    });
    for t in record::take(&ctx) {
        assert_eq!(t.cut, 0.0, "{} is cut by {}", t.text, t.cut);
    }
}
