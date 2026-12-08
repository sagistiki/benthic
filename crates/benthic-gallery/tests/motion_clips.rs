//! The motion page's clips (layout B, One stage): six kinds of motion, each in the three
//! characters of the kit's springs, recorded from the kit itself with everyday content.
//! `cargo test -p benthic-gallery --test motion_clips -- --ignored`; they go to
//! `site/assets/clips/motion/<kind>-<character>.mp4`.

mod film;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use benthic::glass::{Lens, Material};
use benthic::layout::{Column, Reorder, Space};
use benthic::motion::{Character, Pages};
use benthic::navigation::Tabs;
use benthic::surface::{Role, surface};
use benthic::text::{Text, TextStyle};
use benthic::theme::{Mode, Theme};
use benthic::widgets::{Badge, IconButton, Tone};
use egui::accesskit::Role as A11y;
use egui::{Event, Modifiers, MouseWheelSource, PointerButton, Rect, Ui, UiBuilder, pos2, vec2};
use egui::{MouseWheelUnit, TouchPhase};
use egui_kittest::kittest::Queryable;

/// The frame in points; the film is 1.5 times as many pixels (900 × 600), so the words read.
const W: f32 = 600.0;
const H: f32 = 400.0;
const PPP: f32 = 1.5;
const SECONDS: f32 = 4.0;
const FPS: u32 = 30;

fn out(kind: &str, character: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../site/assets/clips/motion/{kind}-{character}.mp4"
    ))
}

const CHARACTERS: [(&str, Character); 3] = [
    ("snappy", Character::Snappy),
    ("bouncy", Character::Bouncy),
    ("crisp", Character::Crisp),
];

fn theme(character: Character) -> Theme {
    Theme::default().mode(Mode::Dark).character(character)
}

/// The frame's page, and a card in the middle where the motion happens.
fn stage(ui: &mut Ui, theme: Theme) -> Rect {
    benthic::install(ui.ctx(), theme);
    let full = ui.max_rect();
    let look = benthic::look(ui);
    ui.painter().rect_filled(full, 0.0, look.tokens.bg);
    Rect::from_center_size(full.center(), vec2(540.0, 350.0))
}

/// A page of an everyday app: a title, a line, and a few rows.
fn page(ui: &mut Ui, title: &str, line: &str, rows: &[&str]) {
    let mut col = Column::new()
        .gap(Space::S12)
        .padding(Space::S24)
        .add(Text::new(title).style(TextStyle::Title))
        .add(Text::new(line).style(TextStyle::Body));
    for row in rows {
        col = col.add(Text::new(row).style(TextStyle::Label));
    }
    col.show(ui);
}

fn in_card(ui: &mut Ui, rect: Rect, salt: &str, inner: impl FnOnce(&mut Ui)) {
    let look = benthic::look(ui);
    surface(ui, &look, rect, 26.0, Role::Surface, 0.4);
    let mut child = ui.new_child(UiBuilder::new().id_salt(salt).max_rect(rect));
    child.set_clip_rect(rect);
    inner(&mut child);
}

fn pages(character: (&str, Character)) {
    let t = theme(character.1);
    film::record_scripted(
        &out("pages", character.0),
        vec2(W, H),
        PPP,
        SECONDS,
        FPS,
        false,
        |_, _| {},
        move |ui, time| {
            let card = stage(ui, t);
            let place: usize = if (1.0..2.8).contains(&time) { 1 } else { 0 };
            in_card(ui, card, "pages", |ui| {
                Pages::new(&place).order(|p| *p as i64).show(ui, |ui, p| {
                    if *p == 0 {
                        page(
                            ui,
                            "Projects",
                            "Three going on, one shipping this week.",
                            &["Spring campaign", "Onboarding", "Help center"],
                        );
                    } else {
                        page(
                            ui,
                            "Spring campaign",
                            "The landing page, exporting.",
                            &["12 of 24 frames", "Ana, Ben and Chen on it", "Due Friday"],
                        );
                    }
                });
            });
        },
    );
}

fn tabs(character: (&str, Character)) {
    let t = theme(character.1);
    film::record_scripted(
        &out("tabs", character.0),
        vec2(W, H),
        PPP,
        SECONDS,
        FPS,
        false,
        |_, _| {},
        move |ui, time| {
            let card = stage(ui, t);
            let mut tab: usize = ((time / 1.35) as usize) % 3;
            in_card(ui, card, "tabs", |ui| {
                let mut inner = ui.new_child(UiBuilder::new().max_rect(card.shrink(24.0)));
                Tabs::new(&mut tab)
                    .tab(0, "Overview")
                    .tab(1, "Activity")
                    .tab(2, "Team")
                    .show(&mut inner, |ui, which| match which {
                        0 => page(
                            ui,
                            "Overview",
                            "Everything on one page.",
                            &["4 projects", "12 open tasks"],
                        ),
                        1 => page(
                            ui,
                            "Activity",
                            "What changed this week.",
                            &["Design review done", "Icons updated"],
                        ),
                        _ => page(
                            ui,
                            "Team",
                            "Who is on what.",
                            &["Ana · design", "Ben · code", "Chen · words"],
                        ),
                    });
            });
        },
    );
}

fn swipe(character: (&str, Character)) {
    let t = theme(character.1);
    let place = Rc::new(RefCell::new(0_usize));
    let for_draw = place.clone();
    let for_script = place.clone();
    let wheel = |delta: egui::Vec2, phase: TouchPhase| Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase,
        source: MouseWheelSource::Trackpad,
        modifiers: Modifiers::NONE,
    };
    film::record_scripted(
        &out("swipe", character.0),
        vec2(W, H),
        PPP,
        SECONDS,
        FPS,
        false,
        move |h, frame| {
            // Forward to the project at 0.3 s; two fingers pull it back from 1.4 s.
            if frame == 9 {
                *for_script.borrow_mut() = 1;
            }
            let at = pos2(W / 2.0 - 80.0, H / 2.0 - 60.0);
            if frame == 42 {
                h.event(Event::PointerMoved(at));
                h.event(wheel(egui::Vec2::ZERO, TouchPhase::Start));
            } else if (43..66).contains(&frame) {
                h.event(wheel(vec2(11.0, 0.0), TouchPhase::Move));
            } else if frame == 66 {
                h.event(wheel(egui::Vec2::ZERO, TouchPhase::End));
            }
        },
        move |ui, _| {
            let card = stage(ui, t);
            in_card(ui, card, "swipe", |ui| {
                let mut p = for_draw.borrow_mut();
                Pages::with_history(&mut *p)
                    .order(|p| *p as i64)
                    .show(ui, |ui, p| {
                        if *p == 0 {
                            page(
                                ui,
                                "Projects",
                                "Three going on, one shipping this week.",
                                &["Spring campaign", "Onboarding", "Help center"],
                            );
                        } else {
                            page(
                                ui,
                                "Spring campaign",
                                "Two fingers to the right take you back.",
                                &["12 of 24 frames", "Due Friday"],
                            );
                        }
                    });
            });
        },
    );
    let _ = place;
}

fn reorder(character: (&str, Character)) {
    let t = theme(character.1);
    let rows = Rc::new(RefCell::new(vec![
        "Write the release notes",
        "Design review",
        "Fix the sign-in page",
        "Ship version 2",
    ]));
    let for_draw = rows.clone();
    let grabbed = Rc::new(RefCell::new(None::<egui::Pos2>));
    film::record_scripted(
        &out("reorder", character.0),
        vec2(W, H),
        PPP,
        SECONDS,
        FPS,
        false,
        move |h, frame| {
            // Hold the first row at 0.5 s, carry it down two rows, let go at 2.2 s.
            let mut g = grabbed.borrow_mut();
            if frame == 15 {
                let rect = h
                    .query_by_label_contains("Write the release notes")
                    .map(|n| n.rect())
                    .unwrap_or(Rect::from_min_size(pos2(200.0, 200.0), vec2(10.0, 10.0)));
                let at = pos2(rect.left() + 30.0, rect.center().y);
                h.event(Event::PointerMoved(at));
                h.event(Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                });
                *g = Some(at);
            } else if (16..60).contains(&frame) {
                if let Some(at) = g.as_mut() {
                    if frame >= 20 {
                        at.y += 2.4;
                    }
                    h.event(Event::PointerMoved(*at));
                }
            } else if frame == 66 {
                if let Some(at) = *g {
                    h.event(Event::PointerButton {
                        pos: at,
                        button: PointerButton::Primary,
                        pressed: false,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
        },
        move |ui, _| {
            let card = stage(ui, t);
            in_card(ui, card, "reorder", |ui| {
                let mut inner = ui.new_child(UiBuilder::new().max_rect(card.shrink(28.0)));
                inner.add(Text::new("Tasks").style(TextStyle::Title));
                inner.add_space(12.0);
                let mut rows = for_draw.borrow_mut();
                Reorder::new(&mut *rows)
                    .whole_row(true)
                    .show(&mut inner, |ui, row| {
                        ui.add(Text::new(row).style(TextStyle::Body));
                    });
            });
        },
    );
}

fn icons(character: (&str, Character)) {
    let t = theme(character.1);
    film::record_scripted(
        &out("icons", character.0),
        vec2(W, H),
        PPP,
        SECONDS,
        FPS,
        false,
        |_, _| {},
        move |ui, time| {
            let card = stage(ui, t);
            in_card(ui, card, "icons", |ui| {
                let pairs = [
                    ("play", "Play", "pause", "Pause"),
                    ("eye", "Show", "eye-off", "Hide"),
                    ("volume", "Sound", "volume-x", "Mute"),
                    ("plus", "Add", "check", "Added"),
                ];
                for (k, (from, from_label, to, to_label)) in pairs.iter().enumerate() {
                    let on = ((time + k as f64 * 0.25) / 1.0) as i64 % 2 == 1;
                    let at = Rect::from_center_size(
                        pos2(card.left() + 90.0 + k as f32 * 120.0, card.center().y),
                        vec2(64.0, 64.0),
                    );
                    let mut cell = ui.new_child(UiBuilder::new().id_salt(("icon", k)).max_rect(at));
                    cell.add(IconButton::new(from, from_label).morph(to, to_label, on));
                }
            });
        },
    );
}

fn glass(character: (&str, Character)) {
    let t = theme(character.1);
    let at = Rc::new(RefCell::new(pos2(W / 2.0, H / 2.0)));
    film::record_scripted(
        &out("glass", character.0),
        vec2(W, H),
        PPP,
        SECONDS,
        FPS,
        false,
        |_, _| {},
        move |ui, time| {
            let card = stage(ui, t);
            Material::of_theme(ui.ctx())
                .still()
                .paint(ui, ui.max_rect());
            in_card(ui, card, "glass", |ui| {
                page(
                    ui,
                    "Clear glass",
                    "A lens over what is beneath, bending its light.",
                    &["Drag it anywhere", "It bends the edges, not the middle"],
                );
            });
            let a = time as f32 * std::f32::consts::TAU / SECONDS;
            let mut p = at.borrow_mut();
            *p = pos2(W / 2.0 + 140.0 * a.cos(), H / 2.0 + 70.0 * (2.0 * a).sin());
            Lens::new(&mut *p).radius(64.0).within(card).show(ui);
        },
    );
}

#[test]
#[ignore = "records the motion page's clips"]
fn the_motion_clips() {
    for c in CHARACTERS {
        pages(c);
        tabs(c);
        swipe(c);
        reorder(c);
        icons(c);
        glass(c);
    }
    let _ = (A11y::Unknown, Badge::new(""), Tone::Good);
}
