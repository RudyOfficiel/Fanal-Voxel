//! Rendu du launcher : une seule passe d'interface wgpu, avec le même shader que FANAL.
//! Le même code sert à la fenêtre et aux captures hors écran (`--capture`).
use crate::ui::{Atlas, ATLAS, UV};
use bytemuck::{Pod, Zeroable};
use std::path::Path;
use std::sync::Arc;
use wgpu::util::DeviceExt;

const FORMAT_ATLAS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Unite {
    size: [f32; 4],
}

struct HorsEcran {
    _tex: wgpu::Texture,
    vue: wgpu::TextureView,
}

pub struct Gfx {
    dev: wgpu::Device,
    queue: wgpu::Queue,
    surface: Option<wgpu::Surface<'static>>,
    config: Option<wgpu::SurfaceConfiguration>,
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    _atlas: wgpu::Texture,
    ubo: wgpu::Buffer,
    size: (u32, u32),
    hors: Option<HorsEcran>,
}

impl Gfx {
    pub fn instance() -> wgpu::Instance {
        let backends = match std::env::var("FANAL_API").as_deref() {
            Ok("dx12" | "logiciel") => wgpu::Backends::DX12,
            _ => wgpu::Backends::PRIMARY,
        };
        wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends,
            ..Default::default()
        })
    }

    /// Ouvre le rendu sur une vraie fenêtre.
    pub fn avec_fenetre(
        inst: &wgpu::Instance,
        window: Arc<winit::window::Window>,
        atlas: &Atlas,
    ) -> Result<Gfx, String> {
        let surface = inst
            .create_surface(window.clone())
            .map_err(|e| format!("surface impossible : {e}"))?;
        let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: std::env::var("FANAL_API").is_ok_and(|v| v == "logiciel"),
        }))
        .ok_or("aucune carte graphique compatible Vulkan ou DirectX 12")?;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let (dev, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("fanal-launcher"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        ))
        .map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let (w, h) = (size.width.max(1), size.height.max(1));
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: w,
            height: h,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&dev, &config);
        Ok(Self::construire(
            dev,
            queue,
            Some(surface),
            Some(config),
            format,
            (w, h),
            atlas,
        ))
    }

    /// Rendu sans fenêtre, pour produire une capture PNG avec le même dessin.
    pub fn sans_fenetre(
        inst: &wgpu::Instance,
        w: u32,
        h: u32,
        atlas: &Atlas,
    ) -> Result<Gfx, String> {
        let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: std::env::var("FANAL_API").is_ok_and(|v| v == "logiciel"),
        }))
        .ok_or("aucune carte graphique compatible Vulkan ou DirectX 12")?;
        let (dev, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("fanal-launcher-capture"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        ))
        .map_err(|e| e.to_string())?;
        let format = FORMAT_ATLAS;
        let mut g = Self::construire(dev, queue, None, None, format, (w.max(1), h.max(1)), atlas);
        let tex = g.dev.create_texture(&wgpu::TextureDescriptor {
            label: Some("capture"),
            size: wgpu::Extent3d {
                width: g.size.0,
                height: g.size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let vue = tex.create_view(&Default::default());
        g.hors = Some(HorsEcran { _tex: tex, vue });
        Ok(g)
    }

    fn construire(
        dev: wgpu::Device,
        queue: wgpu::Queue,
        surface: Option<wgpu::Surface<'static>>,
        config: Option<wgpu::SurfaceConfiguration>,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        atlas: &Atlas,
    ) -> Gfx {
        let shader = dev.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ui.wgsl").into()),
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let atlas_tex = dev.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("atlas"),
                size: wgpu::Extent3d {
                    width: ATLAS,
                    height: ATLAS,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT_ATLAS,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &atlas.px,
        );
        let vue_atlas = atlas_tex.create_view(&Default::default());
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor::default());
        let ubo = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("unite"),
            size: std::mem::size_of::<Unite>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ubo.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&vue_atlas),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui"),
            bind_group_layouts: &[&bgl],
            push_constant_ranges: &[],
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
        let vb = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<UV>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attrs,
        };
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[vb],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        Gfx {
            dev,
            queue,
            surface,
            config,
            pipeline,
            bind,
            _atlas: atlas_tex,
            ubo,
            size,
            hors: None,
        }
    }

    pub fn taille(&self) -> (u32, u32) {
        self.size
    }

    pub fn redimensionner(&mut self, w: u32, h: u32) {
        let (w, h) = (w.max(1), h.max(1));
        if (w, h) == self.size {
            return;
        }
        self.size = (w, h);
        if let (Some(surface), Some(config)) = (&self.surface, &mut self.config) {
            config.width = w;
            config.height = h;
            surface.configure(&self.dev, config);
        }
    }

    fn enregistrer(&mut self, verts: &[UV], vue: &wgpu::TextureView) {
        let un: Unite = Unite {
            size: [self.size.0 as f32, self.size.1 as f32, 0.0, 0.0],
        };
        self.queue
            .write_buffer(&self.ubo, 0, bytemuck::bytes_of(&un));
        let vbuf = (!verts.is_empty()).then(|| {
            self.dev
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("ui-sommets"),
                    contents: bytemuck::cast_slice(verts),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let mut enc = self
            .dev
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("launcher"),
            });
        {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: vue,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.008,
                            g: 0.015,
                            b: 0.035,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if let Some(vb) = &vbuf {
                p.set_pipeline(&self.pipeline);
                p.set_bind_group(0, &self.bind, &[]);
                p.set_vertex_buffer(0, vb.slice(..));
                p.draw(0..verts.len() as u32, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
    }

    /// Dessine une image dans la fenêtre.
    pub fn rendre(&mut self, verts: &[UV]) -> Result<(), String> {
        if let Some(surface) = &self.surface {
            let frame = surface
                .get_current_texture()
                .map_err(|e| format!("image impossible : {e}"))?;
            let vue = frame
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            self.enregistrer(verts, &vue);
            frame.present();
        } else if let Some(hors) = &self.hors {
            let vue = hors.vue.clone();
            self.enregistrer(verts, &vue);
        }
        Ok(())
    }

    /// Rend hors écran puis écrit un PNG (mode `--capture`).
    pub fn capturer(&mut self, verts: &[UV], chemin: &Path) -> Result<(), String> {
        let vue = match &self.hors {
            Some(h) => h.vue.clone(),
            None => return Err("capture réservée au rendu sans fenêtre".into()),
        };
        self.enregistrer(verts, &vue);
        let Some(hors) = &self.hors else {
            return Err("capture réservée au rendu sans fenêtre".into());
        };
        let (w, h) = self.size;
        let bpr = (w * 4).div_ceil(256) * 256;
        let buf = self.dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lecture-capture"),
            size: (bpr * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self
            .dev
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("capture"),
            });
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &hors._tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bpr),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.dev.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|e| format!("lecture impossible : {e}"))?
            .map_err(|e| format!("lecture impossible : {e}"))?;
        let data = slice.get_mapped_range();
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let ligne = &data[(y * bpr) as usize..(y * bpr + w * 4) as usize];
            rgba.extend_from_slice(ligne);
        }
        drop(data);
        buf.unmap();
        if let Some(p) = chemin.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let fichier = std::fs::File::create(chemin).map_err(|e| format!("PNG impossible : {e}"))?;
        let mut enc = png::Encoder::new(std::io::BufWriter::new(fichier), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc
            .write_header()
            .map_err(|e| format!("PNG impossible : {e}"))?;
        writer
            .write_image_data(&rgba)
            .map_err(|e| format!("PNG impossible : {e}"))?;
        Ok(())
    }
}
