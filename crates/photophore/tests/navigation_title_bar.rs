//! The title bar (Unified): the page's bar and the sidebar make room for the window's buttons
//! at their corners, and drag the window.

use egui::os::OperatingSystem;
use egui::{
    Event, Modifiers, PointerButton, Pos2, Rect, Ui, ViewportCommand, ViewportId, pos2, vec2,
};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use photophore::layout::Spacer;
use photophore::navigation::{Sidebar, ToolButton, Toolbar};
use photophore::text::{Text, TextStyle};
use photophore::theme::{Direction, Mode, Theme};

const W: f32 = 900.0;
const SIDE: f32 = 236.0;

#[derive(Clone, Copy, PartialEq, Default)]
enum Place {
    #[default]
    Shows,
    Scenes,
}

#[derive(Default)]
struct S {
    place: Place,
    shared: bool,
}

fn screen(ui: &mut Ui, s: &mut S) {
    let rtl = photophore::look(ui).rtl;
    // (The whole window: the title bar is at its edges.)
    let full = ui.ctx().content_rect();
    let (side, work) = if rtl {
        (
            Rect::from_x_y_ranges(full.right() - SIDE..=full.right(), full.y_range()),
            Rect::from_x_y_ranges(full.left()..=full.right() - SIDE, full.y_range()),
        )
    } else {
        (
            Rect::from_x_y_ranges(full.left()..=full.left() + SIDE, full.y_range()),
            Rect::from_x_y_ranges(full.left() + SIDE..=full.right(), full.y_range()),
        )
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(side));
    Sidebar::new(&mut s.place)
        .app("waves", "Noctiluca")
        .row(Place::Shows, "layers", if rtl { "מופעים" } else { "Shows" })
        .row(Place::Scenes, "grid", if rtl { "סצנות" } else { "Scenes" })
        .title_bar(true)
        .show(&mut child);
    let bar = Rect::from_min_size(work.min, vec2(work.width(), 52.0));
    Toolbar::new()
        .height(52.0)
        .title_bar(true)
        .add(
            Text::new(if rtl {
                "ערב שישי"
            } else {
                "Friday night"
            })
            .style(TextStyle::Label),
        )
        .add(Spacer::grow())
        .add(ToolButton::new("share", if rtl { "שיתוף" } else { "Share" }).clicked(&mut s.shared))
        .show(ui, bar);
}

fn page(os: OperatingSystem, theme: Theme) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(W, 400.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                ui.ctx().set_os(os);
                photophore::install(ui.ctx(), theme);
                screen(ui, s);
            },
            S::default(),
        )
}

fn commands(h: &Harness<'_, S>) -> Vec<ViewportCommand> {
    h.output()
        .viewport_output
        .get(&ViewportId::ROOT)
        .map(|v| v.commands.clone())
        .unwrap_or_default()
}

fn drag(h: &mut Harness<'_, S>, from: Pos2) -> Vec<ViewportCommand> {
    let button = |h: &Harness<'_, S>, at: Pos2, pressed: bool| {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        })
    };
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

#[test]
fn mac_lights_stay_left_in_hebrew() {
    let rtl = Theme::default().direction(Direction::Rtl);
    let first_row = |os, theme: Theme| {
        let mut h = page(os, theme);
        h.run();
        let row = if theme.direction == Direction::Rtl {
            "מופעים"
        } else {
            "Shows"
        };
        h.get_by_label(row).rect().top()
    };
    // In English the sidebar is at the left: it takes the lights, its content starts under them.
    let (mac, windows) = (
        first_row(OperatingSystem::Mac, Theme::default()),
        first_row(OperatingSystem::Windows, Theme::default()),
    );
    assert!(
        (mac - windows - 36.0).abs() < 0.5,
        "under the lights: {mac} {windows}"
    );
    let mut h = page(OperatingSystem::Mac, Theme::default());
    h.run();
    let title = h.get_by_label("Friday night").rect();
    assert!(
        (title.left() - (SIDE + 24.0)).abs() < 0.5,
        "the bar keeps its inset"
    );
    // In Hebrew the bar is at the left: its far end leaves the lights their room, and the
    // sidebar, at the right, has none over it.
    let mut h = page(OperatingSystem::Mac, rtl);
    h.run();
    let share = h.get_by_label("שיתוף").rect();
    assert!(share.left() >= 78.0, "clear of the lights: {share:?}");
    let (mac, windows) = (
        first_row(OperatingSystem::Mac, rtl),
        first_row(OperatingSystem::Windows, rtl),
    );
    assert!((mac - windows).abs() < 0.5);
}

#[test]
fn windows_captions_end_the_bar() {
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    let close = h.get_by_label("Close").rect();
    assert!(
        (close.right() - W).abs() < 0.5 && close.top().abs() < 0.5,
        "{close:?}"
    );
    let share = h.get_by_label("Share").rect();
    assert!(
        share.right() <= W - 138.0,
        "the last piece ends before them: {share:?}"
    );
    let mut h = page(
        OperatingSystem::Windows,
        Theme::default().direction(Direction::Rtl),
    );
    h.run();
    let close = h.get_by_label("Close").rect();
    assert!(close.left().abs() < 0.5, "at the left in Hebrew: {close:?}");
    let share = h.get_by_label("שיתוף").rect();
    assert!(share.left() >= 138.0);
}

#[test]
fn tools_in_the_title_bar_still_click() {
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    h.get_by_label("Share").click();
    h.run();
    assert!(h.state().shared, "the tool took its click");
}

#[test]
fn the_empty_bar_drags() {
    let mut h = page(OperatingSystem::Windows, Theme::default());
    h.run();
    let seen = drag(&mut h, pos2(500.0, 26.0));
    assert!(seen.contains(&ViewportCommand::StartDrag), "{seen:?}");
    let mut h = page(OperatingSystem::Mac, Theme::default());
    h.run();
    let seen = drag(&mut h, pos2(150.0, 20.0));
    assert!(
        seen.contains(&ViewportCommand::StartDrag),
        "the sidebar's top too: {seen:?}"
    );
}

#[test]
fn title_bar_looks_like_this() {
    let mut results = SnapshotResults::new();
    for (os, mode, direction, name) in [
        (
            OperatingSystem::Mac,
            Mode::Light,
            Direction::Ltr,
            "title_bar_mac",
        ),
        (
            OperatingSystem::Windows,
            Mode::Dark,
            Direction::Rtl,
            "title_bar_windows_rtl",
        ),
    ] {
        let mut h = Harness::builder()
            .with_size(vec2(W, 220.0))
            .with_pixels_per_point(1.0)
            .with_max_steps(64)
            .wgpu()
            .build_ui_state(
                move |ui: &mut Ui, s: &mut S| {
                    ui.ctx().set_os(os);
                    let theme = Theme::default().mode(mode).direction(direction);
                    photophore::install(ui.ctx(), theme);
                    let look = photophore::look(ui);
                    ui.painter()
                        .rect_filled(ui.ctx().content_rect(), 0.0, look.tokens.bg);
                    screen(ui, s);
                    // (Where the Mac draws its own lights, for the picture only.)
                    if os == OperatingSystem::Mac {
                        for (i, c) in [0xff5f57u32, 0xfebc2e, 0x28c840].iter().enumerate() {
                            let colour =
                                egui::Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8);
                            ui.painter().circle_filled(
                                pos2(17.0 + i as f32 * 20.0, 26.0),
                                6.0,
                                colour,
                            );
                        }
                    }
                },
                S::default(),
            );
        h.run();
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

fn bar_at(os: OperatingSystem, theme: Theme, at: Rect) -> Harness<'static, S> {
    Harness::builder()
        .with_size(vec2(W, 400.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(64)
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                ui.ctx().set_os(os);
                photophore::install(ui.ctx(), theme);
                Toolbar::new()
                    .height(52.0)
                    .title_bar(true)
                    .caption_labels("מזעור", "הגדלה", "שחזור", "סגירה")
                    .add(Spacer::grow())
                    .add(ToolButton::new("share", "Share").clicked(&mut s.shared))
                    .show(ui, at);
            },
            S::default(),
        )
}

#[test]
fn a_bar_below_the_top_does_not_move_the_window() {
    let at = Rect::from_min_size(pos2(0.0, 120.0), vec2(W, 52.0));
    let mut h = bar_at(OperatingSystem::Windows, Theme::default(), at);
    h.run();
    let seen = drag(&mut h, pos2(300.0, 146.0));
    assert!(!seen.contains(&ViewportCommand::StartDrag), "{seen:?}");
    assert!(
        h.query_by_label("סגירה").is_none(),
        "no window buttons mid-window"
    );
}

#[test]
fn a_margin_keeps_the_captions() {
    let at = Rect::from_min_size(pos2(8.0, 8.0), vec2(W - 16.0, 52.0));
    let mut h = bar_at(OperatingSystem::Windows, Theme::default(), at);
    h.run();
    let close = h.get_by_label("סגירה").rect();
    assert!(
        (close.right() - (W - 8.0)).abs() < 0.5,
        "at the bar's far end: {close:?}"
    );
    let seen = drag(&mut h, pos2(300.0, 34.0));
    assert!(seen.contains(&ViewportCommand::StartDrag), "{seen:?}");
}

#[test]
fn caption_names_come_from_the_app() {
    let at = Rect::from_min_size(pos2(0.0, 0.0), vec2(W, 52.0));
    let mut h = bar_at(
        OperatingSystem::Windows,
        Theme::default().direction(Direction::Rtl),
        at,
    );
    h.run();
    for name in ["מזעור", "הגדלה", "סגירה"] {
        assert!(h.query_by_label(name).is_some(), "{name}");
    }
    assert!(h.query_by_label("Close").is_none());
}
