//! The empty state: what would be here, and the one thing to do about it.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::feedback::EmptyState;
use photophore::theme::{Direction, Mode, Theme};

struct E {
    pressed: u32,
    card: bool,
}

fn empty(theme: Theme, card: bool) -> Harness<'static, E> {
    Harness::builder()
        .with_size(vec2(420.0, 260.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .build_ui_state(
            move |ui: &mut Ui, e: &mut E| {
                photophore::install(ui.ctx(), theme);
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                if EmptyState::new("layers", "No shows yet")
                    .detail("A show holds your cues and lights.")
                    .action("New show", "plus")
                    .card(e.card)
                    .show(ui)
                {
                    e.pressed += 1;
                }
            },
            E { pressed: 0, card },
        )
}

#[test]
fn the_action_is_a_button() {
    let mut h = empty(Theme::default(), true);
    h.run();
    h.event(Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
    let button = h.get_by_role_and_label(Role::Button, "New show");
    assert!(button.accesskit_node().is_focused(), "Tab reaches it");
    for pressed in [true, false] {
        h.event(Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    h.run();
    assert_eq!(h.state().pressed, 1, "Enter presses it");
    h.get_by_role_and_label(Role::Button, "New show").click();
    h.run();
    assert_eq!(h.state().pressed, 2);
}

#[test]
fn words_are_the_apps() {
    let mut h = empty(Theme::default(), true);
    h.run();
    assert!(h.query_by_label("No shows yet").is_some());
    assert!(
        h.query_by_label("A show holds your cues and lights.")
            .is_some()
    );
}

/// Whether the card is drawn: a pixel just inside its corner differs from the page.
fn card_drawn(card: bool) -> bool {
    let mut h = Harness::builder()
        .with_size(vec2(420.0, 260.0))
        .wgpu()
        .build_ui(move |ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default().mode(Mode::Light));
            let look = photophore::look(ui);
            ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
            EmptyState::new("layers", "No shows yet")
                .card(card)
                .show(ui);
        });
    h.run();
    let image = h.render().unwrap();
    // (Below the empty state, on the page; and just inside where the card's corner is.)
    let (page, inside) = (image.get_pixel(40, 240).0, image.get_pixel(40, 30).0);
    page != inside
}

#[test]
fn without_a_card() {
    assert!(card_drawn(true));
    assert!(!card_drawn(false));
}

#[test]
fn empty_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "empty_night"),
        (Mode::Light, Direction::Rtl, "empty_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(400.0, 230.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui: &mut Ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let (title, detail, action) = if look.rtl {
                    (
                        "אין עדיין מופעים",
                        "מופע מחזיק את הקיוז והאורות שלך.",
                        "מופע חדש",
                    )
                } else {
                    (
                        "No shows yet",
                        "A show holds your cues and lights.",
                        "New show",
                    )
                };
                ui.add_space(8.0);
                EmptyState::new("layers", title)
                    .detail(detail)
                    .action(action, "plus")
                    .show(ui);
            });
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn hebrew_words_keep_their_spaces() {
    // The title's width is the width of all its words and the spaces between.
    let width = |title: &'static str| {
        let mut h =
            Harness::builder()
                .with_size(vec2(420.0, 260.0))
                .build_ui(move |ui: &mut Ui| {
                    photophore::install(ui.ctx(), Theme::default().direction(Direction::Rtl));
                    EmptyState::new("layers", title).show(ui);
                });
        h.run();
        let shapes = h.output().shapes.clone();
        let xs: Vec<f32> = shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some([t.pos.x, t.pos.x + t.galley.size().x]),
                _ => None,
            })
            .flatten()
            .collect();
        xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min)
    };
    let spaced = width("אין עדיין מופעים");
    let joined = width("איןעדייןמופעים");
    assert!(
        spaced > joined + 4.0,
        "spaces take room: {spaced} vs {joined}"
    );
}
