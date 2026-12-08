//! Glass and materials on the GPU (phase 5): drawn by kittest's wgpu renderer with
//! `photophore::glass::install`.

use std::sync::{Arc, Mutex};

use egui::{Align2, Color32, Rect, Ui, Vec2, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use photophore::glass::{self, GlassLook, Material};
use photophore::palette::Scheme;
use photophore::text::{TextStyle, paint_text};
use photophore::theme::{Mode, Theme};

/// A number the test changes between frames.
type Knob = Arc<Mutex<u32>>;

struct Glassy {
    harness: Harness<'static>,
    knob: Knob,
    /// How many backdrops the last frame with glass drew, and their size.
    stats: Box<dyn Fn() -> (usize, Option<[u32; 2]>)>,
}

impl Glassy {
    fn set(&mut self, n: u32) {
        *self.knob.lock().unwrap() = n;
        self.harness.run_steps(2);
    }

    fn pixel(&mut self, at: egui::Pos2) -> [u8; 4] {
        let image = self.harness.render().expect("render");
        image.get_pixel(at.x as u32, at.y as u32).0
    }
}

/// A harness (one point a pixel) whose wgpu renderer has glass installed when `install`.
fn glassy(size: Vec2, install: bool, app: impl Fn(&mut Ui, u32) + 'static) -> Glassy {
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let knob: Knob = Arc::new(Mutex::new(0));
    let shared = knob.clone();
    let for_install = render_state.clone();
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            if install {
                glass::install(ui.ctx(), &for_install);
            }
            photophore::install(ui.ctx(), Theme::new(Scheme::BLUE).mode(Mode::Dark));
            let n = *shared.lock().unwrap();
            ui.painter()
                .rect_filled(ui.max_rect(), 0.0, photophore::look(ui).tokens.bg);
            app(ui, n);
        });
    harness.run_steps(3);
    Glassy {
        harness,
        knob,
        stats: Box::new(move || glass::stats(&render_state)),
    }
}

fn regular(ui: &Ui) -> GlassLook {
    GlassLook::regular(&photophore::look(ui))
}

fn differs(a: [u8; 4], b: [u8; 4], by: u8) -> bool {
    a.iter().zip(b).any(|(x, y)| x.abs_diff(y) > by)
}

#[test]
fn install_marks_the_context() {
    let mut g = glassy(vec2(80.0, 60.0), true, |ui, _| {
        assert!(glass::installed(ui.ctx()));
    });
    g.set(1);
    let mut plain = glassy(vec2(80.0, 60.0), false, |ui, _| {
        assert!(!glass::installed(ui.ctx()));
    });
    plain.set(1);
}

#[test]
fn gpu_material_is_near_the_cpu_one() {
    let size = vec2(200.0, 120.0);
    let draw = |ui: &mut Ui, _| {
        Material::mesh(Scheme::BLUE)
            .still()
            .paint(ui, ui.max_rect())
    };
    let mut gpu = glassy(size, true, draw);
    let mut cpu = glassy(size, false, draw);
    let (a, b) = (gpu.harness.render().unwrap(), cpu.harness.render().unwrap());
    let mut total = [0.0_f64; 3];
    for (p, q) in a.pixels().zip(b.pixels()) {
        for (t, (x, y)) in total.iter_mut().zip(p.0.iter().zip(q.0.iter())) {
            *t += f64::from(x.abs_diff(*y));
        }
    }
    let n = f64::from(a.width() * a.height());
    for t in total {
        assert!(t / n < 6.0, "mean difference {}", t / n);
    }
}

#[test]
fn a_pane_over_the_material_is_drawn() {
    let mut g = glassy(vec2(240.0, 160.0), true, |ui, n| {
        Material::mesh(Scheme::BLUE)
            .still()
            .paint(ui, ui.max_rect());
        if n == 1 {
            let look = regular(ui);
            glass::pane(
                ui,
                Rect::from_min_size(pos2(60.0, 40.0), vec2(120.0, 80.0)),
                14.0,
                look,
            );
        }
    });
    let (middle, away) = (pos2(120.0, 80.0), pos2(10.0, 150.0));
    let (m0, a0) = (g.pixel(middle), g.pixel(away));
    g.set(1);
    assert!(differs(g.pixel(middle), m0, 3), "the pane is drawn");
    assert!(
        !differs(g.pixel(away), a0, 2),
        "nothing far from it changes"
    );
}

/// A word at the pane's middle, or none.
fn word(ui: &Ui, at: egui::Pos2, show: bool) {
    if show {
        paint_text(
            ui.painter(),
            at,
            Align2::CENTER_CENTER,
            "WWWW",
            TextStyle::Title,
            Color32::WHITE,
        );
    }
}

#[test]
fn glass_sees_the_words_beneath() {
    let pane = Rect::from_min_size(pos2(40.0, 30.0), vec2(160.0, 90.0));
    let mut g = glassy(vec2(240.0, 150.0), true, move |ui, n| {
        word(ui, pane.center(), n == 1);
        let look = GlassLook {
            blur: 0.0,
            ..regular(ui)
        };
        glass::pane(ui, pane, 14.0, look);
    });
    // Over clear glass the word shows through: somewhere in the pane it is much brighter.
    let brightest = |g: &mut Glassy| {
        let image = g.harness.render().unwrap();
        let mut most = 0_u8;
        for y in pane.top() as u32 + 20..pane.bottom() as u32 - 20 {
            for x in pane.left() as u32 + 20..pane.right() as u32 - 20 {
                most = most.max(image.get_pixel(x, y).0[1]);
            }
        }
        image
            .save(std::env::temp_dir().join("photophore_glass_words.png"))
            .unwrap();
        most
    };
    let without = brightest(&mut g);
    g.set(1);
    let with = brightest(&mut g);
    assert!(with > without + 60, "{with} vs {without}");
}

#[test]
fn glass_sees_glass() {
    let big = Rect::from_min_size(pos2(20.0, 20.0), vec2(200.0, 120.0));
    let small = Rect::from_min_size(pos2(90.0, 60.0), vec2(60.0, 40.0));
    let mut g = glassy(vec2(240.0, 160.0), true, move |ui, n| {
        Material::mesh(Scheme::BLUE)
            .still()
            .paint(ui, ui.max_rect());
        let look = regular(ui);
        if n == 1 {
            glass::pane(ui, big, 18.0, look);
        }
        // A word between, so the small pane has a backdrop of its own.
        word(ui, pos2(40.0, 150.0), true);
        glass::pane(ui, small, 10.0, GlassLook { blur: 0.0, ..look });
    });
    let at = small.center();
    let alone = g.pixel(at);
    g.set(1);
    assert!(
        differs(g.pixel(at), alone, 3),
        "the small pane sees the large one"
    );
    assert_eq!((g.stats)().0, 2);
}

#[test]
fn no_pane_no_backdrop() {
    let mut g = glassy(vec2(120.0, 80.0), true, |ui, _| {
        Material::mesh(Scheme::BLUE)
            .still()
            .paint(ui, ui.max_rect());
    });
    g.set(1);
    assert_eq!((g.stats)(), (0, None));
}

#[test]
fn ninth_backdrop_reuses_the_last() {
    let mut g = glassy(vec2(400.0, 120.0), true, |ui, _| {
        let look = regular(ui);
        for i in 0..10 {
            let x = 10.0 + 38.0 * i as f32;
            word(ui, pos2(x + 15.0, 100.0), true);
            glass::pane(
                ui,
                Rect::from_min_size(pos2(x, 20.0), vec2(30.0, 50.0)),
                8.0,
                look,
            );
        }
    });
    g.set(1);
    let _ = g.harness.render().unwrap();
    assert_eq!((g.stats)().0, 8);
}

#[test]
fn resize_refits() {
    let mut g = glassy(vec2(300.0, 120.0), true, |ui, _| {
        let look = regular(ui);
        glass::pane(
            ui,
            Rect::from_min_size(pos2(20.0, 20.0), vec2(80.0, 60.0)),
            10.0,
            look,
        );
    });
    let _ = g.harness.render().unwrap();
    assert_eq!((g.stats)().1, Some([300, 120]));
    g.harness.set_size(vec2(420.0, 140.0));
    g.set(1);
    let _ = g.harness.render().unwrap();
    assert_eq!((g.stats)().1, Some([420, 140]));
}

#[test]
fn odd_panes() {
    let mut g = glassy(vec2(200.0, 120.0), true, |ui, _| {
        let look = regular(ui);
        glass::pane(
            ui,
            Rect::from_min_size(pos2(50.0, 50.0), Vec2::ZERO),
            8.0,
            look,
        );
        glass::pane(
            ui,
            Rect::from_min_size(pos2(150.0, -40.0), vec2(120.0, 80.0)),
            8.0,
            look,
        );
        glass::pane_ex(
            ui,
            Rect::from_min_size(pos2(20.0, 20.0), vec2(40.0, 40.0)),
            8.0,
            look,
            0.0,
            None,
        );
        glass::pane_ex(
            ui,
            Rect::from_min_size(pos2(60.0, 60.0), vec2(40.0, 30.0)),
            8.0,
            look,
            1.0,
            Some((
                Rect::from_min_size(pos2(110.0, 60.0), vec2(20.0, 20.0)),
                6.0,
                12.0,
            )),
        );
    });
    g.set(1);
    let _ = g.harness.render().unwrap();
}

#[test]
fn a_late_picture_shows_at_once() {
    let picture: Arc<Mutex<Option<egui::TextureHandle>>> = Arc::default();
    let kept = picture.clone();
    let pane = Rect::from_min_size(pos2(20.0, 20.0), vec2(120.0, 80.0));
    let mut g = glassy(vec2(160.0, 120.0), true, move |ui, n| {
        if n == 1 {
            let mut slot = kept.lock().unwrap();
            let texture = slot.get_or_insert_with(|| {
                ui.ctx().load_texture(
                    "late",
                    egui::ColorImage::filled([8, 8], Color32::from_rgb(255, 40, 40)),
                    Default::default(),
                )
            });
            ui.painter().image(
                texture.id(),
                pane,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        let look = GlassLook {
            blur: 0.0,
            ..regular(ui)
        };
        glass::pane(ui, pane, 12.0, look);
    });
    let before = g.pixel(pane.center());
    *g.knob.lock().unwrap() = 1;
    g.harness.run_steps(1);
    let after = g.pixel(pane.center());
    assert!(after[0] > before[0] + 40, "{after:?} vs {before:?}");
    drop(picture);
}

// ---------- Finish::Glass (task 4) ----------

use photophore::surface::{Role, floating};
use photophore::theme::Finish;

/// A harness with a theme of floating glass.
fn glassy_theme(
    size: Vec2,
    install: bool,
    mode: Mode,
    app: impl Fn(&mut Ui, u32) + 'static,
) -> Glassy {
    glassy(size, install, move |ui, n| {
        photophore::install(
            ui.ctx(),
            Theme::new(Scheme::BLUE)
                .mode(mode)
                .floating_finish(Finish::Glass),
        );
        app(ui, n);
    })
}

#[test]
fn glass_is_a_floating_finish_only() {
    let mut g = glassy(vec2(80.0, 60.0), true, |ui, _| {
        photophore::install(ui.ctx(), Theme::new(Scheme::BLUE).finish(Finish::Glass));
        let look = photophore::look(ui);
        assert_eq!(look.finish, Finish::Soft);
        assert_eq!(look.floating_finish, Finish::Glass);
    });
    g.set(1);
}

/// How many paint callbacks the ui's layer holds so far this frame.
fn count_callbacks(ui: &Ui) -> usize {
    ui.ctx().graphics(|g| {
        g.get(ui.layer_id()).map_or(0, |list| {
            list.all_entries()
                .filter(|c| matches!(c.shape, egui::Shape::Callback(_)))
                .count()
        })
    })
}

#[test]
fn keycaps_stay_soft_under_glass() {
    let seen: Arc<Mutex<Vec<bool>>> = Arc::default();
    let kept = seen.clone();
    let mut g = glassy_theme(vec2(160.0, 100.0), true, Mode::Dark, move |ui, _| {
        let look = photophore::look(ui);
        let r = Rect::from_min_size(pos2(20.0, 20.0), vec2(40.0, 24.0));
        let n0 = count_callbacks(ui);
        floating(ui, &look, r, 6.0, Role::Raised, 0.15);
        let n1 = count_callbacks(ui);
        floating(
            ui,
            &look,
            r.translate(vec2(60.0, 0.0)),
            6.0,
            Role::Surface,
            0.9,
        );
        let n2 = count_callbacks(ui);
        kept.lock().unwrap().extend([n1 == n0, n2 == n1 + 1]);
    });
    g.set(1);
    let seen = seen.lock().unwrap();
    assert!(seen.iter().all(|b| *b), "{seen:?}");
}

#[test]
fn fallback_without_install() {
    let seen: Arc<Mutex<Option<(usize, u8)>>> = Arc::default();
    let kept = seen.clone();
    let mut g = glassy_theme(vec2(160.0, 100.0), false, Mode::Dark, move |ui, _| {
        let look = photophore::look(ui);
        let painted = floating(
            ui,
            &look,
            Rect::from_min_size(pos2(20.0, 20.0), vec2(100.0, 50.0)),
            14.0,
            Role::Surface,
            0.9,
        );
        *kept.lock().unwrap() = Some((count_callbacks(ui), painted.fill.a()));
    });
    g.set(1);
    let (callbacks, alpha) = seen.lock().unwrap().unwrap();
    assert_eq!(callbacks, 0, "no glass without install");
    assert_eq!(alpha, 235, "a tinted card at 0.92");
}

#[test]
fn words_on_glass_read() {
    // A menu-sized pane over a white picture, by night: the tint deepens so its words read.
    let pane = Rect::from_min_size(pos2(30.0, 30.0), vec2(180.0, 120.0));
    let ink: Arc<Mutex<Color32>> = Arc::new(Mutex::new(Color32::WHITE));
    let kept = ink.clone();
    let mut g = glassy_theme(vec2(240.0, 180.0), true, Mode::Dark, move |ui, _| {
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, Color32::from_gray(250));
        let look = photophore::look(ui);
        *kept.lock().unwrap() = floating(ui, &look, pane, 14.0, Role::Surface, 0.9).ink;
    });
    let image = g.harness.render().unwrap();
    let (mut sum, mut n) = ([0.0_f32; 3], 0.0);
    for y in pane.top() as u32 + 24..pane.bottom() as u32 - 24 {
        for x in pane.left() as u32 + 24..pane.right() as u32 - 24 {
            let p = image.get_pixel(x, y).0;
            for k in 0..3 {
                sum[k] += f32::from(p[k]);
            }
            n += 1.0;
        }
    }
    let mean = Color32::from_rgb((sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8);
    let ink = *ink.lock().unwrap();
    let c = photophore::palette::contrast(ink, mean);
    assert!(c >= 4.5, "{ink:?} on {mean:?}: {c:.2}");
}

/// A page of the kit in floating glass, for the eye: a material, words, a floating toolbar,
/// a menu open from a button, and a toast. Compare with board 5.1, column A.
#[test]
fn glass_floating_looks_like_this() {
    use photophore::feedback::{Toast, Toasts};
    use photophore::navigation::{ToolButton, Toolbar, ToolbarLook};
    use photophore::overlay::{Menu, MenuItem, dropdown, menu_id};
    use photophore::theme::Direction;
    use photophore::widgets::Button;

    let mut results = egui_kittest::SnapshotResults::new();
    for (mode, direction, name) in [
        (Mode::Dark, Direction::Ltr, "glass_floating_night"),
        (Mode::Light, Direction::Rtl, "glass_floating_day_rtl"),
    ] {
        let render_state = egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            Default::default(),
        );
        let renderer =
            egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
        let frame = Arc::new(Mutex::new(0_u32));
        let mut h = Harness::builder()
            .with_size(vec2(520.0, 360.0))
            .with_pixels_per_point(2.0)
            .with_step_dt(1.0 / 60.0)
            .with_accessibility_check(false)
            .renderer(renderer)
            .build_ui(move |ui| {
                glass::install(ui.ctx(), &render_state);
                photophore::install(
                    ui.ctx(),
                    Theme::new(Scheme::BLUE)
                        .mode(mode)
                        .direction(direction)
                        .floating_finish(Finish::Glass),
                );
                let look = photophore::look(ui);
                let full = ui.max_rect();
                Material::mesh(Scheme::BLUE).still().paint(ui, full);
                let he = look.rtl;
                for (i, (en, hb)) in [
                    ("Harbour at dawn", "הנמל עם שחר"),
                    ("Lights over the old market", "אורות מעל השוק הישן"),
                    ("Studio portraits", "דיוקנאות בסטודיו"),
                    ("Rain on the window", "גשם על החלון"),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = full.top() + 120.0 + 36.0 * i as f32;
                    let (x, anchor) = if he {
                        (full.right() - 24.0, Align2::RIGHT_CENTER)
                    } else {
                        (full.left() + 24.0, Align2::LEFT_CENTER)
                    };
                    paint_text(
                        ui.painter(),
                        pos2(x, y),
                        anchor,
                        if he { hb } else { en },
                        TextStyle::Heading,
                        look.tokens.text,
                    );
                }
                let bar = Rect::from_min_size(
                    full.min + vec2(12.0, 12.0),
                    vec2(full.width() - 24.0, 46.0),
                );
                Toolbar::new()
                    .look(ToolbarLook::Floating)
                    .add(ToolButton::new(
                        "sidebar",
                        if he { "סרגל צד" } else { "Sidebar" },
                    ))
                    .add(ToolButton::new(
                        "search",
                        if he { "חיפוש" } else { "Search" },
                    ))
                    .add(ToolButton::new("plus", if he { "חדש" } else { "New" }))
                    .show(ui, bar);
                let button = Rect::from_min_size(
                    pos2(
                        if he {
                            full.left() + 24.0
                        } else {
                            full.right() - 24.0 - 110.0
                        },
                        full.top() + 72.0,
                    ),
                    vec2(110.0, 38.0),
                );
                let response = ui.put(
                    button,
                    Button::secondary(if he { "פעולות" } else { "Actions" }),
                );
                let mut n = frame.lock().unwrap();
                if *n == 1 {
                    photophore::overlay::open(ui.ctx(), menu_id(&response));
                    Toasts::push(
                        ui.ctx(),
                        Toast::good(if he { "נשמר" } else { "Saved" }).text(if he {
                            "3 תמונות הועברו לטיולים"
                        } else {
                            "3 photos moved to Trips"
                        }),
                    );
                }
                *n += 1;
                let _ = dropdown(
                    &response,
                    Menu::new()
                        .item(
                            MenuItem::new(if he { "אלבום חדש" } else { "New album" })
                                .icon("folder-plus"),
                        )
                        .item(MenuItem::new(if he { "שינוי שם" } else { "Rename" }).icon("edit"))
                        .item(MenuItem::new(if he { "שיתוף" } else { "Share" }).icon("share"))
                        .separator()
                        .item(
                            MenuItem::new(if he { "מחיקה" } else { "Delete" })
                                .icon("trash")
                                .danger(true),
                        ),
                );
                Toasts::show(ui.ctx());
            });
        h.run_steps(90);
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---------- Morph (task 5, pick 5.2) ----------

use photophore::overlay::{Menu, MenuItem, dropdown, menu_id};

struct Menued {
    harness: Harness<'static>,
    finish: Arc<Mutex<Finish>>,
    menu: Arc<Mutex<Option<egui::Id>>>,
    opener: Arc<Mutex<Rect>>,
}

/// A page with an "Actions" button that opens a menu, in a theme of `finish` floating surfaces.
fn menued(finish: Finish, reduced: bool, rtl: bool) -> Menued {
    use photophore::theme::Direction;
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let menu: Arc<Mutex<Option<egui::Id>>> = Arc::default();
    let opener: Arc<Mutex<Rect>> = Arc::new(Mutex::new(Rect::NOTHING));
    let (m, o) = (menu.clone(), opener.clone());
    let finish = Arc::new(Mutex::new(finish));
    let f = finish.clone();
    let mut harness = Harness::builder()
        .with_size(vec2(420.0, 320.0))
        .with_step_dt(1.0 / 60.0)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            glass::install(ui.ctx(), &render_state);
            photophore::install(
                ui.ctx(),
                Theme::new(Scheme::BLUE)
                    .mode(Mode::Dark)
                    .floating_finish(*f.lock().unwrap())
                    .reduced_motion(reduced)
                    .direction(if rtl { Direction::Rtl } else { Direction::Ltr }),
            );
            let button = Rect::from_min_size(pos2(250.0, 20.0), vec2(110.0, 38.0));
            let r = ui.put(button, photophore::widgets::Button::secondary("Actions"));
            *m.lock().unwrap() = Some(menu_id(&r));
            *o.lock().unwrap() = r.rect;
            let _ = dropdown(
                &r,
                Menu::new()
                    .item(MenuItem::new("New album"))
                    .item(MenuItem::new("Rename"))
                    .item(MenuItem::new("Share")),
            );
        });
    harness.run_steps(2);
    Menued {
        harness,
        finish,
        menu,
        opener,
    }
}

impl Menued {
    fn open(&mut self) {
        self.harness.get_by_label("Actions").click();
        self.harness.step();
    }

    fn morph(&self) -> Option<(Rect, f32)> {
        let id = self.menu.lock().unwrap().unwrap();
        photophore::overlay::morph_of(&self.harness.ctx, id)
    }
}

fn distance(a: Rect, b: Rect) -> f32 {
    (a.min - b.min).length() + (a.max - b.max).length()
}

#[test]
fn morph_starts_at_the_opener() {
    let mut m = menued(Finish::Glass, false, false);
    m.open();
    m.harness.step();
    let (rect, o) = m.morph().expect("a menu in glass grows out of its button");
    let opener = *m.opener.lock().unwrap();
    assert!(o < 0.25, "{o}");
    assert!(
        distance(rect, opener) < 0.4 * distance(opener, opener.expand(200.0)),
        "{rect:?}"
    );
}

#[test]
fn morph_midway_follows_the_travel_spring() {
    let mut m = menued(Finish::Glass, false, false);
    m.open();
    let mut last = 0.0;
    let mut rose = false;
    for _ in 0..20 {
        m.harness.step();
        let (_, o) = m.morph().unwrap();
        rose |= o > last;
        last = o;
    }
    assert!(rose && (0.9..1.15).contains(&last), "{last}");
    // Settled: it stands where the menu is.
    for _ in 0..60 {
        m.harness.step();
    }
    assert!(m.morph().is_none_or(|(_, o)| (o - 1.0).abs() < 0.01));
}

#[test]
fn morph_back_on_close() {
    let mut m = menued(Finish::Glass, false, false);
    m.open();
    for _ in 0..40 {
        m.harness.step();
    }
    m.harness.key_press(egui::Key::Escape);
    m.harness.step();
    let closing = photophore::overlay::closing_rects(&m.harness.ctx);
    assert_eq!(closing.len(), 1, "the glass goes back to the button");
    let first = closing[0];
    for _ in 0..6 {
        m.harness.step();
    }
    let opener = *m.opener.lock().unwrap();
    let later = photophore::overlay::closing_rects(&m.harness.ctx);
    assert!(later.is_empty() || distance(later[0], opener) < distance(first, opener));
    for _ in 0..90 {
        m.harness.step();
    }
    assert!(photophore::overlay::closing_rects(&m.harness.ctx).is_empty());
}

#[test]
fn no_morph_without_glass() {
    let mut m = menued(Finish::Soft, false, false);
    m.open();
    m.harness.step();
    assert!(m.morph().is_none());
}

#[test]
fn no_morph_with_reduced_motion() {
    let mut m = menued(Finish::Glass, true, false);
    m.open();
    m.harness.step();
    assert!(m.morph().is_none());
}

#[test]
fn morph_in_hebrew_grows_from_the_button() {
    let mut m = menued(Finish::Glass, false, true);
    m.open();
    m.harness.step();
    let (rect, _) = m.morph().unwrap();
    let opener = *m.opener.lock().unwrap();
    assert!(rect.intersects(opener), "{rect:?} {opener:?}");
}

// ---------- TabBar (task 6, pick 5.3) ----------

use egui_kittest::kittest::NodeT;
use photophore::glass::TabBar;

fn tab_bar_harness(
    install: bool,
    reduced: bool,
    rtl: bool,
) -> (Harness<'static>, Arc<Mutex<usize>>) {
    use photophore::theme::Direction;
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let chosen = Arc::new(Mutex::new(0_usize));
    let kept = chosen.clone();
    let mut h = Harness::builder()
        .with_size(vec2(360.0, 120.0))
        .with_step_dt(1.0 / 60.0)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            if install {
                glass::install(ui.ctx(), &render_state);
            }
            photophore::install(
                ui.ctx(),
                Theme::new(Scheme::BLUE)
                    .mode(Mode::Dark)
                    .reduced_motion(reduced)
                    .direction(if rtl { Direction::Rtl } else { Direction::Ltr }),
            );
            Material::mesh(Scheme::BLUE)
                .still()
                .paint(ui, ui.max_rect());
            ui.add_space(30.0);
            let mut c = *kept.lock().unwrap();
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                TabBar::new("places", &mut c)
                    .tab("image", "Albums")
                    .tab("map", "Places")
                    .tab("users", "People")
                    .tab("search", "Search")
                    .show(ui);
            });
            *kept.lock().unwrap() = c;
        });
    h.run_steps(2);
    (h, chosen)
}

#[test]
fn tab_bar_click_chooses() {
    let (mut h, chosen) = tab_bar_harness(true, false, false);
    h.get_by_label("People").click();
    h.run_steps(2);
    assert_eq!(*chosen.lock().unwrap(), 2);
}

#[test]
fn tab_bar_arrows_move_and_mirror() {
    for (rtl, key, expected) in [
        (false, egui::Key::ArrowRight, 1),
        (true, egui::Key::ArrowLeft, 1),
        (true, egui::Key::ArrowRight, 0),
    ] {
        let (mut h, chosen) = tab_bar_harness(true, false, rtl);
        h.get_by_label("Albums").focus();
        h.run_steps(1);
        h.key_press(key);
        h.run_steps(2);
        assert_eq!(*chosen.lock().unwrap(), expected, "rtl {rtl}, {key:?}");
    }
}

#[test]
fn tab_bar_marker_slides_and_stretches() {
    let (mut h, chosen) = tab_bar_harness(true, false, false);
    let still = glass::marker_of(&h.ctx, "places").unwrap();
    *chosen.lock().unwrap() = 2;
    h.run_steps(4);
    let moving = glass::marker_of(&h.ctx, "places").unwrap();
    assert!(
        moving.width() > still.width() + 4.0,
        "it stretches on its way"
    );
    assert!(moving.center().x > still.center().x, "toward the third tab");
    h.run_steps(90);
    let there = glass::marker_of(&h.ctx, "places").unwrap();
    assert!((there.width() - still.width()).abs() < 0.5);
}

#[test]
fn tab_bar_still_with_reduced_motion() {
    let (mut h, chosen) = tab_bar_harness(true, true, false);
    let still = glass::marker_of(&h.ctx, "places").unwrap();
    *chosen.lock().unwrap() = 3;
    h.run_steps(1);
    let now = glass::marker_of(&h.ctx, "places").unwrap();
    assert!((now.width() - still.width()).abs() < 0.01, "no stretch");
    assert!(now.center().x > still.center().x + 200.0, "there at once");
}

#[test]
fn tab_bar_names_for_screen_readers() {
    let (mut h, chosen) = tab_bar_harness(false, false, false);
    *chosen.lock().unwrap() = 1;
    h.run_steps(2);
    let places = h.get_by_label("Places");
    assert_eq!(places.accesskit_node().role(), egui::accesskit::Role::Tab);
    assert!(places.accesskit_node().is_selected().unwrap_or(false));
    assert!(
        !h.get_by_label("Albums")
            .accesskit_node()
            .is_selected()
            .unwrap_or(false)
    );
}

#[test]
fn tab_bar_looks_like_this() {
    let mut results = egui_kittest::SnapshotResults::new();
    for (rtl, name) in [
        (false, "glass_tab_bar_night"),
        (true, "glass_tab_bar_night_rtl"),
    ] {
        let (mut h, chosen) = tab_bar_harness(true, false, rtl);
        *chosen.lock().unwrap() = 1;
        h.run_steps(60);
        h.snapshot(name);
        results.extend_harness(&mut h);
    }
    results.unwrap();
}

// ---------- Lens (task 7, pick 5.4) ----------

use photophore::glass::Lens;

fn lens_harness(install: bool) -> (Harness<'static>, Arc<Mutex<egui::Pos2>>) {
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let at = Arc::new(Mutex::new(pos2(100.0, 90.0)));
    let kept = at.clone();
    let mut h = Harness::builder()
        .with_size(vec2(320.0, 200.0))
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            if install {
                glass::install(ui.ctx(), &render_state);
            }
            photophore::install(ui.ctx(), Theme::new(Scheme::BLUE).mode(Mode::Dark));
            let full = ui.max_rect();
            Material::mesh(Scheme::BLUE).still().paint(ui, full);
            for i in 0..4 {
                word(ui, pos2(60.0 + 70.0 * i as f32, 100.0), true);
            }
            let mut p = *kept.lock().unwrap();
            Lens::new(&mut p).name("Magnifier").within(full).show(ui);
            *kept.lock().unwrap() = p;
        });
    h.run_steps(2);
    (h, at)
}

#[test]
fn lens_drag_moves() {
    let (mut h, at) = lens_harness(true);
    let from = *at.lock().unwrap();
    h.drag_at(from);
    h.run_steps(1);
    h.hover_at(from + vec2(40.0, 10.0));
    h.run_steps(1);
    h.drop_at(from + vec2(40.0, 10.0));
    h.run_steps(1);
    let now = *at.lock().unwrap();
    assert!((now - from - vec2(40.0, 10.0)).length() < 1.5, "{now:?}");
}

#[test]
fn lens_arrows_move() {
    let (mut h, at) = lens_harness(true);
    h.get_by_label("Magnifier").focus();
    h.run_steps(1);
    let from = *at.lock().unwrap();
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(1);
    assert_eq!(*at.lock().unwrap(), from + vec2(1.0, 0.0));
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    h.run_steps(1);
    assert_eq!(*at.lock().unwrap(), from + vec2(1.0, 10.0));
}

#[test]
fn lens_kept_inside() {
    let (mut h, at) = lens_harness(true);
    *at.lock().unwrap() = pos2(-500.0, 900.0);
    h.run_steps(1);
    // The room is the page less its 8-point margin; the whole disc (radius 50) stays inside.
    assert_eq!(*at.lock().unwrap(), pos2(8.0 + 50.0, 192.0 - 50.0));
}

#[test]
fn lens_named_and_drawn() {
    let (mut h, _) = lens_harness(true);
    assert!(h.query_by_label("Magnifier").is_some());
    h.snapshot("glass_lens_night");
}

// ---------- review fixes ----------

/// An app with MSAA (eframe's `multisampling: 4`) draws glass into a 4-sample pass.
#[test]
fn glass_draws_into_a_multisampled_pass() {
    let state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let ctx = egui::Context::default();
    glass::install_msaa(&ctx, &state, 4);
    // Draws the pane and material pipelines into a 4-sample target; wgpu panics on a
    // pipeline whose sample count is not the pass's.
    glass::draw_test_pass(&state, 4);
}

/// The fault the test above guards: one-sample glass in a 4-sample pass fails.
#[test]
#[should_panic]
fn one_sample_glass_fails_in_a_multisampled_pass() {
    let state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    glass::install(&egui::Context::default(), &state);
    glass::draw_test_pass(&state, 4);
}

#[test]
fn tab_bar_arrows_step_one_tab_each() {
    let (mut h, chosen) = tab_bar_harness(true, false, false);
    h.get_by_label("Albums").focus();
    // (The frame the kit asks for after a widget gains the focus.)
    h.run_steps(2);
    for expected in [1, 2, 3] {
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(*chosen.lock().unwrap(), expected);
    }
    h.key_press(egui::Key::ArrowLeft);
    h.run_steps(2);
    assert_eq!(*chosen.lock().unwrap(), 2);
}

#[test]
fn lens_keeps_the_focus_among_neighbours() {
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let at = Arc::new(Mutex::new(pos2(160.0, 100.0)));
    let kept = at.clone();
    let mut h = Harness::builder()
        .with_size(vec2(320.0, 200.0))
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            glass::install(ui.ctx(), &render_state);
            photophore::install(ui.ctx(), Theme::new(Scheme::BLUE).mode(Mode::Dark));
            for (x, y, name) in [
                (10.0, 90.0, "West"),
                (260.0, 90.0, "East"),
                (140.0, 10.0, "North"),
                (140.0, 170.0, "South"),
            ] {
                ui.put(
                    Rect::from_min_size(pos2(x, y), vec2(50.0, 24.0)),
                    photophore::widgets::Button::secondary(name),
                );
            }
            let mut p = *kept.lock().unwrap();
            Lens::new(&mut p).radius(30.0).name("Magnifier").show(ui);
            *kept.lock().unwrap() = p;
        });
    h.run_steps(2);
    h.get_by_label("Magnifier").focus();
    h.run_steps(2);
    let from = *at.lock().unwrap();
    for key in [
        egui::Key::ArrowRight,
        egui::Key::ArrowRight,
        egui::Key::ArrowDown,
        egui::Key::ArrowLeft,
    ] {
        h.key_press(key);
        h.run_steps(1);
    }
    assert_eq!(
        *at.lock().unwrap(),
        from + vec2(1.0, 1.0),
        "every press moved the lens"
    );
}

/// A pane in a layer moved partly off the screen (a sheet sliding in) stays its own shape.
#[test]
fn glass_in_a_layer_moved_off_screen() {
    let mut g = glassy(vec2(240.0, 160.0), true, |ui, _| {
        ui.painter().rect_filled(ui.max_rect(), 0.0, Color32::WHITE);
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("moved"));
        egui::Area::new(egui::Id::unique("moved"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(0.0, 0.0))
            .show(ui.ctx(), |ui| {
                let look = GlassLook {
                    shadow: 0.0,
                    ..regular(ui)
                };
                glass::pane(
                    ui,
                    Rect::from_min_size(pos2(60.0, 40.0), vec2(120.0, 80.0)),
                    10.0,
                    look,
                );
            });
        ui.ctx().set_transform_layer(
            layer,
            egui::emath::TSTransform::from_translation(vec2(100.0, 0.0)),
        );
    });
    g.set(1);
    let image = g.harness.render().unwrap();
    let bg = image.get_pixel(20, 80).0;
    let px = |x: u32| image.get_pixel(x, 80).0;
    // Moved, the pane runs from 160 to 280 (off the screen at 240).
    assert!(!differs(px(150), bg, 3), "nothing left of the pane");
    assert!(differs(px(190), bg, 3), "the pane where it was moved");
}

/// Backdrops are let go when the glass goes (they are a screen's worth of pixels each).
#[test]
fn backdrops_go_when_glass_goes() {
    let mut g = glassy(vec2(200.0, 120.0), true, |ui, n| {
        if n == 0 {
            let look = regular(ui);
            glass::pane(
                ui,
                Rect::from_min_size(pos2(20.0, 20.0), vec2(80.0, 60.0)),
                10.0,
                look,
            );
        }
    });
    let _ = g.harness.render().unwrap();
    assert!((g.stats)().1.is_some());
    g.set(1);
    let _ = g.harness.render().unwrap();
    assert_eq!((g.stats)().1, None);
}

/// A texture made before `install` and then changed in part does not stop the app.
#[test]
fn a_partial_update_of_a_texture_made_before_install() {
    let handle: Arc<Mutex<Option<egui::TextureHandle>>> = Arc::default();
    let kept = handle.clone();
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let frame = Arc::new(Mutex::new(0_u32));
    let mut h = Harness::builder()
        .with_size(vec2(120.0, 80.0))
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui(move |ui| {
            let mut n = frame.lock().unwrap();
            *n += 1;
            let mut slot = kept.lock().unwrap();
            let texture = slot.get_or_insert_with(|| {
                ui.ctx().load_texture(
                    "early",
                    egui::ColorImage::filled([8, 8], Color32::RED),
                    Default::default(),
                )
            });
            if *n >= 3 {
                glass::install(ui.ctx(), &render_state);
            }
            if *n == 5 {
                texture.set_partial(
                    [0, 0],
                    egui::ColorImage::filled([2, 2], Color32::BLUE),
                    Default::default(),
                );
            }
            ui.painter().image(
                texture.id(),
                Rect::from_min_size(pos2(10.0, 10.0), vec2(40.0, 40.0)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            photophore::install(ui.ctx(), Theme::default());
            let look = GlassLook::regular(&photophore::look(ui));
            glass::pane(
                ui,
                Rect::from_min_size(pos2(20.0, 20.0), vec2(60.0, 40.0)),
                8.0,
                look,
            );
        });
    for _ in 0..8 {
        h.run_steps(1);
        let _ = h.render().unwrap();
    }
}

/// A closing glass in a theme changed meanwhile to no glass just goes.
#[test]
fn closing_glass_goes_when_the_theme_has_none() {
    let mut m = menued(Finish::Glass, false, false);
    m.open();
    for _ in 0..30 {
        m.harness.step();
    }
    m.harness.key_press(egui::Key::Escape);
    m.harness.step();
    assert_eq!(photophore::overlay::closing_rects(&m.harness.ctx).len(), 1);
    *m.finish.lock().unwrap() = Finish::Soft;
    m.harness.step();
    m.harness.step();
    assert!(photophore::overlay::closing_rects(&m.harness.ctx).is_empty());
}
