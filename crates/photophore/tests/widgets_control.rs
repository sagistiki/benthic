//! What every control shares: sizes, states, focus, the ring, and Surface.

use egui::{
    Color32, Context, Event, Id, Key, Modifiers, Pos2, RawInput, Rect, Ui, Vec2, pos2, vec2,
};
use photophore::layout::{Piece, Space};
use photophore::surface::Role;
use photophore::theme::{Direction, Mode, Theme};
use photophore::widgets::{ControlSize, State, Surface, control, ring_colour};

struct Page {
    ctx: Context,
    time: f64,
}

impl Page {
    fn new(theme: Theme) -> Self {
        let ctx = Context::default();
        photophore::install(&ctx, theme);
        Self { ctx, time: 0.0 }
    }
    /// One frame of a control at 20,20 sized 100×40, enabled or not. Returns its state and response.
    fn frame(&mut self, enabled: bool, events: Vec<Event>) -> (State, egui::Response) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            events,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut got = None;
        let mut out = self.ctx.run_ui(input, |ui| {
            let rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(100.0, 40.0));
            got = Some(control(ui, Id::unique("the control"), rect, enabled));
        });
        out.textures_delta.clear();
        let (response, state) = got.expect("drawn");
        (state, response)
    }
}

#[test]
fn the_sizes() {
    let heights: Vec<f32> = [
        ControlSize::Small,
        ControlSize::Medium,
        ControlSize::Regular,
        ControlSize::Large,
    ]
    .iter()
    .map(|s| s.height())
    .collect();
    assert_eq!(heights, [30.0, 38.0, 44.0, 48.0]);
    assert_eq!(ControlSize::default(), ControlSize::Regular);
}

#[test]
fn a_disabled_control_takes_no_focus_and_no_click() {
    let mut p = Page::new(Theme::default());
    let tab = |pressed| Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    p.frame(false, vec![tab(true)]);
    let (state, response) = p.frame(false, vec![tab(false)]);
    assert!(!state.focus && !response.has_focus());
    let at = pos2(60.0, 40.0);
    p.frame(false, vec![Event::PointerMoved(at)]);
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    p.frame(false, vec![button(true)]);
    let (state, response) = p.frame(false, vec![button(false)]);
    assert!(!response.clicked());
    assert_eq!(state.hover, 0.0);
    assert!(!state.enabled);
    // and enabled, Tab reaches it
    let mut p = Page::new(Theme::default());
    p.frame(true, vec![tab(true)]);
    let (state, _) = p.frame(true, vec![tab(false)]);
    assert!(state.focus);
}

#[test]
fn hover_glides() {
    for reduced in [false, true] {
        let mut p = Page::new(Theme::default().reduced_motion(reduced));
        let (start, _) = p.frame(true, vec![Event::PointerMoved(pos2(60.0, 40.0))]);
        let (soon, _) = p.frame(true, vec![]);
        assert!(
            start.hover < 1.0 && soon.hover > start.hover,
            "{start:?} {soon:?}"
        );
        let mut last = soon;
        for _ in 0..90 {
            last = p.frame(true, vec![]).0;
        }
        assert!((last.hover - 1.0).abs() < 0.01, "{last:?}");
        p.frame(true, vec![Event::PointerMoved(pos2(300.0, 250.0))]);
        for _ in 0..90 {
            last = p.frame(true, vec![]).0;
        }
        assert!(last.hover < 0.01, "{last:?}");
    }
}

#[test]
fn the_ring_colour_by_night_and_day() {
    let look_of = |mode| {
        let ctx = Context::default();
        photophore::install(&ctx, Theme::default().mode(mode));
        let mut look = None;
        for _ in 0..3 {
            let mut out = ctx.run_ui(RawInput::default(), |ui| look = Some(photophore::look(ui)));
            out.textures_delta.clear();
        }
        look.unwrap()
    };
    let day = look_of(Mode::Light);
    assert_eq!(ring_colour(&day), day.tokens.accent);
    let night = look_of(Mode::Dark);
    let lighter = photophore::palette::mix(night.tokens.accent, Color32::WHITE, 0.35);
    let got = ring_colour(&night);
    for (a, b) in got.to_array().iter().zip(lighter.to_array()) {
        assert!(a.abs_diff(b) <= 1, "{got:?} vs {lighter:?}");
    }
}

/// A piece of a fixed size that notes where it was shown.
struct Block(Vec2, std::rc::Rc<std::cell::Cell<Rect>>);
impl Piece for Block {
    fn measure(&mut self, _ui: &Ui, _id: Id, _max: Vec2) -> Vec2 {
        self.0
    }
    fn show(&mut self, _ui: &mut Ui, _id: Id, rect: Rect) {
        self.1.set(rect);
    }
}

#[test]
fn a_surface_measures_its_child_and_padding() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = Context::default();
        photophore::install(&ctx, Theme::default().direction(direction));
        let seen = std::rc::Rc::new(std::cell::Cell::new(Rect::NOTHING));
        let mut size = Vec2::ZERO;
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let id = Id::unique("surface");
            let mut s = Surface::new(Role::Raised)
                .padding(Space::S16)
                .add(Block(vec2(100.0, 40.0), seen.clone()));
            size = s.measure(ui, id, vec2(400.0, f32::INFINITY));
            s.show(ui, id, Rect::from_min_size(pos2(0.0, 0.0), size));
        });
        out.textures_delta.clear();
        assert_eq!(size, vec2(132.0, 72.0));
        assert_eq!(
            seen.get(),
            Rect::from_min_size(pos2(16.0, 16.0), vec2(100.0, 40.0))
        );
    }
}
