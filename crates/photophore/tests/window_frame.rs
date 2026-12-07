//! The window frame, as Unified: the page's bar is the title bar; the Mac keeps its own
//! buttons at the left; Windows' stand at the far edge, mirrored in a right-to-left app.

use egui::os::OperatingSystem;
use egui::{
    Event, Modifiers, PointerButton, Pos2, Rect, ResizeDirection, Ui, ViewportCommand, ViewportId,
    pos2, vec2,
};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::theme::{Direction, Mode, Theme};
use photophore::window::{Captions, drag_area, lights_room, resize_edges};

const BAR: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(600.0, 52.0),
};

fn page(os: OperatingSystem, theme: Theme) -> Harness<'static, f32> {
    Harness::builder()
        .with_size(vec2(600.0, 300.0))
        // (A frame a sixtieth of a second, so two clicks make a double click.)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, room: &mut f32| {
                ui.ctx().set_os(os);
                photophore::install(ui.ctx(), theme);
                *room = lights_room(ui.ctx());
                drag_area(ui, BAR);
                Captions::new().show(ui, BAR);
                resize_edges(ui.ctx());
            },
            0.0,
        )
}

fn commands(h: &Harness<'_, f32>) -> Vec<ViewportCommand> {
    h.output()
        .viewport_output
        .get(&ViewportId::ROOT)
        .map(|v| v.commands.clone())
        .unwrap_or_default()
}

fn button(h: &Harness<'_, f32>, at: Pos2, pressed: bool) {
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
}

/// Presses at `from`, moves 12 points on, and returns the commands of the frame the drag began in.
fn drag(h: &mut Harness<'_, f32>, from: Pos2) -> Vec<ViewportCommand> {
    h.event(Event::PointerMoved(from));
    button(h, from, true);
    h.step();
    let mut seen = commands(h);
    h.event(Event::PointerMoved(from + vec2(12.0, 6.0)));
    h.step();
    seen.extend(commands(h));
    button(h, from + vec2(12.0, 6.0), false);
    h.step();
    seen
}

fn double_click(h: &mut Harness<'_, f32>, at: Pos2) -> Vec<ViewportCommand> {
    h.event(Event::PointerMoved(at));
    let mut seen = Vec::new();
    for _ in 0..2 {
        for pressed in [true, false] {
            button(h, at, pressed);
            h.step();
            seen.extend(commands(h));
        }
    }
    seen
}

#[test]
fn a_drag_starts_the_window_drag() {
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    let seen = drag(&mut h, pos2(200.0, 26.0));
    assert!(seen.contains(&ViewportCommand::StartDrag), "{seen:?}");
}

#[test]
fn a_double_click_maximises_and_restores() {
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    let seen = double_click(&mut h, pos2(200.0, 26.0));
    assert!(seen.contains(&ViewportCommand::Maximized(true)), "{seen:?}");
    h.input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .maximized = Some(true);
    // (Half a second on: the next two clicks are a new double click, not a triple.)
    for _ in 0..30 {
        h.step();
    }
    let seen = double_click(&mut h, pos2(200.0, 26.0));
    assert!(
        seen.contains(&ViewportCommand::Maximized(false)),
        "{seen:?}"
    );
}

#[test]
fn captions_send_their_commands() {
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    let (min, max, close) = (
        h.get_by_label("Minimize").rect(),
        h.get_by_label("Maximize").rect(),
        h.get_by_label("Close").rect(),
    );
    for r in [min, max, close] {
        assert!(
            (r.width() - 46.0).abs() < 0.5 && (r.height() - 52.0).abs() < 0.5,
            "{r:?}"
        );
    }
    assert!((close.right() - 600.0).abs() < 0.5, "at the far edge");
    assert!(min.right() <= max.left() + 0.5 && max.right() <= close.left() + 0.5);
    for (name, want) in [
        ("Minimize", ViewportCommand::Minimized(true)),
        ("Maximize", ViewportCommand::Maximized(true)),
        ("Close", ViewportCommand::Close),
    ] {
        let at = h.get_by_label(name).rect().center();
        h.event(Event::PointerMoved(at));
        button(&h, at, true);
        button(&h, at, false);
        h.step();
        assert!(commands(&h).contains(&want), "{name}: {:?}", commands(&h));
        h.run();
    }
}

#[test]
fn captions_mirror_in_hebrew() {
    let mut h = page(
        OperatingSystem::Windows,
        Theme::default().direction(Direction::Rtl),
    );
    h.run();
    let (min, close) = (
        h.get_by_label("Minimize").rect(),
        h.get_by_label("Close").rect(),
    );
    assert!(
        close.left().abs() < 0.5,
        "close at the left edge: {close:?}"
    );
    assert!(min.left() > close.left(), "close first from the edge");
}

#[test]
fn the_mac_keeps_its_own() {
    let mut h = page(
        OperatingSystem::Mac,
        Theme::default().direction(Direction::Rtl),
    );
    h.run();
    assert_eq!(
        *h.state(),
        81.0,
        "room for the lights: from 12, three buttons, 15 of air"
    );
    assert!(h.query_by_label("Close").is_none(), "no caption buttons");
    let seen = drag(&mut h, pos2(2.0, 150.0));
    assert!(
        !seen
            .iter()
            .any(|c| matches!(c, ViewportCommand::BeginResize(_))),
        "the Mac resizes itself"
    );
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    assert_eq!(*h.state(), 0.0);
}

#[test]
fn an_edge_drag_resizes() {
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    let seen = drag(&mut h, pos2(2.0, 150.0));
    assert!(
        seen.contains(&ViewportCommand::BeginResize(ResizeDirection::West)),
        "{seen:?}"
    );
    let seen = drag(&mut h, pos2(598.0, 298.0));
    assert!(
        seen.contains(&ViewportCommand::BeginResize(ResizeDirection::SouthEast)),
        "{seen:?}"
    );
}

#[test]
fn captions_look_like_this() {
    let mut results = SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Light, Direction::Ltr, "captions_day"),
        (Mode::Dark, Direction::Rtl, "captions_night_rtl"),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(360.0, 52.0))
            .with_pixels_per_point(2.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui(move |ui: &mut Ui| {
                ui.ctx().set_os(OperatingSystem::Windows);
                let theme = Theme::default().mode(mode).direction(direction);
                photophore::install(ui.ctx(), theme);
                let look = photophore::look(ui);
                ui.painter().rect_filled(ui.max_rect(), 0.0, look.tokens.bg);
                let bar = ui.max_rect();
                Captions::new().show(ui, bar);
            });
        h.run();
        // The pointer over close: its red.
        let at = h.get_by_label("Close").rect().center();
        h.event(Event::PointerMoved(at));
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

#[test]
fn content_at_the_edge_keeps_its_clicks() {
    use photophore::widgets::Button;
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 300.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(64)
        .build_ui_state(
            |ui: &mut Ui, clicked: &mut usize| {
                ui.ctx().set_os(OperatingSystem::Windows);
                photophore::install(ui.ctx(), Theme::default());
                resize_edges(ui.ctx());
                // (The page reaches the window's edge, as an app's own page does.)
                let whole = ui.ctx().content_rect();
                let mut page = ui.new_child(egui::UiBuilder::new().max_rect(whole));
                page.set_clip_rect(whole);
                let at = Rect::from_min_max(pos2(500.0, 120.0), pos2(600.0, 160.0));
                if page
                    .put(at, Button::secondary("Edge").min_width(100.0))
                    .clicked()
                {
                    *clicked += 1;
                }
            },
            0,
        );
    h.run();
    let at = pos2(597.0, 140.0);
    // (A pointer rests over a button before it presses it.)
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
    assert_eq!(*h.state(), 1, "the button at the edge took its click");
}

#[test]
fn the_lights_room_follows_the_zoom() {
    let mut h = Harness::builder()
        .with_size(vec2(400.0, 100.0))
        .build_ui_state(
            |ui: &mut Ui, room: &mut f32| {
                ui.ctx().set_os(OperatingSystem::Mac);
                ui.ctx().set_zoom_factor(0.5);
                *room = lights_room(ui.ctx());
            },
            0.0,
        );
    h.run();
    assert_eq!(*h.state(), 162.0, "81 system points at half the zoom");
}
