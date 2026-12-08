//! Materials: the Mesh gradient of a colour set (Sagi's picks 5.5–5.7), with a fine grain.

use std::time::Duration;

use egui::{Mesh, Rect, Shape, Ui, Vec2, pos2, vec2};

use crate::palette::{Scheme, colour_of};

/// How much grain lies over a material (Sagi's pick 5.6: Fine).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Grain {
    None,
    /// A faint grain, seen up close; it hides the gradient's banding.
    #[default]
    Fine,
}

impl Grain {
    /// The boards' amount, 0 to 1 (the shader takes 0.11 times this).
    pub fn amount(self) -> f32 {
        match self {
            Grain::None => 0.0,
            Grain::Fine => 0.25,
        }
    }
}

/// A living background: the four gradient stops of a colour set, each pulling on what is near
/// it, drifting slowly. Paint it under a page or a part of one with `paint`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub scheme: Scheme,
    pub grain: Grain,
    /// Does not drift (and asks for no frames).
    pub still: bool,
}

/// Rows and columns of the grid the CPU draws a material with.
const GRID: (usize, usize) = (24, 16);

/// Frames a second while a material drifts.
const DRIFT_FPS: f32 = 30.0;

impl Material {
    /// The twelve ready materials (Sagi's pick 5.7): one for each colour set, in `Scheme::ALL` order.
    pub const ALL: [(&'static str, Scheme); 12] = Scheme::ALL;

    /// The Mesh of a colour set, with the fine grain.
    pub fn mesh(scheme: Scheme) -> Material {
        Material {
            scheme,
            grain: Grain::Fine,
            still: false,
        }
    }

    /// The Mesh of the installed theme's colour set.
    pub fn of_theme(ctx: &egui::Context) -> Material {
        Material::mesh(crate::theme(ctx).scheme)
    }

    pub fn grain(self, grain: Grain) -> Material {
        Material { grain, ..self }
    }

    /// Does not drift.
    pub fn still(self) -> Material {
        Material {
            still: true,
            ..self
        }
    }

    /// The moment of the drift shown now: 0 when still or with reduced motion.
    pub(crate) fn time(&self, ui: &Ui) -> f32 {
        let look = crate::look(ui);
        if self.still || look.reduced_motion {
            0.0
        } else {
            // (No wrapping: its sines share no period, and a wrap would make it jump.)
            ui.input(|i| i.time) as f32
        }
    }

    /// Paints the material over `rect`.
    pub fn paint(&self, ui: &Ui, rect: Rect) {
        if !rect.is_positive() || !ui.is_rect_visible(rect) {
            return;
        }
        let look = crate::look(ui);
        let stops = self.scheme.stops(0.5 < look.night);
        let time = self.time(ui);
        #[cfg(feature = "glass")]
        if super::installed(ui.ctx()) {
            paint_gpu(ui, rect, stops, time, self.grain);
        } else {
            paint_cpu(ui, rect, stops, time);
        }
        #[cfg(not(feature = "glass"))]
        paint_cpu(ui, rect, stops, time);
        if time != 0.0 {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f32(1.0 / DRIFT_FPS));
        }
    }
}

/// The Mesh drawn on the GPU, with its grain; glass sees it without the grain.
#[cfg(feature = "glass")]
fn paint_gpu(ui: &Ui, rect: Rect, stops: [[f32; 3]; 4], time: f32, grain: Grain) {
    use std::sync::{Arc, Mutex};

    use super::beneath::{Registered, register};
    use super::gpu::{MATERIAL_FLOATS, MaterialCallback, MaterialState};

    let ppp = ui.ctx().pixels_per_point();
    let mut data = [0.0_f32; MATERIAL_FLOATS];
    data[..4].copy_from_slice(&[
        rect.left() * ppp,
        rect.top() * ppp,
        rect.width() * ppp,
        rect.height() * ppp,
    ]);
    for (i, stop) in stops.iter().enumerate() {
        data[4 + i * 4..4 + i * 4 + 3].copy_from_slice(stop);
    }
    data[20] = time;
    data[21] = grain.amount();
    let state = Arc::new(Mutex::new(MaterialState {
        data,
        uniform: None,
    }));
    let painted = egui_wgpu::Callback::new_paint_callback(rect, MaterialCallback(state.clone()));
    let callback = painted.callback.clone();
    ui.painter().add(Shape::Callback(painted));
    register(ui.ctx(), Registered::Material { callback, state });
}

/// The Mesh drawn as a grid of coloured triangles (no grain: that needs the GPU).
fn paint_cpu(ui: &Ui, rect: Rect, stops: [[f32; 3]; 4], time: f32) {
    let (cols, rows) = GRID;
    let aspect = rect.width() / rect.height();
    let mut mesh = Mesh::default();
    for r in 0..=rows {
        for c in 0..=cols {
            let uv = vec2(c as f32 / cols as f32, r as f32 / rows as f32);
            let at = pos2(
                rect.left() + uv.x * rect.width(),
                rect.top() + uv.y * rect.height(),
            );
            mesh.colored_vertex(at, colour_of(mesh_colour(stops, uv, aspect, time)));
        }
    }
    let w = (cols + 1) as u32;
    for r in 0..rows as u32 {
        for c in 0..cols as u32 {
            let i = r * w + c;
            mesh.add_triangle(i, i + 1, i + w);
            mesh.add_triangle(i + 1, i + w + 1, i + w);
        }
    }
    ui.painter().with_clip_rect(rect).add(Shape::mesh(mesh));
}

/// Where each of the four colours lives at `time` (0 to 1 across and down); the shader's own.
pub(crate) fn mesh_places(time: f32) -> [Vec2; 4] {
    let t = time;
    [
        vec2(
            0.50 + 0.30 * (t * 0.11).sin(),
            1.02 + 0.06 * (t * 0.17).cos(),
        ),
        vec2(
            0.92 + 0.10 * (t * 0.19).cos(),
            0.20 + 0.12 * (t * 0.23).sin(),
        ),
        vec2(
            0.12 + 0.14 * (t * 0.15).cos(),
            0.34 + 0.12 * (t * 0.20).sin(),
        ),
        vec2(
            0.70 + 0.16 * (t * 0.13).sin(),
            0.66 + 0.10 * (t * 0.25).cos(),
        ),
    ]
}

/// The Mesh at `uv` (0 to 1 across and down) of a rect `aspect` wide for each point high, in
/// OKLab: each colour pulls on what is near it (`glass.wgsl`, `gradient`, kind 0).
pub(crate) fn mesh_colour(stops: [[f32; 3]; 4], uv: Vec2, aspect: f32, time: f32) -> [f32; 3] {
    let mut acc = [0.0_f32; 3];
    let mut total = 0.0;
    for (stop, at) in stops.iter().zip(mesh_places(time)) {
        let d = (uv - at) * vec2(aspect, 1.0);
        let w = 1.0 / (d.dot(d) + 0.015).powf(1.7);
        for k in 0..3 {
            acc[k] += stop[k] * w;
        }
        total += w;
    }
    acc.map(|v| v / total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    #[test]
    fn mesh_matches_the_shader_at_its_four_places() {
        let stops = Scheme::BLUE.stops(true);
        for (i, at) in mesh_places(0.0).into_iter().enumerate() {
            let uv = vec2(at.x.clamp(0.0, 1.0), at.y.clamp(0.0, 1.0));
            let c = mesh_colour(stops, uv, 1.0, 0.0);
            let nearest = (0..4)
                .min_by(|&a, &b| distance(c, stops[a]).total_cmp(&distance(c, stops[b])))
                .unwrap();
            assert_eq!(nearest, i, "at the place of colour {i}");
        }
    }

    #[test]
    fn all_twelve_materials() {
        assert_eq!(Material::ALL.len(), 12);
        for ((a, _), (b, _)) in Material::ALL.iter().zip(Scheme::ALL.iter()) {
            assert_eq!(a, b);
        }
    }

    fn repaint_delay(material: Material) -> Duration {
        let ctx = egui::Context::default();
        let mut delay = Duration::MAX;
        for frame in 0..3 {
            let input = egui::RawInput {
                time: Some(1.0 + frame as f64 / 60.0),
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 200.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                crate::install(ui.ctx(), crate::theme::Theme::default());
                material.paint(ui, ui.max_rect());
            });
            out.textures_delta.clear();
            delay = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        }
        delay
    }

    #[test]
    fn still_requests_no_repaint() {
        assert_eq!(
            repaint_delay(Material::mesh(Scheme::BLUE).still()),
            Duration::MAX
        );
    }

    #[test]
    fn moving_requests_a_slow_repaint() {
        let d = repaint_delay(Material::mesh(Scheme::BLUE));
        assert!(
            Duration::from_millis(20) < d && d <= Duration::from_secs_f32(1.0 / 30.0),
            "{d:?}"
        );
    }
}
