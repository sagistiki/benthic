//! The text scale and the fonts behind it.

use std::sync::Arc;

use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, RawInput};
use photophore::text::{TextStyle, install_fonts};

/// Runs one frame, so that fonts added before it are in place.
fn frame(ctx: &Context) {
    let mut out = ctx.run_ui(RawInput::default(), |_| {});
    out.textures_delta.clear();
}

fn width(ctx: &Context, text: &str, font: FontId) -> f32 {
    ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font, Color32::WHITE))
        .size()
        .x
}

#[test]
fn the_scale_as_chosen() {
    assert_eq!(TextStyle::Title.size(), 24.0);
    assert_eq!(TextStyle::Title.weight(), 700);
    assert_eq!(TextStyle::Heading.size(), 18.0);
    assert_eq!(TextStyle::Heading.weight(), 620);
    assert_eq!(TextStyle::Body.size(), 14.0);
    assert_eq!(TextStyle::Body.weight(), 400);
    assert_eq!(TextStyle::Label.size(), 13.0);
    assert_eq!(TextStyle::Label.weight(), 620);
    assert_eq!(TextStyle::Caption.size(), 11.5);
    assert_eq!(TextStyle::Caption.weight(), 400);
    let sizes = [
        TextStyle::Title,
        TextStyle::Heading,
        TextStyle::Body,
        TextStyle::Label,
        TextStyle::Caption,
    ]
    .map(TextStyle::size);
    assert!(sizes.windows(2).all(|w| w[0] >= w[1]));
    assert_eq!(TextStyle::Body.font_id().size, 14.0);
    assert_eq!(
        TextStyle::Title.font_id().family,
        FontFamily::Name("photophore-700".into())
    );
}

#[test]
fn hebrew_and_latin_both_have_their_letters() {
    let ctx = Context::default();
    install_fonts(&ctx);
    frame(&ctx);
    for style in [TextStyle::Title, TextStyle::Body, TextStyle::Label] {
        let font = style.font_id();
        for word in ["שלום", "Hello", "123"] {
            assert!(
                ctx.fonts_mut(|f| f.has_glyphs(&font, word)),
                "{style:?} has no letters for {word}"
            );
            let galley =
                ctx.fonts_mut(|f| f.layout_no_wrap(word.to_owned(), font.clone(), Color32::WHITE));
            assert!(galley.size().x > 0.0, "{style:?} lays {word} out empty");
            // epaint ends a right-to-left run with empty glyphs (no advance, no image): only the drawn ones count
            let mut laid: Vec<char> = galley
                .rows
                .iter()
                .flat_map(|r| r.glyphs.iter())
                .filter(|g| g.advance_width > 0.0)
                .map(|g| g.chr)
                .collect();
            let mut given: Vec<char> = word.chars().collect();
            laid.sort();
            given.sort();
            assert_eq!(laid, given, "{style:?} swapped letters of {word}");
        }
    }
}

#[test]
fn a_heavier_weight_is_wider() {
    let ctx = Context::default();
    install_fonts(&ctx);
    frame(&ctx);
    let regular = width(
        &ctx,
        "Photophore",
        FontId::new(14.0, TextStyle::Body.font_id().family),
    );
    let heavy = width(
        &ctx,
        "Photophore",
        FontId::new(14.0, TextStyle::Label.font_id().family),
    );
    assert!(heavy > regular, "620 is {heavy}, 400 is {regular}");
    let heavier = width(
        &ctx,
        "Photophore",
        FontId::new(14.0, TextStyle::Title.font_id().family),
    );
    assert!(heavier > heavy, "700 is {heavier}, 620 is {heavy}");
}

#[test]
fn the_apps_own_fonts_are_kept() {
    let ctx = Context::default();
    // an app's own font, under its own name, in its own family and first in Proportional
    let mut defs = FontDefinitions::default();
    defs.font_data.insert(
        "app-font".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Assistant.ttf"
        ))),
    );
    defs.families
        .insert(FontFamily::Name("app".into()), vec!["app-font".to_owned()]);
    defs.families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "app-font".to_owned());
    let proportional = defs.families[&FontFamily::Proportional].clone();
    ctx.set_fonts(defs);
    frame(&ctx);
    install_fonts(&ctx);
    frame(&ctx);
    install_fonts(&ctx);
    frame(&ctx);
    ctx.fonts(|f| {
        let defs = f.definitions();
        assert_eq!(
            defs.families[&FontFamily::Name("app".into())],
            vec!["app-font".to_owned()]
        );
        assert_eq!(defs.families[&FontFamily::Proportional], proportional);
        assert!(defs.font_data.contains_key("app-font"));
        let ours = &defs.families[&TextStyle::Body.font_id().family];
        assert_eq!(
            ours.len(),
            2,
            "installing twice added the fonts twice: {ours:?}"
        );
    });
}

#[test]
fn fonts_set_again_by_the_app_are_joined_again() {
    let ctx = Context::default();
    install_fonts(&ctx);
    frame(&ctx);
    // later the app sets fonts of its own, which leaves out Photophore's families
    let mut defs = FontDefinitions::default();
    defs.font_data.insert(
        "app-font".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Assistant.ttf"
        ))),
    );
    defs.families
        .insert(FontFamily::Proportional, vec!["app-font".to_owned()]);
    ctx.set_fonts(defs);
    frame(&ctx);
    // Photophore's widgets ask for their fonts every frame; within a frame or two they are back
    for _ in 0..2 {
        install_fonts(&ctx);
        install_fonts(&ctx);
        frame(&ctx);
    }
    ctx.fonts(|f| {
        let ours = &f.definitions().families[&TextStyle::Body.font_id().family];
        assert_eq!(ours.len(), 2, "{ours:?}");
        assert!(
            f.definitions()
                .families
                .contains_key(&FontFamily::Proportional)
        );
    });
    assert!(ctx.fonts_mut(|f| f.has_glyphs(&TextStyle::Body.font_id(), "שלום abc")));
}
