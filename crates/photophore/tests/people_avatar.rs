//! People as Disc avatars (row 39): initials on a tint of their colour, a dot for who is
//! here, a group with "+N".

use egui::accesskit::Role;
use egui::{Ui, vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::people::{Avatar, AvatarGroup, initials_of, seed_of};
use photophore::theme::{Direction, Mode, Theme};

#[test]
fn the_same_name_is_the_same_person() {
    // Fixed numbers: a name keeps its face across runs and machines.
    // FNV-1a, as in the approved engine: fixed for every run and machine.
    let fnv = "Maya".bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    assert_eq!(seed_of("Maya"), fnv);
    assert_eq!(seed_of("Maya"), seed_of("Maya"));
    assert_ne!(seed_of("Maya"), seed_of("Noam"));
    assert_eq!(
        Avatar::of_name("דנה לוי").colour_of(),
        Avatar::of_name("דנה לוי").colour_of()
    );
}

#[test]
fn initials_of_any_name() {
    assert_eq!(initials_of("Maya Cohen"), "MC");
    assert_eq!(initials_of("Maya"), "MA");
    assert_eq!(initials_of("noam bar el"), "NE");
    assert_eq!(initials_of("דנה לוי"), "דל");
    assert_eq!(initials_of("x"), "X");
    assert_eq!(initials_of(""), "?");
    assert_eq!(initials_of("   "), "?");
    assert_eq!(initials_of("🎧 dj"), "🎧D");
}

fn one(theme: Theme) -> Harness<'static> {
    Harness::builder()
        .with_size(vec2(200.0, 120.0))
        .build_ui(move |ui: &mut Ui| {
            photophore::install(ui.ctx(), theme);
            ui.add(Avatar::of_name("Maya Cohen").size(56.0).here(true));
        })
}

#[test]
fn an_avatar_is_named() {
    let mut h = one(Theme::default());
    h.run();
    assert!(
        h.query_by_role_and_label(Role::Image, "Maya Cohen")
            .is_some()
    );
}

/// Where the dot is: the bright green pixels' middle, against the avatar's middle.
fn dot_side(h: &mut Harness<'_>) -> f32 {
    let image = h.render().expect("rendered");
    let (w, _) = image.dimensions();
    let (mut sum, mut n) = (0.0, 0.0);
    for (x, _, px) in image.enumerate_pixels() {
        let [r, g, b, _] = px.0;
        if g > 150 && r < 140 && b < 180 && g as i32 - r as i32 > 50 {
            sum += x as f32;
            n += 1.0;
        }
    }
    assert!(n > 4.0, "a green dot is drawn");
    let avatar_middle = 28.0 * w as f32 / 200.0 + 8.0 * w as f32 / 200.0;
    sum / n - avatar_middle
}

#[test]
fn the_dot_is_at_the_bottom_end() {
    let mut h = Harness::builder()
        .with_size(vec2(200.0, 120.0))
        .wgpu()
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            ui.add(Avatar::of_name("Maya Cohen").size(56.0).here(true));
        });
    h.run();
    assert!(dot_side(&mut h) > 10.0, "English: toward the right");
    let mut h = Harness::builder()
        .with_size(vec2(200.0, 120.0))
        .wgpu()
        .build_ui(|ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default().direction(Direction::Rtl));
            ui.add(Avatar::of_name("Maya Cohen").size(56.0).here(true));
        });
    h.run();
    assert!(dot_side(&mut h) < -10.0, "Hebrew: toward the left");
}

#[test]
fn a_large_group() {
    let people: Vec<Avatar> = (0..1000)
        .map(|i| Avatar::initials(["MA", "NO", "DL", "TK", "RB"][i % 5]))
        .collect();
    let mut h = Harness::builder()
        .with_size(vec2(400.0, 120.0))
        .build_ui(move |ui: &mut Ui| {
            photophore::install(ui.ctx(), Theme::default());
            ui.add(AvatarGroup::new(&people));
        });
    h.run();
    assert_eq!(
        h.query_all_by_role(Role::Image).count(),
        4,
        "four are drawn"
    );
    assert!(h.query_by_label("+996").is_some(), "and how many more");
}

#[test]
fn avatars_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "avatars_night"),
        (Mode::Light, Direction::Rtl, "avatars_day_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(320.0, 160.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui: &mut Ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode).direction(direction));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let names = ["Maya", "Noam", "דנה לוי", "Tal Katz", "Roni Ben"];
                ui.horizontal(|ui| {
                    for (i, size) in [24.0, 32.0, 40.0, 56.0].into_iter().enumerate() {
                        ui.add(Avatar::of_name(names[i]).size(size).here(i >= 2));
                        ui.add_space(8.0);
                    }
                });
                ui.add_space(16.0);
                let group: Vec<Avatar> = names
                    .iter()
                    .chain(&["Lior", "Gal"])
                    .map(|n| Avatar::of_name(n))
                    .collect();
                ui.add(AvatarGroup::new(&group));
            });
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn initials_read_on_every_colour() {
    use photophore::palette::{Scheme, contrast};
    for mode in [Mode::Dark, Mode::Light] {
        let mut h =
            Harness::builder()
                .with_size(vec2(600.0, 120.0))
                .build_ui(move |ui: &mut Ui| {
                    photophore::install(ui.ctx(), Theme::default().mode(mode));
                    ui.horizontal(|ui| {
                        for (_, scheme) in Scheme::PALETTE {
                            ui.add(Avatar::initials("AB").colour(scheme.colour()).size(24.0));
                        }
                    });
                });
        h.run();
        photophore::record::start(&h.ctx);
        h.run();
        let lines = photophore::record::take(&h.ctx);
        assert_eq!(lines.len(), 11, "every avatar's initials are recorded");
        for line in lines {
            let under = line.under.expect("the disc under them is known");
            let c = contrast(line.ink, under);
            assert!(
                c >= 4.5,
                "{mode:?}: {:?} on {:?} reads at {c}",
                line.ink,
                under
            );
        }
    }
}
