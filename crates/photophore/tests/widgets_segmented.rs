//! Segmented control: Raised, and Block as the option.

use egui::accesskit::{Role, Toggled};
use egui::{Color32, Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Response, Ui, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::palette::Scheme;
use photophore::text::install_fonts;
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::{Segmented, SegmentedLook, SegmentedSize};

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
}

fn three(current: &mut usize) -> Segmented<'_, usize> {
    Segmented::new(current)
        .item(0, "One")
        .item(1, "Two")
        .item(2, "Three")
        .width(300.0)
}

fn press(k: Key, pressed: bool) -> Event {
    Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_click_chooses() {
    let mut current = 0;
    let mut p = Page::new(Theme::default());
    let r = p.frame(vec![], |ui| ui.add(three(&mut current))).0;
    let at = Pos2::new(r.rect.left() + r.rect.width() * 0.85, r.rect.center().y);
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    p.frame(vec![Event::PointerMoved(at)], |ui| {
        ui.add(three(&mut current))
    });
    p.frame(vec![button(true)], |ui| ui.add(three(&mut current)));
    p.frame(vec![button(false)], |ui| ui.add(three(&mut current)));
    assert_eq!(current, 2);
}

#[test]
fn arrows_move_the_choice_and_turn_over_from_the_right() {
    for (direction, after) in [(Direction::Ltr, 2), (Direction::Rtl, 0)] {
        let mut current = 1;
        let mut p = Page::new(Theme::default().direction(direction));
        for e in [
            press(Key::Tab, true),
            press(Key::Tab, false),
            press(Key::ArrowRight, true),
            press(Key::ArrowRight, false),
        ] {
            p.frame(vec![e], |ui| ui.add(three(&mut current)));
        }
        assert_eq!(current, after, "{direction:?}");
    }
}

#[test]
fn from_the_right_the_first_item_is_at_the_right() {
    let mut current = 0;
    let harness = Harness::new_ui(|ui| {
        photophore::install(ui.ctx(), Theme::default().direction(Direction::Rtl));
        ui.add(three(&mut current));
    });
    let one = harness
        .get_by_role_and_label(Role::RadioButton, "One")
        .rect();
    let three = harness
        .get_by_role_and_label(Role::RadioButton, "Three")
        .rect();
    assert!(one.center().x > three.center().x, "{one:?} {three:?}");
}

#[test]
fn the_marker_glides() {
    let accent = Scheme::BLUE.tokens(true).accent;
    let marker_x = |shapes: &[egui::epaint::ClippedShape]| {
        shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Path(path) if path.fill == accent => {
                    Some(path.points.iter().map(|q| q.x).sum::<f32>() / path.points.len() as f32)
                }
                _ => None,
            })
            .expect("a marker")
    };
    let mut current = 0;
    let mut p = Page::new(Theme::default().mode(Mode::Dark));
    let mut first = (Rect::NOTHING, 0.0);
    for _ in 0..30 {
        let (r, shapes) = p.frame(vec![], |ui| {
            ui.add(three(&mut current).look(SegmentedLook::Block))
        });
        first = (r.rect, marker_x(&shapes));
    }
    let (rect, start) = first;
    current = 2;
    let mut mid = 0.0;
    for _ in 0..4 {
        mid = marker_x(
            &p.frame(vec![], |ui| {
                ui.add(three(&mut current).look(SegmentedLook::Block))
            })
            .1,
        );
    }
    let end_cell = rect.left() + 3.0 + (rect.width() - 6.0) * 5.0 / 6.0;
    assert!(
        mid > start + 5.0 && mid < end_cell - 5.0,
        "start {start}, mid {mid}, end {end_cell}"
    );
    let _ = Color32::WHITE;
}

#[test]
fn each_cell_says_what_it_is() {
    let mut current = 1;
    let harness = Harness::new_ui(|ui| {
        ui.add(
            Segmented::new(&mut current)
                .item(0, "Night")
                .item(1, "Day")
                .icon_item(2, "sun", "Auto"),
        );
    });
    assert_eq!(
        harness
            .get_by_role_and_label(Role::RadioButton, "Day")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::RadioButton, "Night")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
    harness.get_by_role_and_label(Role::RadioButton, "Auto");
}

#[test]
fn segmented_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, name) in [
        (Mode::Dark, "segmented_night"),
        (Mode::Light, "segmented_day"),
    ] {
        let mut harness = Harness::builder()
            .with_size(vec2(440.0, 300.0))
            .with_pixels_per_point(2.0)
            .wgpu()
            .build_ui(move |ui| {
                photophore::install(ui.ctx(), Theme::default().mode(mode));
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        let mut a = 1;
                        ui.add(
                            Segmented::new(&mut a)
                                .item(0, "Overview")
                                .item(1, "Cues")
                                .item(2, "Lights")
                                .item(3, "Settings")
                                .width(400.0),
                        );
                        ui.add_space(12.0);
                        let mut b = 0;
                        ui.add(
                            Segmented::new(&mut b)
                                .item(0, "Night")
                                .item(1, "Day")
                                .item(2, "Auto")
                                .look(SegmentedLook::Block)
                                .width(300.0),
                        );
                        ui.add_space(12.0);
                        let mut c = 2;
                        ui.add(
                            Segmented::new(&mut c)
                                .icon_item(0, "list", "List")
                                .icon_item(1, "grid", "Grid")
                                .icon_item(2, "layers", "Layers"),
                        );
                        ui.add_space(12.0);
                        let mut d = 0;
                        ui.add(
                            Segmented::new(&mut d)
                                .item(0, "שבוע")
                                .item(1, "חודש")
                                .item(2, "שנה")
                                .size(SegmentedSize::Small)
                                .width(240.0),
                        );
                        ui.add_space(12.0);
                        let mut e = 1;
                        ui.add(
                            Segmented::new(&mut e)
                                .item(0, "On")
                                .item(1, "Off")
                                .enabled(false)
                                .width(200.0),
                        );
                    });
                });
            });
        harness.run_steps(3);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
    results.unwrap();
}

#[test]
fn the_focus_goes_with_the_arrows() {
    // After an arrow the newly chosen item has the focus, so the next arrow goes on from it.
    let mut current = 0;
    let mut p = Page::new(Theme::default());
    for e in [
        press(Key::Tab, true),
        press(Key::Tab, false),
        press(Key::ArrowRight, true),
        press(Key::ArrowRight, false),
        press(Key::ArrowRight, true),
        press(Key::ArrowRight, false),
    ] {
        p.frame(vec![e], |ui| ui.add(three(&mut current)));
    }
    assert_eq!(current, 2);
}
