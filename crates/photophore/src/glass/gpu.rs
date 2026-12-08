//! The GPU side of materials and glass.
//!
//! egui draws a frame in one pass. Glass needs what was drawn beneath it in that same frame,
//! so before the pass a second egui renderer of our own (`Gpu::beneath`) draws, for each pane,
//! the shapes that come before it into a backdrop, which is then blurred to three levels. In
//! the pass each pane is drawn from its backdrop. `beneath.rs` finds the panes and their shapes.

use std::sync::{Arc, Mutex};

use egui::epaint::ClippedPrimitive;
use egui::{Color32, PaintCallbackInfo};
use egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor, wgpu};

/// What a backdrop is drawn into.
pub(crate) const OFFSCREEN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Backdrops a frame can have; later panes use the last one.
pub(crate) const MAX_BACKDROPS: usize = 8;
/// Floats in a pane's uniform (`Pane` in `pane.wgsl`).
pub(crate) const PANE_FLOATS: usize = 40;
/// Floats in a material's uniform (`Material` in `material.wgsl`).
pub(crate) const MATERIAL_FLOATS: usize = 24;

pub(crate) fn bytes(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// The two pipelines drawn into one kind of target.
struct ForTarget {
    material: wgpu::RenderPipeline,
    pane: wgpu::RenderPipeline,
}

/// Everything that does not change after `install`.
pub(crate) struct Pipelines {
    screen: ForTarget,
    offscreen: ForTarget,
    blur: wgpu::RenderPipeline,
    uniform_layout: wgpu::BindGroupLayout,
    views_layout: wgpu::BindGroupLayout,
    blur_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

/// Put in our own renderer's resources: our callbacks drawn there use the offscreen pipelines.
pub(crate) struct Offscreen(Arc<Pipelines>);

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

fn uniform() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn texture() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        multisampled: false,
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
    }
}

fn sampler() -> wgpu::BindingType {
    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
}

/// Colours are premultiplied, as egui's are.
const OVER: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::OneMinusDstAlpha,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

#[allow(clippy::too_many_arguments)]
fn pipeline(
    device: &wgpu::Device,
    label: &str,
    module: &wgpu::ShaderModule,
    vertex: &str,
    fragment: &str,
    layouts: &[Option<&wgpu::BindGroupLayout>],
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
    samples: u32,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: layouts,
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(vertex),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(fragment),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: samples.max(1),
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

impl Pipelines {
    /// `samples`: the main pass's MSAA (egui-wgpu's `msaa_samples`); backdrops have one.
    fn new(device: &wgpu::Device, window: wgpu::TextureFormat, samples: u32) -> Pipelines {
        let module = |label: &str, source: String| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        };
        let common = include_str!("common.wgsl");
        let material = module(
            "photophore material",
            format!("{common}{}", include_str!("material.wgsl")),
        );
        let pane = module(
            "photophore glass",
            format!("{common}{}", include_str!("pane.wgsl")),
        );
        let blur = module("photophore blur", include_str!("blur.wgsl").to_owned());
        let layout = |label: &str, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let uniform_layout = layout("photophore glass uniform", &[entry(0, uniform())]);
        let views_layout = layout(
            "photophore glass views",
            &[
                entry(0, texture()),
                entry(1, texture()),
                entry(2, sampler()),
                entry(3, texture()),
                entry(4, texture()),
            ],
        );
        let blur_layout = layout(
            "photophore glass blur",
            &[
                entry(0, texture()),
                entry(1, sampler()),
                entry(2, uniform()),
            ],
        );
        let (u, v) = (Some(&uniform_layout), Some(&views_layout));
        let for_target = |format, material_fragment, samples| ForTarget {
            material: pipeline(
                device,
                "photophore material",
                &material,
                "vs_full",
                material_fragment,
                &[u],
                format,
                None,
                samples,
            ),
            pane: pipeline(
                device,
                "photophore glass",
                &pane,
                "vs_pane",
                "fs_pane",
                &[u, v],
                format,
                Some(OVER),
                samples,
            ),
        };
        Pipelines {
            screen: for_target(window, "fs_material", samples),
            offscreen: for_target(OFFSCREEN, "fs_material_clean", 1),
            blur: pipeline(
                device,
                "photophore glass blur",
                &blur,
                "vs_full",
                "fs_blur",
                &[Some(&blur_layout)],
                OFFSCREEN,
                None,
                1,
            ),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("photophore glass"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                ..Default::default()
            }),
            uniform_layout,
            views_layout,
            blur_layout,
        }
    }

    fn uniform(&self, device: &wgpu::Device, data: &[f32]) -> (wgpu::Buffer, wgpu::BindGroup) {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("photophore glass uniform"),
            size: (data.len() * 4) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("photophore glass uniform"),
            layout: &self.uniform_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        (buffer, group)
    }
}

/// A backdrop: what is beneath a pane, sharp and blurred to three levels.
struct Backdrop {
    size: [u32; 2],
    sharp: wgpu::TextureView,
    views: wgpu::BindGroup,
    /// The eight passes of the blur, and where each one goes.
    blurs: [(wgpu::BindGroup, wgpu::TextureView); 8],
}

impl Backdrop {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, p: &Pipelines, size: [u32; 2]) -> Backdrop {
        let view = |label: &str, w: u32, h: u32| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: w.max(1),
                        height: h.max(1),
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: OFFSCREEN,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let (qw, qh) = ((size[0] / 4).max(1), (size[1] / 4).max(1));
        let sharp = view("photophore glass sharp", size[0], size[1]);
        let a = view("photophore glass scratch", qw, qh);
        let light = view("photophore glass light", qw, qh);
        let mid = view("photophore glass mid", qw, qh);
        let deep = view("photophore glass deep", qw, qh);
        let views = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("photophore glass views"),
            layout: &p.views_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&sharp),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&deep),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&p.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&light),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&mid),
                },
            ],
        });
        let (tx, ty) = (1.0 / qw as f32, 1.0 / qh as f32);
        let blur = |from: &wgpu::TextureView, step: [f32; 2], to: &wgpu::TextureView| {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("photophore glass blur"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&buffer, 0, &bytes(&[step[0], step[1], tx, ty]));
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("photophore glass blur"),
                layout: &p.blur_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(from),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&p.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: buffer.as_entire_binding(),
                    },
                ],
            });
            (group, to.clone())
        };
        // Across and down four times, each wider: light (about 4 points), mid (about 10),
        // deep (about 38), as on the boards.
        let blurs = [
            blur(&sharp, [tx, 0.0], &a),
            blur(&a, [0.0, ty], &light),
            blur(&light, [2.2 * tx, 0.0], &a),
            blur(&a, [0.0, 2.2 * ty], &mid),
            blur(&mid, [4.5 * tx, 0.0], &a),
            blur(&a, [0.0, 4.5 * ty], &deep),
            blur(&deep, [8.0 * tx, 0.0], &a),
            blur(&a, [0.0, 8.0 * ty], &deep),
        ];
        Backdrop {
            size,
            sharp,
            views,
            blurs,
        }
    }
}

/// What the glass plugin found in a frame, waiting to be drawn before the frame's pass.
pub(crate) struct Frame {
    /// The viewport it is drawn in (each keeps its own backdrops).
    pub viewport: egui::ViewportId,
    /// The shapes before the last pane, made into triangles (the app's own callbacks left out).
    pub primitives: Vec<ClippedPrimitive>,
    /// For each backdrop, how many of `primitives` are beneath it.
    pub backdrops: Vec<usize>,
    /// What lies under everything.
    pub clear: Color32,
    /// The panes and the backdrop each one sees.
    pub panes: Vec<(Arc<Mutex<PaneState>>, usize)>,
}

/// The kit's glass, kept in egui-wgpu's callback resources.
pub(crate) struct Gpu {
    pub pipelines: Arc<Pipelines>,
    /// Our own renderer, which draws what is beneath glass.
    pub beneath: egui_wgpu::Renderer,
    /// Each viewport's backdrops: as many as its last frame with glass used.
    backdrops: std::collections::HashMap<egui::ViewportId, Vec<Backdrop>>,
    pub pending: Option<Frame>,
    screen: Option<([u32; 2], f32)>,
    /// Backdrops drawn in the last frame that had glass (for tests).
    pub drawn: usize,
}

impl Gpu {
    pub fn new(device: &wgpu::Device, window: wgpu::TextureFormat, samples: u32) -> Gpu {
        let pipelines = Arc::new(Pipelines::new(device, window, samples));
        let mut beneath =
            egui_wgpu::Renderer::new(device, OFFSCREEN, egui_wgpu::RendererOptions::PREDICTABLE);
        beneath
            .callback_resources
            .insert(Offscreen(pipelines.clone()));
        Gpu {
            pipelines,
            beneath,
            backdrops: Default::default(),
            pending: None,
            screen: None,
            drawn: 0,
        }
    }

    /// The size the backdrops have now (for tests).
    pub fn backdrop_size(&self) -> Option<[u32; 2]> {
        self.backdrops.values().flatten().next().map(|b| b.size)
    }

    /// Lets a viewport's backdrops go.
    pub fn release(&mut self, viewport: egui::ViewportId) {
        self.backdrops.remove(&viewport);
    }

    /// Draws the frame's backdrops: before egui's pass, from the first of our callbacks.
    fn draw_backdrops(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(frame) = self.pending.take() else {
            return Vec::new();
        };
        let Some((size, ppp)) = self.screen else {
            return Vec::new();
        };
        let wanted = frame.backdrops.len().min(MAX_BACKDROPS);
        let pipelines = self.pipelines.clone();
        let backdrops = self.backdrops.entry(frame.viewport).or_default();
        if backdrops.first().is_some_and(|b| b.size != size) {
            backdrops.clear();
        }
        // As many as this frame uses: more are made, the rest let go.
        backdrops.truncate(wanted);
        while backdrops.len() < wanted {
            backdrops.push(Backdrop::new(device, queue, &pipelines, size));
        }
        for (pane, k) in &frame.panes {
            if let Ok(mut pane) = pane.lock() {
                pane.views = backdrops.get(*k).map(|b| b.views.clone());
            }
        }
        let screen = ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: ppp,
        };
        let commands =
            self.beneath
                .update_buffers(device, queue, encoder, &frame.primitives, &screen);
        let clear = frame.clear.to_normalized_gamma_f32();
        let backdrops = &self.backdrops[&frame.viewport];
        for (k, &n) in frame.backdrops.iter().take(wanted).enumerate() {
            let backdrop = &backdrops[k];
            {
                let mut pass = encoder
                    .begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("photophore glass beneath"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &backdrop.sharp,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color {
                                    r: f64::from(clear[0]),
                                    g: f64::from(clear[1]),
                                    b: f64::from(clear[2]),
                                    a: 1.0,
                                }),
                                store: wgpu::StoreOp::Store,
                            },
                            depth_slice: None,
                        })],
                        ..Default::default()
                    })
                    .forget_lifetime();
                self.beneath.render(
                    &mut pass,
                    &frame.primitives[..n.min(frame.primitives.len())],
                    &screen,
                );
            }
            for (group, to) in &backdrop.blurs {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("photophore glass blur"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: to,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                        depth_slice: None,
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(&pipelines.blur);
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.drawn = wanted;
        commands
    }
}

/// The pipelines for whichever renderer is drawing: egui's (the screen) or ours (a backdrop).
fn pipelines_in(resources: &CallbackResources) -> Option<(&Pipelines, bool)> {
    if let Some(Offscreen(p)) = resources.get::<Offscreen>() {
        return Some((p, true));
    }
    resources.get::<Gpu>().map(|g| (&*g.pipelines, false))
}

/// Our callbacks' prepare and finish: only egui's own renderer (not ours) does the work.
fn in_our_renderer(resources: &CallbackResources) -> bool {
    resources.get::<Offscreen>().is_some()
}

/// A pane of glass as the GPU sees it.
pub(crate) struct PaneState {
    pub data: [f32; PANE_FLOATS],
    pub uniform: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    pub views: Option<wgpu::BindGroup>,
}

pub(crate) struct PaneCallback(pub Arc<Mutex<PaneState>>);

impl CallbackTrait for PaneCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if in_our_renderer(resources) {
            return Vec::new();
        }
        let Some(gpu) = resources.get_mut::<Gpu>() else {
            return Vec::new();
        };
        gpu.screen = Some((screen.size_in_pixels, screen.pixels_per_point));
        let Ok(mut pane) = self.0.lock() else {
            return Vec::new();
        };
        if pane.uniform.is_none() {
            pane.uniform = Some(gpu.pipelines.uniform(device, &pane.data));
        }
        if let Some((buffer, _)) = &pane.uniform {
            queue.write_buffer(buffer, 0, &bytes(&pane.data));
        }
        Vec::new()
    }

    fn finish_prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if in_our_renderer(resources) {
            return Vec::new();
        }
        match resources.get_mut::<Gpu>() {
            Some(gpu) => gpu.draw_backdrops(device, queue, encoder),
            None => Vec::new(),
        }
    }

    fn paint(
        &self,
        info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some((pipelines, offscreen)) = pipelines_in(resources) else {
            return;
        };
        // The whole screen, whatever rect egui gave the callback (it clamps a rect moved off
        // the screen): the pane is placed in pixels of the screen. The clip stays egui's.
        let [w, h] = info.screen_size_px;
        pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        let Ok(pane) = self.0.lock() else {
            return;
        };
        let (Some((_, uniform)), Some(views)) = (&pane.uniform, &pane.views) else {
            return;
        };
        let target = if offscreen {
            &pipelines.offscreen
        } else {
            &pipelines.screen
        };
        pass.set_pipeline(&target.pane);
        pass.set_bind_group(0, uniform, &[]);
        pass.set_bind_group(1, views, &[]);
        pass.draw(0..6, 0..1);
    }
}

/// A material as the GPU sees it.
pub(crate) struct MaterialState {
    pub data: [f32; MATERIAL_FLOATS],
    pub uniform: Option<(wgpu::Buffer, wgpu::BindGroup)>,
}

pub(crate) struct MaterialCallback(pub Arc<Mutex<MaterialState>>);

impl CallbackTrait for MaterialCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if in_our_renderer(resources) {
            return Vec::new();
        }
        let Some(gpu) = resources.get_mut::<Gpu>() else {
            return Vec::new();
        };
        gpu.screen = Some((screen.size_in_pixels, screen.pixels_per_point));
        let Ok(mut material) = self.0.lock() else {
            return Vec::new();
        };
        if material.uniform.is_none() {
            material.uniform = Some(gpu.pipelines.uniform(device, &material.data));
        }
        if let Some((buffer, _)) = &material.uniform {
            queue.write_buffer(buffer, 0, &bytes(&material.data));
        }
        Vec::new()
    }

    fn finish_prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if in_our_renderer(resources) {
            return Vec::new();
        }
        match resources.get_mut::<Gpu>() {
            Some(gpu) => gpu.draw_backdrops(device, queue, encoder),
            None => Vec::new(),
        }
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some((pipelines, offscreen)) = pipelines_in(resources) else {
            return;
        };
        let Ok(material) = self.0.lock() else {
            return;
        };
        let Some((_, uniform)) = &material.uniform else {
            return;
        };
        let target = if offscreen {
            &pipelines.offscreen
        } else {
            &pipelines.screen
        };
        pass.set_pipeline(&target.material);
        pass.set_bind_group(0, uniform, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Draws the screen pipelines into a target of `samples` (for tests: wgpu panics on a
/// pipeline whose sample count is not the pass's).
pub(crate) fn draw_test_pass(state: &egui_wgpu::RenderState, samples: u32) {
    let renderer = state.renderer.read();
    let Some(gpu) = renderer.callback_resources.get::<Gpu>() else {
        return;
    };
    let p = &gpu.pipelines;
    let target = state
        .device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("photophore glass test"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format: state.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = state
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("photophore glass test"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            ..Default::default()
        });
        pass.set_pipeline(&p.screen.pane);
        pass.set_pipeline(&p.screen.material);
    }
    state.queue.submit([encoder.finish()]);
}
