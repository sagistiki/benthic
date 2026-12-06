//! The theme: what is installed, and the look that glides toward it.

use egui::{Color32, Context, RawInput, Theme as SystemTheme};
use photophore::motion::{Character, spring_from};
use photophore::palette::Scheme;
use photophore::shape::Softness;
use photophore::theme::{Direction, Finish, Look, Mode, Theme, rtl_language};
use photophore::{install, look, theme};

/// Runs frames of 1/60 s from `*t` on, and returns the look of the last one.
fn frames(ctx: &Context, t: &mut f64, n: usize, system: Option<SystemTheme>) -> Look {
    let mut seen = None;
    for _ in 0..n {
        *t += 1.0 / 60.0;
        let input = RawInput {
            predicted_dt: 1.0 / 60.0,
            time: Some(*t),
            system_theme: system,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| seen = Some(look(ui)));
        out.textures_delta.clear();
    }
    seen.expect("at least one frame")
}

fn near(a: Color32, b: Color32, by: u8) -> bool {
    a.to_array()
        .iter()
        .zip(b.to_array())
        .all(|(x, y)| x.abs_diff(y) <= by)
}

#[test]
fn without_install_the_default_theme_is_used() {
    let ctx = Context::default();
    let look = frames(&ctx, &mut 0.0, 1, None);
    assert_eq!(look.tokens, Scheme::BLUE.tokens(true));
    assert_eq!(look.finish, Finish::Soft);
    assert_eq!(look.softness, Softness::Soft);
    assert_eq!(look.character, Character::Snappy);
}

#[test]
fn install_is_read_back() {
    let ctx = Context::default();
    let chosen = Theme::new(Scheme::PURPLE).finish(Finish::Clay);
    install(&ctx, chosen);
    assert_eq!(theme(&ctx), chosen);
}

#[test]
fn system_mode_follows_the_system() {
    let ctx = Context::default();
    let look = frames(&ctx, &mut 0.0, 60, Some(SystemTheme::Light));
    assert_eq!(look.night, 0.0);
    assert_eq!(look.tokens, Scheme::BLUE.tokens(false));

    let ctx = Context::default();
    assert_eq!(frames(&ctx, &mut 0.0, 60, None).night, 1.0);

    let ctx = Context::default();
    install(&ctx, Theme::default().mode(Mode::Light));
    assert_eq!(
        frames(&ctx, &mut 0.0, 60, Some(SystemTheme::Dark)).night,
        0.0
    );
}

#[test]
fn a_change_of_scheme_glides() {
    let (ctx, mut t) = (Context::default(), 0.0);
    install(&ctx, Theme::new(Scheme::BLUE).mode(Mode::Dark));
    frames(&ctx, &mut t, 60, None);
    install(&ctx, Theme::new(Scheme::PURPLE).mode(Mode::Dark));
    let accent = frames(&ctx, &mut t, 1, None).tokens.accent;
    assert_ne!(accent, Scheme::BLUE.tokens(true).accent);
    assert_ne!(accent, Scheme::PURPLE.tokens(true).accent);
    assert_eq!(
        frames(&ctx, &mut t, 90, None).tokens,
        Scheme::PURPLE.tokens(true)
    );
}

#[test]
fn a_change_made_mid_glide_starts_from_where_it_is() {
    let (ctx, mut t) = (Context::default(), 0.0);
    install(&ctx, Theme::new(Scheme::BLUE).mode(Mode::Dark));
    frames(&ctx, &mut t, 60, None);
    install(&ctx, Theme::new(Scheme::YELLOW).mode(Mode::Dark));
    let mid = frames(&ctx, &mut t, 6, None).tokens.accent;
    install(&ctx, Theme::new(Scheme::GREEN).mode(Mode::Dark));
    let next = frames(&ctx, &mut t, 1, None).tokens.accent;
    assert!(near(next, mid, 12), "{mid:?} then {next:?}");
}

#[test]
fn finish_softness_and_character_switch_at_once() {
    let (ctx, mut t) = (Context::default(), 0.0);
    frames(&ctx, &mut t, 1, None);
    install(
        &ctx,
        Theme::default()
            .finish(Finish::Satin)
            .softness(Softness::Round)
            .character(Character::Crisp),
    );
    let look = frames(&ctx, &mut t, 1, None);
    assert_eq!(
        (look.finish, look.softness, look.character),
        (Finish::Satin, Softness::Round, Character::Crisp)
    );
}

#[test]
fn the_floating_finish_follows_the_theme_unless_set() {
    assert_eq!(Theme::default().floating_finish, None);
    let (ctx, mut t) = (Context::default(), 0.0);
    install(&ctx, Theme::default().finish(Finish::Clay));
    assert_eq!(frames(&ctx, &mut t, 1, None).floating_finish, Finish::Clay);
    install(
        &ctx,
        Theme::default()
            .finish(Finish::Clay)
            .floating_finish(Finish::Satin),
    );
    let look = frames(&ctx, &mut t, 1, None);
    assert_eq!(
        (look.finish, look.floating_finish),
        (Finish::Clay, Finish::Satin)
    );
    install(
        &ctx,
        Theme::default()
            .floating_finish(Finish::Satin)
            .finish(Finish::Soft),
    );
    assert_eq!(frames(&ctx, &mut t, 1, None).floating_finish, Finish::Satin);
}

#[test]
fn reduced_motion_makes_springs_plain() {
    let ctx = Context::default();
    install(&ctx, Theme::default().reduced_motion(true));
    let (mut t, mut highest, mut last) = (0.0_f64, 0.0_f32, 0.0_f32);
    for _ in 0..30 {
        t += 1.0 / 60.0;
        let input = RawInput {
            predicted_dt: 1.0 / 60.0,
            time: Some(t),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            last = spring_from(
                ui,
                egui::Id::unique("x"),
                0.0,
                1.0,
                Character::Bouncy.touch(),
            )
        });
        out.textures_delta.clear();
        highest = highest.max(last);
    }
    assert!(highest <= 1.0005, "{highest}");
    assert_eq!(last, 1.0);
}

#[test]
fn languages_written_from_the_right() {
    for tag in [
        "he", "he-IL", "iw", "ar", "ar-EG", "fa", "ur", "yi", "HE_il",
    ] {
        assert!(rtl_language(tag), "{tag}");
    }
    for tag in ["en", "en-US", "de-DE", "", "hebrew", "heb"] {
        assert!(!rtl_language(tag), "{tag}");
    }
}

#[test]
fn a_fixed_direction_is_kept() {
    assert_eq!(Theme::default().direction, Direction::Auto);
    let ctx = Context::default();
    install(&ctx, Theme::default().direction(Direction::Rtl));
    assert!(frames(&ctx, &mut 0.0, 1, None).rtl);
    install(&ctx, Theme::default().direction(Direction::Ltr));
    assert!(!frames(&ctx, &mut 1.0, 1, None).rtl);
}
