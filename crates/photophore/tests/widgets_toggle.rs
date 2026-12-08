//! Toggle, Checkbox, Radio: Inset.

use egui::accesskit::{Role, Toggled};
use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Response, Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::text::install_fonts;
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::{Checkbox, Radio, Toggle, ToggleSize};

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
    fn frame(
        &mut self,
        events: Vec<Event>,
        add: impl FnOnce(&mut Ui) -> Response,
    ) -> (Response, Vec<egui::epaint::ClippedShape>) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            events,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut add = Some(add);
        let mut got = None;
        let mut out = self
            .ctx
            .run_ui(input, |ui| got = Some((add.take().unwrap())(ui)));
        out.textures_delta.clear();
        (got.expect("drawn"), out.shapes)
    }
    fn click(&mut self, at: Pos2, add: &mut dyn FnMut(&mut Ui) -> Response) -> Response {
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at)], |ui| add(ui));
        self.frame(vec![button(true)], |ui| add(ui));
        self.frame(vec![button(false)], |ui| add(ui)).0
    }
    fn key(&mut self, k: Key, add: &mut dyn FnMut(&mut Ui) -> Response) {
        for pressed in [true, false] {
            let e = Event::Key {
                key: k,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            self.frame(vec![e], |ui| add(ui));
        }
    }
}

#[test]
fn a_click_flips_and_space_flips() {
    let mut on = false;
    let mut p = Page::new(Theme::default());
    let r = p
        .frame(vec![], |ui| ui.add(Toggle::new(&mut on).label("Wi-Fi")))
        .0;
    p.click(r.rect.center(), &mut |ui| {
        ui.add(Toggle::new(&mut on).label("Wi-Fi"))
    });
    assert!(on);
    p.key(Key::Tab, &mut |ui| {
        ui.add(Toggle::new(&mut on).label("Wi-Fi"))
    });
    p.key(Key::Space, &mut |ui| {
        ui.add(Toggle::new(&mut on).label("Wi-Fi"))
    });
    assert!(!on, "space flipped it back");

    let mut checked = false;
    let mut p = Page::new(Theme::default());
    let r = p
        .frame(vec![], |ui| {
            ui.add(Checkbox::new(&mut checked).label("Remember"))
        })
        .0;
    // the label is part of the hit area
    let at = Pos2::new(r.rect.right() - 4.0, r.rect.center().y);
    p.click(at, &mut |ui| {
        ui.add(Checkbox::new(&mut checked).label("Remember"))
    });
    assert!(checked);
}

#[test]
fn radios_choose_one() {
    let mut chosen = 0;
    let mut p = Page::new(Theme::default());
    let mut rects = Vec::new();
    p.frame(vec![], |ui| {
        for (i, name) in ["One", "Two", "Three"].into_iter().enumerate() {
            rects.push(ui.add(Radio::new(&mut chosen, i, name)).rect);
        }
        ui.allocate_response(vec2(0.0, 0.0), egui::Sense::hover())
    });
    let at = rects[2].center();
    p.click(at, &mut |ui| {
        for (i, name) in ["One", "Two", "Three"].into_iter().enumerate() {
            ui.add(Radio::new(&mut chosen, i, name));
        }
        ui.allocate_response(vec2(0.0, 0.0), egui::Sense::hover())
    });
    assert_eq!(chosen, 2);
}

/// Where the knob of a switch drawn alone stands: the x of its middle, over the switch's width.
fn knob_place(direction: Direction, on: bool) -> f32 {
    let mut p = Page::new(Theme::default().direction(direction));
    let mut state = on;
    let mut out = (egui::Rect::NOTHING, Vec::new());
    for _ in 0..90 {
        let (r, shapes) = p.frame(vec![], |ui| ui.add(Toggle::new(&mut state)));
        out = (r.rect, shapes);
    }
    let (rect, shapes) = out;
    // the knob is the last filled shape: a white or light disc; take the last convex path's middle
    let knob = shapes
        .iter()
        .rev()
        .find_map(|s| match &s.shape {
            egui::Shape::Path(path)
                if path.fill != egui::Color32::TRANSPARENT && path.points.len() > 8 =>
            {
                let n = path.points.len() as f32;
                Some(path.points.iter().map(|q| q.x).sum::<f32>() / n)
            }
            _ => None,
        })
        .expect("a knob");
    (knob - rect.left()) / rect.width()
}

#[test]
fn the_knob_moves_to_the_end_and_from_the_right_to_the_start() {
    assert!(knob_place(Direction::Ltr, true) > 0.6);
    assert!(knob_place(Direction::Ltr, false) < 0.4);
    assert!(knob_place(Direction::Rtl, true) < 0.4);
    assert!(knob_place(Direction::Rtl, false) > 0.6);
}

#[test]
fn the_sizes() {
    let mut p = Page::new(Theme::default());
    for (size, w, h, side) in [
        // (What is drawn is 22 high at the smallest; what takes a click is never under 24.)
        (ToggleSize::Small, 36.0, 24.0, 24.0),
        // (The inspector's switch, row 37's board.)
        (ToggleSize::Compact, 40.0, 24.0, 24.0),
        (ToggleSize::Regular, 46.0, 28.0, 24.0),
        (ToggleSize::Large, 56.0, 34.0, 26.0),
    ] {
        let mut on = false;
        let r = p
            .frame(vec![], |ui| ui.add(Toggle::new(&mut on).size(size)))
            .0;
        assert_eq!(r.rect.size(), vec2(w, h), "{size:?}");
        let mut c = false;
        let r = p
            .frame(vec![], |ui| ui.add(Checkbox::new(&mut c).size(size)))
            .0;
        assert_eq!(r.rect.size(), vec2(side, side), "{size:?}");
    }
}

#[test]
fn they_say_what_they_are() {
    let mut on = true;
    let mut checked = false;
    let mut chosen = 1;
    let harness = Harness::new_ui(|ui| {
        ui.add(Toggle::new(&mut on).label("Wi-Fi"));
        ui.add(Checkbox::new(&mut checked).label("Remember"));
        ui.add(Checkbox::new(&mut checked).mixed(true).label("All"));
        ui.add(Radio::new(&mut chosen, 1, "Night"));
        ui.add(Radio::new(&mut chosen, 2, "Day"));
    });
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Switch, "Wi-Fi")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::CheckBox, "Remember")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::CheckBox, "All")
            .accesskit_node()
            .toggled(),
        Some(Toggled::Mixed)
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::RadioButton, "Night")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::RadioButton, "Day")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
}

#[test]
fn a_disabled_one_does_not_change() {
    let mut on = false;
    let mut p = Page::new(Theme::default());
    let r = p
        .frame(vec![], |ui| ui.add(Toggle::new(&mut on).enabled(false)))
        .0;
    p.click(r.rect.center(), &mut |ui| {
        ui.add(Toggle::new(&mut on).enabled(false))
    });
    assert!(!on);
}

#[test]
fn toggles_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [(Mode::Dark, "toggles_night"), (Mode::Light, "toggles_day")] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 300.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                ui.add_space(12.0);
                for (size, label) in [
                    (ToggleSize::Small, "Small"),
                    (ToggleSize::Regular, "Regular"),
                    (ToggleSize::Large, "Large"),
                ] {
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        let (mut off, mut on) = (false, true);
                        ui.add(Toggle::new(&mut off).size(size).label(label));
                        ui.add_space(16.0);
                        ui.add(Toggle::new(&mut on).size(size).label(label));
                        ui.add_space(16.0);
                        ui.add(Toggle::new(&mut on).size(size).enabled(false).name("Off"));
                    });
                    ui.add_space(8.0);
                }
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    let (mut a, mut b) = (false, true);
                    ui.add(Checkbox::new(&mut a).label("Empty"));
                    ui.add_space(12.0);
                    ui.add(Checkbox::new(&mut b).label("Checked"));
                    ui.add_space(12.0);
                    ui.add(Checkbox::new(&mut a).mixed(true).label("Mixed"));
                    ui.add_space(12.0);
                    ui.add(Checkbox::new(&mut b).enabled(false).label("Off"));
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    let mut chosen = 1;
                    ui.add(Radio::new(&mut chosen, 1, "Night"));
                    ui.add_space(12.0);
                    ui.add(Radio::new(&mut chosen, 2, "Day"));
                    ui.add_space(12.0);
                    ui.add(Radio::new(&mut chosen, 3, "יום ולילה"));
                });
            });
        harness.run_steps(40);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}
