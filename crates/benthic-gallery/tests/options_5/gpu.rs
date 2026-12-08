//! Glass for the phase 5 option boards: the demo's GPU pass (`../squircle-ui/src/bin/glass/`),
//! fed either its own gradient or a picture of a page drawn by the kit a moment before.
//!
//! Before egui's pass the backdrop goes into a texture and is blurred into another; inside the
//! pass it is shown, and each pane of glass is drawn from those two textures.

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};

/// Panes of glass that can be on a board at once.
pub const MAX_PANES: usize = 96;
const OFFSCREEN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn bytes(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

struct Targets {
    size: [u32; 2],
    sharp_texture: wgpu::Texture,
    sharp: wgpu::TextureView,
    a: wgpu::TextureView,
    b: wgpu::TextureView,
    /// The backdrop lightly blurred: what the glass's rim and a clear pane bend.
    light: wgpu::TextureView,
    /// Blurred halfway: the body of regular glass.
    mid: wgpu::TextureView,
    views: wgpu::BindGroup,
    blurs: [wgpu::BindGroup; 8],
}

pub struct Gpu {
    globals: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    backdrop: wgpu::RenderPipeline,
    blur: wgpu::RenderPipeline,
    show: wgpu::RenderPipeline,
    pane: wgpu::RenderPipeline,
    views_layout: wgpu::BindGroupLayout,
    blur_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    panes: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    targets: Option<Targets>,
}

fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            multisampled: false,
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
        },
        count: None,
    }
}

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

fn uniform_buffer(device: &wgpu::Device, label: &str, floats: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (floats * 4) as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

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
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn offscreen_pass<'e>(
    encoder: &'e mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("glass offscreen"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

impl Gpu {
    pub fn new(device: &wgpu::Device, window_format: wgpu::TextureFormat) -> Self {
        let glass = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glass"),
            source: wgpu::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
        });
        let blur_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glass blur"),
            source: wgpu::ShaderSource::Wgsl(include_str!("blur.wgsl").into()),
        });
        let layout = |label: &str, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let globals_layout = layout("glass globals", &[uniform_entry(0)]);
        let views_layout = layout(
            "glass views",
            &[
                texture_entry(0),
                texture_entry(1),
                sampler_entry(2),
                texture_entry(3),
                texture_entry(4),
            ],
        );
        let pane_layout = layout("glass pane", &[uniform_entry(0)]);
        let blur_layout = layout(
            "glass blur",
            &[texture_entry(0), sampler_entry(1), uniform_entry(2)],
        );
        let globals = uniform_buffer(device, "glass globals", 28);
        let globals_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glass globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let panes = (0..MAX_PANES)
            .map(|_| {
                let buffer = uniform_buffer(device, "glass pane", PANE_FLOATS);
                let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("glass pane"),
                    layout: &pane_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    }],
                });
                (buffer, group)
            })
            .collect();
        // Colours are premultiplied, as egui's are.
        let over = wgpu::BlendState {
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
        let (g, v, p) = (
            Some(&globals_layout),
            Some(&views_layout),
            Some(&pane_layout),
        );
        Self {
            backdrop: pipeline(
                device,
                "glass backdrop",
                &glass,
                "vs_full",
                "fs_backdrop",
                &[g],
                OFFSCREEN,
                None,
            ),
            blur: pipeline(
                device,
                "glass blur",
                &blur_module,
                "vs_full",
                "fs_blur",
                &[Some(&blur_layout)],
                OFFSCREEN,
                None,
            ),
            show: pipeline(
                device,
                "glass show",
                &glass,
                "vs_full",
                "fs_show",
                &[g, v],
                window_format,
                None,
            ),
            pane: pipeline(
                device,
                "glass pane",
                &glass,
                "vs_pane",
                "fs_pane",
                &[g, v, p],
                window_format,
                Some(over),
            ),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("glass"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            globals,
            globals_group,
            views_layout,
            blur_layout,
            panes,
            targets: None,
        }
    }

    fn fit(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2]) {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let texture = |label: &str, w: u32, h: u32| {
            device.create_texture(&wgpu::TextureDescriptor {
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
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let (qw, qh) = ((size[0] / 4).max(1), (size[1] / 4).max(1));
        let sharp_texture = texture("glass sharp", size[0], size[1]);
        let sharp = sharp_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let a =
            texture("glass blur a", qw, qh).create_view(&wgpu::TextureViewDescriptor::default());
        let b =
            texture("glass blur b", qw, qh).create_view(&wgpu::TextureViewDescriptor::default());
        let light = texture("glass blur light", qw, qh)
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mid =
            texture("glass blur mid", qw, qh).create_view(&wgpu::TextureViewDescriptor::default());
        let views = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glass views"),
            layout: &self.views_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&sharp),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&b),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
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
        let blur = |from: &wgpu::TextureView, step: [f32; 2]| {
            let buffer = uniform_buffer(device, "glass blur", 4);
            queue.write_buffer(&buffer, 0, &bytes(&[step[0], step[1], tx, ty]));
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("glass blur"),
                layout: &self.blur_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(from),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: buffer.as_entire_binding(),
                    },
                ],
            })
        };
        // Four times across and down, each wider: frost that hides the edges of what is behind.
        // The first two make `light`, the next two `mid`; the rest go on from it into `b`.
        let blurs = [
            blur(&sharp, [tx, 0.0]),
            blur(&a, [0.0, ty]),
            blur(&light, [2.2 * tx, 0.0]),
            blur(&a, [0.0, 2.2 * ty]),
            blur(&mid, [4.5 * tx, 0.0]),
            blur(&a, [0.0, 4.5 * ty]),
            blur(&b, [8.0 * tx, 0.0]),
            blur(&a, [0.0, 8.0 * ty]),
        ];
        self.targets = Some(Targets {
            size,
            sharp_texture,
            sharp,
            a,
            b,
            light,
            mid,
            views,
            blurs,
        });
    }
}

/// What the glass sees.
#[derive(Clone)]
pub enum Source {
    /// The gradient of `glass.wgsl`.
    Gradient,
    /// A picture of a page (RGBA bytes, `size` pixels), as many pixels as the screen.
    Picture {
        pixels: std::sync::Arc<Vec<u8>>,
        size: [u32; 2],
    },
}

/// The backdrop: drawn (or copied) and blurred before egui's pass, shown inside it.
pub struct Backdrop {
    pub source: Source,
    /// `Globals` in the shader; the first three are filled in here.
    pub globals: [f32; 28],
}

impl egui_wgpu::CallbackTrait for Backdrop {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(gpu) = resources.get_mut::<Gpu>() else {
            return Vec::new();
        };
        gpu.fit(device, queue, screen.size_in_pixels);
        let mut globals = self.globals;
        globals[0] = screen.size_in_pixels[0] as f32;
        globals[1] = screen.size_in_pixels[1] as f32;
        globals[2] = screen.pixels_per_point;
        queue.write_buffer(&gpu.globals, 0, &bytes(&globals));
        let Some(t) = gpu.targets.as_ref() else {
            return Vec::new();
        };
        match &self.source {
            Source::Gradient => {
                let mut pass = offscreen_pass(encoder, &t.sharp);
                pass.set_pipeline(&gpu.backdrop);
                pass.set_bind_group(0, &gpu.globals_group, &[]);
                pass.draw(0..3, 0..1);
            }
            Source::Picture { pixels, size } => {
                let (w, h) = (size[0].min(t.size[0]), size[1].min(t.size[1]));
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &t.sharp_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * size[0]),
                        rows_per_image: Some(size[1]),
                    },
                    wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        for (i, to) in [&t.a, &t.light, &t.a, &t.mid, &t.a, &t.b, &t.a, &t.b]
            .into_iter()
            .enumerate()
        {
            let mut pass = offscreen_pass(encoder, to);
            pass.set_pipeline(&gpu.blur);
            pass.set_bind_group(0, &t.blurs[i], &[]);
            pass.draw(0..3, 0..1);
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(gpu) = resources.get::<Gpu>() else {
            return;
        };
        let Some(t) = gpu.targets.as_ref() else {
            return;
        };
        pass.set_pipeline(&gpu.show);
        pass.set_bind_group(0, &gpu.globals_group, &[]);
        pass.set_bind_group(1, &t.views, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Floats in a pane's uniform: see `Pane` in `glass.wgsl`.
pub const PANE_FLOATS: usize = 32;

/// One pane of glass.
pub struct Pane {
    pub index: usize,
    pub data: [f32; PANE_FLOATS],
}

impl egui_wgpu::CallbackTrait for Pane {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(gpu) = resources.get::<Gpu>()
            && let Some((buffer, _)) = gpu.panes.get(self.index)
        {
            queue.write_buffer(buffer, 0, &bytes(&self.data));
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(gpu) = resources.get::<Gpu>() else {
            return;
        };
        let (Some(t), Some((_, group))) = (gpu.targets.as_ref(), gpu.panes.get(self.index)) else {
            return;
        };
        pass.set_pipeline(&gpu.pane);
        pass.set_bind_group(0, &gpu.globals_group, &[]);
        pass.set_bind_group(1, &t.views, &[]);
        pass.set_bind_group(2, group, &[]);
        pass.draw(0..6, 0..1);
    }
}
