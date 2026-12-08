//! Glass and materials on the GPU (phase 5): drawn by kittest's wgpu renderer with
//! `photophore::glass::install`.

use std::sync::{Arc, Mutex};

use egui::{Align2, Color32, Rect, Ui, Vec2, pos2, vec2};
use egui_kittest::Harness;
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
