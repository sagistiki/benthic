//! Materials and glass (phase 5) live: a Mesh material behind, every floating thing in glass,
//! the glass tab bar and the lens. `cargo run -p photophore-gallery --example glass`
//! (`PHOTOPHORE_RTL=1` for Hebrew, `PHOTOPHORE_DAY=1` for day; `PHOTOPHORE_SHOT=<file.ppm>`
//! opens the menu, saves a picture of the window and closes, for checking).

use eframe::egui;
use photophore::feedback::{Toast, Toasts};
use photophore::glass::{Lens, Material, TabBar};
use photophore::navigation::{ToolButton, Toolbar, ToolbarLook};
use photophore::overlay::{Menu, MenuItem, dropdown};
use photophore::palette::Scheme;
use photophore::text::{TextStyle, paint_text};
use photophore::theme::{Direction, Finish, Mode, Theme};
use photophore::widgets::{Button, Segmented};

struct App {
    theme: Theme,
    finish: u8,
    scheme: usize,
    tab: usize,
    lens: egui::Pos2,
    shot: Option<std::path::PathBuf>,
    frame: u32,
}

/// Saves a picture as a PPM file (no image library needed).
fn save_ppm(image: &egui::ColorImage, path: &std::path::Path) {
    let [w, h] = image.resolution();
    let mut bytes = format!("P6\n{w} {h}\n255\n").into_bytes();
    for p in image.pixels() {
        bytes.extend_from_slice(&[p.r(), p.g(), p.b()]);
    }
    let _ = std::fs::write(path, bytes);
}

impl App {
    fn say<'s>(&self, en: &'s str, he: &'s str) -> &'s str {
        if self.theme.direction == Direction::Rtl {
            he
        } else {
            en
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let finish =
            [Finish::Soft, Finish::Satin, Finish::Clay, Finish::Glass][self.finish as usize];
        let scheme = Scheme::ALL[self.scheme].1;
        photophore::install(
            ui.ctx(),
            Theme {
                scheme,
                ..self.theme
            }
            .floating_finish(finish),
        );
        let look = photophore::look(ui);
        let full = ui.max_rect();
        Material::mesh(scheme).paint(ui, full);
        let rtl = look.rtl;

        // Words on the page, for the glass to bend.
        let rows = [
            ("Harbour at dawn", "הנמל עם שחר"),
            ("Lights over the old market", "אורות מעל השוק הישן"),
            ("Studio portraits", "דיוקנאות בסטודיו"),
            ("Rain on the window", "גשם על החלון"),
        ];
        for (i, (en, he)) in rows.iter().enumerate() {
            let y = full.top() + 150.0 + 44.0 * i as f32;
            let (x, anchor) = if rtl {
                (full.right() - 32.0, egui::Align2::RIGHT_CENTER)
            } else {
                (full.left() + 32.0, egui::Align2::LEFT_CENTER)
            };
            paint_text(
                ui.painter(),
                egui::pos2(x, y),
                anchor,
                self.say(en, he),
                TextStyle::Title,
                look.tokens.text,
            );
        }

        // A floating toolbar across the top.
        let bar = egui::Rect::from_min_size(
            full.min + egui::vec2(16.0, 16.0),
            egui::vec2(full.width() - 32.0, 48.0),
        );
        Toolbar::new()
            .look(ToolbarLook::Floating)
            .add(ToolButton::new("sidebar", self.say("Sidebar", "סרגל צד")))
            .add(ToolButton::new("search", self.say("Search", "חיפוש")))
            .add(ToolButton::new("plus", self.say("New", "חדש")))
            .show(ui, bar);

        // The finish and the colour set, and a menu and a toast to see glass arrive.
        let controls = egui::Rect::from_min_size(
            egui::pos2(full.left() + 32.0, full.top() + 84.0),
            egui::vec2(full.width() - 64.0, 40.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(controls), |ui| {
            ui.horizontal(|ui| {
                let (soft, satin, clay, glass) = (
                    self.say("Soft", "רך"),
                    self.say("Satin", "סאטן"),
                    self.say("Clay", "חימר"),
                    self.say("Glass", "זכוכית"),
                );
                ui.add(
                    Segmented::new(&mut self.finish)
                        .item(0, soft)
                        .item(1, satin)
                        .item(2, clay)
                        .item(3, glass)
                        .width(300.0),
                );
                if ui
                    .add(Button::secondary(self.say("Colours", "צבעים")))
                    .clicked()
                {
                    self.scheme = (self.scheme + 1) % Scheme::ALL.len();
                }
                let actions = ui.add(Button::secondary(self.say("Actions", "פעולות")));
                if self.shot.is_some() && self.frame == 20 {
                    photophore::overlay::open_from(
                        ui.ctx(),
                        photophore::overlay::menu_id(&actions),
                        actions.id,
                    );
                }
                let picked = dropdown(
                    &actions,
                    Menu::new()
                        .item(MenuItem::new(self.say("New album", "אלבום חדש")).icon("folder-plus"))
                        .item(MenuItem::new(self.say("Rename", "שינוי שם")).icon("edit"))
                        .item(MenuItem::new(self.say("Share", "שיתוף")).icon("share"))
                        .separator()
                        .item(
                            MenuItem::new(self.say("Delete", "מחיקה"))
                                .icon("trash")
                                .danger(true),
                        ),
                );
                if picked.is_some() {
                    Toasts::push(
                        ui.ctx(),
                        Toast::good(self.say("Saved", "נשמר"))
                            .text(self.say("3 photos moved to Trips", "3 תמונות הועברו לטיולים")),
                    );
                }
            });
        });

        // The lens, over the words.
        let name = self.say("Magnifier", "זכוכית מגדלת");
        Lens::new(&mut self.lens).name(name).within(full).show(ui);

        // The tab bar at the bottom.
        let tabs = egui::Rect::from_center_size(
            egui::pos2(full.center().x, full.bottom() - 24.0 - 31.0),
            egui::vec2(320.0, 62.0),
        );
        let (albums, places, people, search) = (
            self.say("Albums", "אלבומים"),
            self.say("Places", "מקומות"),
            self.say("People", "אנשים"),
            self.say("Search", "חיפוש"),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(tabs), |ui| {
            TabBar::new("example", &mut self.tab)
                .tab("image", albums)
                .tab("map", places)
                .tab("users", people)
                .tab("search", search)
                .show(ui);
        });
        Toasts::show(ui.ctx());
        self.frame += 1;
        if let Some(path) = self.shot.clone() {
            ui.ctx().request_repaint();
            if self.frame == 70 {
                let callback = egui::ScreenshotCallback::new(move |image| save_ppm(&image, &path));
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Screenshot(callback));
            }
            if self.frame == 90 {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn main() -> eframe::Result {
    let rtl = std::env::var("PHOTOPHORE_RTL").is_ok_and(|v| v == "1");
    let day = std::env::var("PHOTOPHORE_DAY").is_ok_and(|v| v == "1");
    let theme = Theme::default()
        .direction(if rtl { Direction::Rtl } else { Direction::Ltr })
        .mode(if day { Mode::Light } else { Mode::Dark });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([980.0, 680.0])
            .with_title("Photophore glass"),
        ..Default::default()
    };
    eframe::run_native(
        "Photophore glass",
        options,
        Box::new(move |cc| {
            if let Some(state) = cc.wgpu_render_state.as_ref() {
                photophore::glass::install(&cc.egui_ctx, state);
            }
            Ok(Box::new(App {
                theme,
                finish: 3,
                scheme: 0,
                tab: 0,
                lens: egui::pos2(260.0, 240.0),
                shot: std::env::var_os("PHOTOPHORE_SHOT").map(Into::into),
                frame: 0,
            }))
        }),
    )
}
