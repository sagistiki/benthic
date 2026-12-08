//! The Studio bento: the builder's live screen (decision 78), built from the kit's own pieces as
//! `site/mockups/stage-a-bento.html` draws it. Six cards of an everyday app; every piece that
//! moves is a pure function of `time`, so tests, the site and the promo can stop it anywhere.

use benthic::Preset;
use benthic::data::{BarChart, Column as TableColumn, Stat, Table};
use benthic::feedback::{Loader, Progress};
use benthic::icon::Icon;
use benthic::layout::{Column, Egui, Row, Space, Spacer};
use benthic::palette::mix;
use benthic::people::{Avatar, AvatarGroup};
use benthic::surface::{Role, surface};
use benthic::text::{Text, TextStyle};
use benthic::theme::Look;
use benthic::widgets::{Badge, Button, IconButton, Segmented, Slider, Toggle, Tone};
use eframe::egui::{self, Align, Layout, Rect, Ui, UiBuilder, pos2, vec2};

/// The grid of the mockup at 1000 wide: three columns 1.25 : 1 : 1, rows 218 / 262 / 232.
const COLUMNS: [f32; 3] = [1.25, 1.0, 1.0];
const ROWS: [f32; 3] = [218.0, 262.0, 232.0];
const GAP: f32 = 18.0;
const RADIUS: f32 = 24.0;
const PAD: f32 = 20.0;

const DAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
const ACTIVITY: [f32; 7] = [46.0, 62.0, 52.0, 76.0, 94.0, 70.0, 40.0];
const TASKS: [(&str, &str, bool); 8] = [
    // Short enough for the task column at the builder's size (`builder::SIZE`).
    ("Release notes", "Mon", true),
    ("Design review", "Today", true),
    ("Fix sign-in", "Today", false),
    ("Ship version 2", "Fri", false),
    ("Plan the quarter", "Mar 3", false),
    ("Update icons", "Mar 5", false),
    ("Invite the beta", "Mar 8", false),
    ("Clean up docs", "Mar 10", false),
];
const TEAM: [(&str, f32); 6] = [
    ("Ana", 0.62),
    ("Ben", 0.40),
    ("Chen", 0.78),
    ("Dana", 0.55),
    ("Eli", 0.30),
    ("Fay", 0.70),
];

/// Where each loop is at `t` seconds.
struct Moment {
    save_on: bool,
    quality: f32,
    mode: u8,
    progress: f32,
    hot: usize,
    capacity: [f32; 6],
    period: u8,
    toast: f32,
}

fn ease(x: f32) -> f32 {
    0.5 - 0.5 * (std::f32::consts::PI * x).cos()
}

/// Every loop comes round in 8 seconds (or an exact part of 8), so a film of 8 repeats
/// without a seam.
const LOOP: f32 = 8.0;

fn moment(t: f64) -> Moment {
    let t = t as f32;
    let swing = |period: f32, offset: f32| {
        let x = ((t + offset) / period).fract();
        if x < 0.5 {
            ease(x * 2.0)
        } else {
            ease(2.0 - x * 2.0)
        }
    };
    let at = t.rem_euclid(LOOP);
    let toast = if at < 0.8 {
        0.0
    } else if at < 1.3 {
        (at - 0.8) / 0.5
    } else if at < 5.6 {
        1.0
    } else if at < 6.1 {
        1.0 - (at - 5.6) / 0.5
    } else {
        0.0
    };
    let step = |count: f32| ((at / LOOP * count).floor() as i64).rem_euclid(count as i64);
    Moment {
        save_on: step(2.0) == 1,
        quality: 0.38 + 0.40 * swing(LOOP, 0.0),
        mode: step(3.0) as u8,
        progress: 0.08 + 0.88 * at / LOOP,
        hot: step(7.0) as usize,
        capacity: std::array::from_fn(|i| {
            let s = swing(LOOP, i as f32 * LOOP / 6.0);
            (TEAM[i].1 * (0.75 + 0.5 * s)).min(0.92)
        }),
        period: ((step(3.0) + 1) % 3) as u8,
        toast,
    }
}

/// The cards' places in `area`, from the reading side: the project, active users, preferences,
/// activity, tasks, team capacity.
pub fn cells(area: Rect, rtl: bool) -> [Rect; 6] {
    let w = area.width() - 2.0 * GAP;
    let total: f32 = COLUMNS.iter().sum();
    let cw = COLUMNS.map(|c| w * c / total);
    let h = area.height() - 2.0 * GAP;
    let rtotal: f32 = ROWS.iter().sum();
    let rh = ROWS.map(|r| h * r / rtotal);
    let x = |c: usize| area.left() + cw[..c].iter().sum::<f32>() + GAP * c as f32;
    let y = |r: usize| area.top() + rh[..r].iter().sum::<f32>() + GAP * r as f32;
    let span = |c: usize, r: usize, cols: usize, rows: usize| {
        let width = cw[c..c + cols].iter().sum::<f32>() + GAP * (cols - 1) as f32;
        let height = rh[r..r + rows].iter().sum::<f32>() + GAP * (rows - 1) as f32;
        let left = if rtl {
            area.right() - (x(c) - area.left()) - width
        } else {
            x(c)
        };
        Rect::from_min_size(pos2(left, y(r)), vec2(width, height))
    };
    [
        span(0, 0, 2, 1), // the project
        span(2, 0, 1, 1), // active users
        span(0, 1, 1, 1), // preferences
        span(1, 1, 1, 1), // activity
        span(2, 1, 1, 2), // tasks
        span(0, 2, 2, 1), // team capacity
    ]
}

/// A card: the kit's raised surface, and a Ui inside it.
fn card(ui: &mut Ui, look: &Look, rect: Rect, salt: &str, inner: impl FnOnce(&mut Ui)) {
    surface(ui, look, rect, RADIUS, Role::Surface, 0.3);
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(("bento", salt))
            .max_rect(rect.shrink(PAD))
            .layout(Layout::top_down(if look.rtl {
                Align::Max
            } else {
                Align::Min
            })),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing = vec2(10.0, 12.0);
    inner(&mut child);
}

/// The Studio bento in the space `ui` gives, in `preset`'s look, at `time` seconds.
pub fn studio_bento(ui: &mut Ui, preset: &Preset, time: f64) {
    let look = benthic::look(ui);
    let t = if look.reduced_motion { 0.0 } else { time };
    let m = moment(t);
    let area = ui.max_rect();
    let [project, users, prefs, activity, tasks, team] = cells(area, look.rtl);
    let tokens = look.tokens;

    card(ui, &look, project, "project", |ui| {
        let people = [
            Avatar::blob_of("Noa Levi").size(34.0),
            Avatar::blob_of("Dan Mor").size(34.0),
            Avatar::blob_of("Omer Tal").size(34.0).here(true),
        ];
        Row::new()
            .gap(Space::S12)
            .add(Egui::new(|ui: &mut Ui| {
                let (tile, _) = ui.allocate_exact_size(vec2(56.0, 56.0), egui::Sense::hover());
                surface(ui, &benthic::look(ui), tile, 17.0, Role::Accent, 0.4);
                Icon::new("layers").paint(
                    ui,
                    Rect::from_center_size(tile.center(), vec2(26.0, 26.0)),
                    egui::Color32::WHITE,
                );
            }))
            .add(
                Column::new()
                    .gap(Space::S4)
                    .add(Text::new("Spring campaign · Landing page").style(TextStyle::Heading))
                    .add(
                        Text::new("Exporting 12 of 24 frames · 1440 × 900")
                            .style(TextStyle::Caption)
                            .colour(tokens.muted),
                    ),
            )
            .add(Spacer::grow())
            .add(Badge::new("Synced").tone(Tone::Good))
            .add(Egui::new(|ui: &mut Ui| {
                ui.add(AvatarGroup::new(&people));
            }))
            .show(ui);
        let done = (m.progress * 100.0).round();
        let left = ((1.0 - m.progress) * 4.0).ceil().max(1.0);
        let detail = if left <= 1.0 {
            "about a minute left".to_owned()
        } else {
            format!("about {left} min left")
        };
        ui.add(
            Progress::fill(m.progress)
                .label(&format!("{done}% done"))
                .detail(&detail),
        );
        Row::new()
            .gap(Space::S8)
            .add(Button::new("Publish").icon("check"))
            .add(Button::secondary("Preview"))
            .add(IconButton::new("more", "More"))
            .add(Spacer::grow())
            .add(Loader::new().size(18.0).label("Exporting"))
            .show(ui);
    });

    card(ui, &look, users, "users", |ui| {
        ui.add(
            Stat::new("Active users", "12,480")
                .moved("+8%", Tone::Good)
                .trend(&[30.0, 34.0, 32.0, 44.0, 41.0, 55.0, 52.0, 66.0, 74.0, 80.0])
                .card(false),
        );
    });

    card(ui, &look, prefs, "prefs", |ui| {
        ui.add(Text::new("Preferences").style(TextStyle::Label));
        let mut save = m.save_on;
        ui.add(Toggle::new(&mut save).label("Save on its own"));
        let mut notify = false;
        ui.add(Toggle::new(&mut notify).label("Notifications"));
        let mut quality = m.quality;
        let width = ui.available_width();
        ui.add(
            Slider::new(&mut quality, 0.0..=1.0)
                .length(width)
                .label("Quality"),
        );
        let mut mode = m.mode;
        ui.add(
            Segmented::new(&mut mode)
                .look(preset.segmented)
                .width(width)
                .item(0, "Draft")
                .item(1, "Balanced")
                .item(2, "Best"),
        );
    });

    card(ui, &look, activity, "activity", |ui| {
        let height = ui.available_height();
        ui.add(
            BarChart::new(&ACTIVITY)
                .labels(&DAYS)
                .title("Activity this week")
                .height(height)
                .card(false)
                .hot(Some(m.hot)),
        );
    });

    card(ui, &look, tasks, "tasks", |ui| {
        ui.add(Text::new("Tasks").style(TextStyle::Label));
        // The table's own checks mark what is done.
        let mut chosen: Vec<usize> = (0..TASKS.len()).filter(|&i| TASKS[i].2).collect();
        Table::new("bento-tasks", TASKS.len())
            .look(preset.table)
            .column(TableColumn::text("Task").grow())
            .column(TableColumn::text("Due").width(58.0))
            .chosen(&mut chosen)
            .show(ui, |cell| {
                let (name, due, _) = TASKS[cell.row];
                if cell.column == 0 {
                    cell.text(name)
                } else {
                    cell.text(due)
                }
            });
    });

    card(ui, &look, team, "team", |ui| {
        let mut period = m.period;
        Row::new()
            .add(Text::new("Team capacity").style(TextStyle::Label))
            .add(Spacer::grow())
            .add(
                Segmented::new(&mut period)
                    .look(preset.segmented)
                    .width(240.0)
                    .item(0, "Week")
                    .item(1, "Month")
                    .item(2, "Year"),
            )
            .show(ui);
        let room = ui.available_rect_before_wrap();
        let slot = room.width() / TEAM.len() as f32;
        for (i, (name, _)) in TEAM.iter().enumerate() {
            let k = if look.rtl { TEAM.len() - 1 - i } else { i };
            let column = Rect::from_min_size(
                pos2(room.left() + slot * k as f32, room.top()),
                vec2(slot, room.height()),
            );
            let mut col = ui.new_child(
                UiBuilder::new()
                    .id_salt(("bento-team", i))
                    .max_rect(column)
                    .layout(Layout::top_down(Align::Center)),
            );
            col.spacing_mut().item_spacing = vec2(6.0, 8.0);
            col.add(Avatar::blob_of(name).size(30.0));
            let mut level = m.capacity[i];
            let length = (column.height() - 30.0 - 8.0 - 8.0 - 18.0).max(40.0);
            col.add(
                Slider::new(&mut level, 0.0..=1.0)
                    .vertical()
                    .length(length)
                    .label(name),
            );
        }
    });

    // A toast that comes and goes, at the far end of the team card's row: the Card look.
    if m.toast > 0.0 {
        let size = vec2(300.0, 62.0);
        let lift = (1.0 - m.toast) * 18.0;
        let x = if look.rtl {
            area.left() + 16.0
        } else {
            area.right() - size.x - 16.0
        };
        let rect = Rect::from_min_size(pos2(x, area.bottom() - size.y - 16.0 + lift), size);
        let painter = ui.painter().clone();
        let fade = |c: egui::Color32| c.gamma_multiply(m.toast);
        let painted = surface(ui, &look, rect, 18.0, Role::Raised, 0.8 * m.toast);
        let _ = painted;
        let icon_at = if look.rtl {
            pos2(rect.right() - 30.0, rect.center().y)
        } else {
            pos2(rect.left() + 30.0, rect.center().y)
        };
        let green = egui::Color32::from_rgb(0x60, 0xd3, 0x94);
        let good = mix(
            mix(green, egui::Color32::BLACK, 0.42),
            mix(green, egui::Color32::WHITE, 0.1),
            look.night,
        );
        Icon::new("success").paint(
            ui,
            Rect::from_center_size(icon_at, vec2(20.0, 20.0)),
            fade(good),
        );
        let text_x = if look.rtl {
            rect.right() - 52.0
        } else {
            rect.left() + 52.0
        };
        let align = if look.rtl {
            egui::Align2::RIGHT_CENTER
        } else {
            egui::Align2::LEFT_CENTER
        };
        painter.text(
            pos2(text_x, rect.center().y - 9.0),
            align,
            "Changes saved",
            egui::FontId::proportional(13.5),
            fade(tokens.text),
        );
        painter.text(
            pos2(text_x, rect.center().y + 10.0),
            align,
            "Everyone on the team sees them now",
            egui::FontId::proportional(12.0),
            fade(mix(tokens.text, tokens.bg, 0.4)),
        );
    }
}
