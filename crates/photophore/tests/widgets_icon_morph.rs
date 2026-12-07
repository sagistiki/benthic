//! `IconButton::morph`: a button with two states whose icon bends between them (Morph, row 63).

use egui::accesskit::Role;
use egui::{Context, Ui, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photophore::theme::Theme;
use photophore::widgets::IconButton;

fn button(theme: Theme) -> Harness<'static, bool> {
    Harness::builder()
        .with_size(vec2(200.0, 100.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, playing: &mut bool| {
                photophore::install(ui.ctx(), theme);
                if ui
                    .add(IconButton::new("play", "Play").morph("pause", "Pause", *playing))
                    .clicked()
                {
                    *playing = !*playing;
                }
            },
            false,
        )
}

/// The moments of a morph drawn so far (in 64ths), from the textures' names.
fn moments(ctx: &Context) -> Vec<i32> {
    let manager = ctx.tex_manager();
    let manager = manager.read();
    manager
        .allocated()
        .filter_map(|(_, meta)| {
            let rest = meta.name.strip_prefix("photophore-morph-play-pause-")?;
            rest.split('-').next()?.parse().ok()
        })
        .collect()
}

#[test]
fn the_button_says_its_state() {
    let mut h = button(Theme::default());
    h.run();
    assert!(h.query_by_role_and_label(Role::Button, "Play").is_some());
    *h.state_mut() = true;
    h.run();
    assert!(h.query_by_role_and_label(Role::Button, "Pause").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "Play").is_none());
}

#[test]
fn the_icon_bends_between() {
    let mut h = button(Theme::default());
    h.run();
    assert!(moments(&h.ctx).is_empty(), "at rest it is the icon itself");
    *h.state_mut() = true;
    h.step();
    h.step();
    let seen = moments(&h.ctx);
    assert!(
        seen.iter().any(|s| *s > 0 && *s < 64),
        "a moment between play and pause is drawn: {seen:?}"
    );
    h.run();
}

#[test]
fn a_morph_turns_around() {
    let mut h = button(Theme::default());
    h.run();
    *h.state_mut() = true;
    for _ in 0..4 {
        h.step();
    }
    let before = moments(&h.ctx);
    let reached = before.iter().copied().max().unwrap();
    assert!(reached > 8 && reached < 64, "on its way: {reached}");
    *h.state_mut() = false;
    h.step();
    let new: Vec<i32> = moments(&h.ctx)
        .into_iter()
        .filter(|s| !before.contains(s))
        .collect();
    let next = new.iter().copied().max().unwrap_or(reached);
    assert!(
        (next - reached).abs() <= 16,
        "it goes back from where it was, no jump: {next} after {reached}"
    );
    h.run();
}

#[test]
fn reduced_motion_swaps() {
    let mut h = button(Theme::default().reduced_motion(true));
    h.run();
    *h.state_mut() = true;
    h.run();
    assert!(
        moments(&h.ctx).is_empty(),
        "no moment between: {:?}",
        moments(&h.ctx)
    );
    assert!(h.query_by_role_and_label(Role::Button, "Pause").is_some());
}

#[test]
fn a_button_can_switch_its_icon_off() {
    let mut h = Harness::builder()
        .with_size(vec2(200.0, 100.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            |ui: &mut Ui, hidden: &mut bool| {
                photophore::install(ui.ctx(), Theme::default());
                ui.add(
                    IconButton::new("eye", "Hide")
                        .morph("eye", "Show", *hidden)
                        .to_variant(photophore::icon::Variant::Slashed),
                );
            },
            false,
        );
    h.run();
    *h.state_mut() = true;
    h.step();
    h.step();
    let manager = h.ctx.tex_manager();
    let names: Vec<String> = manager
        .read()
        .allocated()
        .map(|(_, meta)| meta.name.clone())
        .collect();
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("photophore-morph-eye-eye-")),
        "the eye bends into the eye switched off: {names:?}"
    );
    h.run();
    assert!(h.query_by_role_and_label(Role::Button, "Show").is_some());
}
