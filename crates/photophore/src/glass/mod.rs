//! Materials and glass (phase 5, `docs/superpowers/specs/2026-12-08-phase-5-materials-design.md`).
//!
//! A `Material` is a living background for a page: the Mesh gradient of a colour set, with a
//! fine grain. Glass is a finish of floating surfaces (`Finish::Glass`): a lens drawn on the GPU
//! over what is really beneath it. Call `install` once, when the app starts; without it (or
//! without the `glass` feature, or without wgpu) both fall back to looks drawn on the CPU.

#[cfg(feature = "glass")]
mod beneath;
#[cfg(feature = "glass")]
mod gpu;
mod lens;
mod material;
#[cfg(feature = "glass")]
mod pane;
mod tab_bar;

pub use lens::Lens;
pub use material::{Grain, Material};
#[cfg(feature = "glass")]
pub(crate) use pane::paint_pane;
#[cfg(feature = "glass")]
pub use pane::{GlassLook, pane, pane_ex};
pub use tab_bar::{TAB_BAR_HEIGHT, TabBar, marker_of};

use egui::{Context, Id};

fn installed_id() -> Id {
    Id::unique("photophore-glass-installed")
}

/// Whether glass can be drawn: `install` was called with a wgpu renderer.
pub fn installed(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(installed_id()))
        .unwrap_or(false)
}

/// Lets the kit draw glass and materials on the GPU. Call it once, when the app starts (with
/// eframe: `photophore::glass::install(&cc.egui_ctx, cc.wgpu_render_state.as_ref().unwrap())`),
/// before the first frame, so glass sees every texture.
#[cfg(feature = "glass")]
pub fn install(ctx: &Context, state: &egui_wgpu::RenderState) {
    install_msaa(ctx, state, 1);
}

/// As `install`, for an app whose window draws with MSAA (eframe's
/// `NativeOptions::multisampling`): give the same number of samples.
#[cfg(feature = "glass")]
pub fn install_msaa(ctx: &Context, state: &egui_wgpu::RenderState, samples: u32) {
    // Its renderer is the mark (the context's memory may be cleared by the app).
    if state
        .renderer
        .read()
        .callback_resources
        .get::<gpu::Gpu>()
        .is_some()
    {
        ctx.data_mut(|d| d.insert_temp(installed_id(), true));
        return;
    }
    let gpu = gpu::Gpu::new(&state.device, state.target_format, samples);
    state.renderer.write().callback_resources.insert(gpu);
    ctx.add_plugin(beneath::GlassPlugin {
        state: state.clone(),
    });
    ctx.data_mut(|d| d.insert_temp(installed_id(), true));
}

/// Lets glass see a texture the app drew with wgpu itself and registered with egui-wgpu's
/// `register_native_texture` (textures loaded through egui are seen without this).
#[cfg(feature = "glass")]
pub fn share(
    state: &egui_wgpu::RenderState,
    id: egui::TextureId,
    view: &egui_wgpu::wgpu::TextureView,
) {
    beneath::share(state, id, view);
}

/// How many backdrops the last frame with glass drew, and how large they are (for tests).
#[doc(hidden)]
#[cfg(feature = "glass")]
pub fn stats(state: &egui_wgpu::RenderState) -> (usize, Option<[u32; 2]>) {
    let renderer = state.renderer.read();
    renderer
        .callback_resources
        .get::<gpu::Gpu>()
        .map_or((0, None), |g| (g.drawn, g.backdrop_size()))
}

/// Draws the glass pipelines into a pass of `samples` (for tests).
#[doc(hidden)]
#[cfg(feature = "glass")]
pub fn draw_test_pass(state: &egui_wgpu::RenderState, samples: u32) {
    gpu::draw_test_pass(state, samples);
}
