//! Swatches (row 37's colour section): the palette as discs spread over the width; the chosen
//! one smaller in a ring in the accent with a clear gap between. A radio group.

use egui::accesskit::{Role, Toggled};
use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, Rect, Ui, UiBuilder, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::Swatches;

const PALETTE: [u32; 8] = [
    0x3e7da0, 0x8e7dbe, 0xe4c1f9, 0xd88c9a, 0xee6055, 0xffd97d, 0x60d394, 0xa9def9,
];
const NAMES: [&str; 8] = [
    "Blue", "Violet", "Lilac", "Rose", "Red", "Sun", "Green", "Sky",
];

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

struct S {
    chosen: usize,
    count: usize,
    width: f32,
    changed: usize,
}

fn swatches(theme: Theme, count: usize, width: f32) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(360.0, 80.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(120)
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                photophore::install(ui.ctx(), theme);
                let look = photophore::look(ui);
                ui.painter()
                    .with_clip_rect(ui.ctx().content_rect())
                    .rect_filled(ui.ctx().content_rect(), 0.0, look.tokens.bg);
                let colours: Vec<Color32> = (0..s.count)
                    .map(|i| rgb(PALETTE[i % PALETTE.len()]))
                    .collect();
                let names: Vec<String> = (0..s.count)
                    .map(|i| format!("{} {}", NAMES[i % NAMES.len()], i))
                    .collect();
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_size(pos2(20.0, 20.0), vec2(s.width, 40.0))),
                );
                if child
                    .add(Swatches::new(&mut s.chosen, &colours).names(&names))
                    .changed()
                {
                    s.changed += 1;
                }
            },
            S {
                chosen: 0,
                count,
                width,
                changed: 0,
            },
        )
}

fn swatch<'h>(h: &'h Harness<'_, S>, i: usize) -> egui_kittest::Node<'h> {
    let end = format!(" {i}");
    h.get_by(move |n| n.role() == Role::RadioButton && n.label().is_some_and(|l| l.ends_with(&end)))
}

fn click_at(h: &mut Harness<'static, S>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run();
}

fn press_key(h: &mut Harness<'static, S>, key: Key) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    h.run();
}

#[test]
fn a_click_chooses_a_colour() {
    let mut h = swatches(Theme::default(), 8, 276.0);
    h.run();
    let at = swatch(&h, 4).rect().center();
    click_at(&mut h, at);
    assert_eq!(h.state().chosen, 4);
    assert_eq!(h.state().changed, 1);
    // A radio button is checked (AccessKit's toggled), as the kit's Radio.
    assert_eq!(
        swatch(&h, 4).accesskit_node().toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        swatch(&h, 0).accesskit_node().toggled(),
        Some(Toggled::False)
    );
}

#[test]
fn the_swatches_are_where_the_board_has_them() {
    // Discs 20 across, the first and last 11 in from the ends, the rest evenly between. Each
    // swatch is pressed in its share of the row (halfway to its neighbours, the ends to the
    // edges), so the targets meet with no gaps and are wider than a disc.
    let step = (276.0 - 22.0) / 7.0;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut h = swatches(Theme::default().direction(direction), 8, 276.0);
        h.run();
        let rects: Vec<Rect> = (0..8).map(|i| swatch(&h, i).rect()).collect();
        // From the reading start: `along(x)` is how far in from the start `x` is.
        let along = |x: f32| match direction {
            Direction::Rtl => 296.0 - x,
            _ => x - 20.0,
        };
        let ends = |r: &Rect| match direction {
            Direction::Rtl => (along(r.right()), along(r.left())),
            _ => (along(r.left()), along(r.right())),
        };
        assert!(
            ends(&rects[0]).0.abs() < 0.6,
            "{direction:?}: the first from the start"
        );
        assert!(
            (ends(&rects[7]).1 - 276.0).abs() < 0.6,
            "the last to the end"
        );
        for i in 0..7 {
            let between = 11.0 + (i as f32 + 0.5) * step;
            assert!(
                (ends(&rects[i]).1 - between).abs() < 0.6,
                "{direction:?} {i}"
            );
            assert!(
                (ends(&rects[i + 1]).0 - between).abs() < 0.6,
                "{direction:?} {i}"
            );
        }
        for r in &rects {
            assert!(
                r.width() >= 24.0 && r.height() >= 24.0,
                "a target of 24: {r:?}"
            );
        }
    }
}

#[test]
fn the_chosen_one_has_a_ring() {
    // The chosen disc is 16 across in a ring 24 across, 2 wide, in the accent (lighter by night),
    // with the ground between them.
    for mode in [Mode::Light, Mode::Dark] {
        let theme = Theme::default().mode(mode);
        let mut h = swatches(theme, 8, 276.0);
        h.state_mut().chosen = 3;
        h.run();
        let c = swatch(&h, 3).rect().center();
        let image = h.render().expect("rendered");
        let scale = image.width() as f32 / 360.0;
        let px = |p: Pos2| {
            let p = image.get_pixel((p.x * scale) as u32, (p.y * scale) as u32);
            Color32::from_rgb(p[0], p[1], p[2])
        };
        let close = |a: Color32, b: Color32| {
            (a.r() as i32 - b.r() as i32).abs() < 12
                && (a.g() as i32 - b.g() as i32).abs() < 12
                && (a.b() as i32 - b.b() as i32).abs() < 12
        };
        let colour = rgb(PALETTE[3]);
        assert!(
            close(px(c + vec2(6.0, 0.0)), colour),
            "the disc reaches 6 out"
        );
        let ground = px(pos2(10.0, 10.0));
        assert!(close(px(c + vec2(9.4, 0.0)), ground), "a clear gap at 9.4");
        let ring = px(c + vec2(11.9, 0.0));
        assert!(
            !close(ring, ground) && !close(ring, colour),
            "a ring at 12: {ring:?}"
        );
        // A swatch not chosen is a disc 20 across, without a ring.
        let other = swatch(&h, 1).rect().center();
        assert!(close(px(other + vec2(9.0, 0.0)), rgb(PALETTE[1])));
        assert!(close(px(other + vec2(12.0, 0.0)), ground));
    }
}

#[test]
fn swatches_fit() {
    // One colour, twenty, in a narrow panel: never one over another, all inside.
    for (count, width) in [
        (1, 276.0),
        (10, 244.0),
        (20, 244.0),
        (20, 276.0),
        (8, 120.0),
        (20, 120.0),
    ] {
        let mut h = swatches(Theme::default(), count, width);
        h.run();
        let rects: Vec<Rect> = (0..count).map(|i| swatch(&h, i).rect()).collect();
        // (Inside across; more rows go down.)
        let area = Rect::from_min_size(pos2(20.0, 20.0), vec2(width, 400.0));
        for (i, a) in rects.iter().enumerate() {
            assert!(
                area.expand(0.5).contains_rect(*a),
                "{count} in {width}: {a:?} inside"
            );
            assert!(
                a.width() >= 23.99 && a.height() >= 23.99,
                "{count} in {width}: a target of 24: {a:?}"
            );
            for b in rects.iter().skip(i + 1) {
                let both = a.intersect(*b);
                assert!(
                    both.width() <= 0.5 || both.height() <= 0.5,
                    "{count} in {width}: {a:?} and {b:?} overlap"
                );
            }
        }
    }
}

#[test]
fn arrows_move_among_them() {
    let mut h = swatches(Theme::default(), 8, 276.0);
    h.run();
    press_key(&mut h, Key::Tab);
    assert!(
        swatch(&h, 0).accesskit_node().is_focused(),
        "one stop, the chosen"
    );
    press_key(&mut h, Key::ArrowRight);
    assert_eq!(h.state().chosen, 1);
    assert!(
        swatch(&h, 1).accesskit_node().is_focused(),
        "the focus goes with it"
    );
    press_key(&mut h, Key::End);
    assert_eq!(h.state().chosen, 7);
    press_key(&mut h, Key::ArrowLeft);
    assert_eq!(h.state().chosen, 6);
    press_key(&mut h, Key::Home);
    assert_eq!(h.state().chosen, 0);
    // In Hebrew the right arrow goes back.
    let mut h = swatches(Theme::default().direction(Direction::Rtl), 8, 276.0);
    h.state_mut().chosen = 3;
    h.run();
    press_key(&mut h, Key::Tab);
    press_key(&mut h, Key::ArrowRight);
    assert_eq!(h.state().chosen, 2);
}

#[test]
fn swatches_look_like_this() {
    let mut results = SnapshotResults::new();
    for (name, theme) in [
        ("swatches_night", Theme::default().mode(Mode::Dark)),
        (
            "swatches_day_rtl",
            Theme::default().mode(Mode::Light).direction(Direction::Rtl),
        ),
    ] {
        let mut h = swatches(theme, 8, 276.0);
        h.state_mut().chosen = 2;
        h.run();
        results.add(h.try_snapshot(name));
    }
}

#[test]
fn none_is_chosen_past_the_palette() {
    // A colour typed that is none of the palette's: no swatch has the ring, Tab lands on the
    // first, and an arrow chooses from there.
    let mut h = swatches(Theme::default(), 8, 276.0);
    h.state_mut().chosen = usize::MAX;
    h.run();
    for i in 0..8 {
        assert_eq!(
            swatch(&h, i).accesskit_node().toggled(),
            Some(Toggled::False),
            "{i}"
        );
    }
    press_key(&mut h, Key::Tab);
    assert!(swatch(&h, 0).accesskit_node().is_focused());
    assert_eq!(
        h.state().chosen,
        usize::MAX,
        "the focus alone chooses nothing"
    );
    press_key(&mut h, Key::ArrowRight);
    assert_eq!(h.state().chosen, 1);
}
