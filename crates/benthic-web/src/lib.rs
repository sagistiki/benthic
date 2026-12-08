//! Benthic's builder in the browser: the site's live part (decision 76). `start(canvas_id)`
//! runs the builder in a canvas; `preset_code()` is its current code, for the page's command.

use std::sync::Mutex;

use benthic_gallery::builder::Builder;
use eframe::egui;

/// The builder's code, as of the last frame.
static CODE: Mutex<String> = Mutex::new(String::new());

/// The app eframe runs: the builder, glass installed where the browser draws with WebGPU.
pub struct App {
    builder: Builder,
    glass_checked: bool,
}

impl App {
    pub fn new() -> App {
        App {
            builder: Builder::new(),
            glass_checked: false,
        }
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if !self.glass_checked {
            self.glass_checked = true;
            if let Some(state) = frame.wgpu_render_state() {
                // Glass needs WebGPU's shaders; on WebGL floating surfaces stay tinted cards.
                if state.adapter.get_info().backend == eframe::wgpu::Backend::BrowserWebGpu {
                    benthic::glass::install(ui.ctx(), state);
                }
            }
        }
        // Lay the builder out at its own size and scale it to the canvas, so a short window shows
        // the whole screen smaller instead of cards cut at their bottom.
        let zoom = ui.ctx().zoom_factor();
        let fit = benthic_gallery::builder::fit_zoom(ui.ctx().content_rect().size() * zoom);
        if (fit - zoom).abs() > 0.005 {
            ui.ctx().set_zoom_factor(fit);
        }
        let time = ui.input(|i| i.time);
        self.builder.ui(ui, time);
        if let Ok(mut code) = CODE.lock() {
            *code = self.builder.code();
        }
        ui.ctx().request_repaint();
    }
}

/// The builder's current code (`blue-night-soft-soft-snappy`, ...).
pub fn code() -> String {
    CODE.lock().map(|c| c.clone()).unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::*;

    /// Runs the builder in the canvas with this id.
    #[wasm_bindgen]
    pub fn start(canvas_id: &str) {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(canvas_id))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the builder's canvas");
        wasm_bindgen_futures::spawn_local(async move {
            let _ = eframe::WebRunner::new()
                .start(
                    canvas,
                    eframe::WebOptions::default(),
                    Box::new(|_| Ok(Box::new(super::App::new()))),
                )
                .await;
        });
    }

    /// The builder's current code, for the page's command bar.
    #[wasm_bindgen]
    pub fn preset_code() -> String {
        super::code()
    }
}
