//! egui-wgpu currently targets wgpu 30. Submit egui's tessellated, font-atlas
//! meshes directly to the harbor's wgpu 31 surface in one additional pass.
use egui::epaint::{ImageData, ImageDelta, Primitive, Vertex};
use wgpu::{Device, Queue};

pub struct Overlay {
    pipeline: wgpu::RenderPipeline,
    atlas: Option<(wgpu::Texture, wgpu::BindGroup)>,
    geometry: Option<wgpu::Buffer>,
    vertices: Vec<Vertex>,
    trace: bool,
}

impl Overlay {
    pub fn new(device: &Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("controls.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Planner controls"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Unorm8x4],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(if format.has_srgb_suffix() {
                    "linear"
                } else {
                    "srgb"
                }),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            atlas: None,
            geometry: None,
            vertices: vec![],
            trace: std::env::var_os("EBBSTREET_EGUI_TRACE").is_some(),
        }
    }

    fn upload(&mut self, device: &Device, queue: &Queue, delta: &ImageDelta) {
        let ImageData::Color(image) = &delta.image;
        let [width, height] = image.resolution().map(|v| v as u32);
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        if delta.pos.is_none() {
            let atlas = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("egui font atlas"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("egui atlas bindings"),
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(
                            &atlas.create_view(&Default::default()),
                        ),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            });
            self.atlas = Some((atlas, group));
        }
        let [x, y] = delta.pos.unwrap_or_default().map(|v| v as u32);
        let (atlas, _) = self
            .atlas
            .as_ref()
            .expect("font atlas initialized before updates");
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                origin: wgpu::Origin3d { x, y, z: 0 },
                ..atlas.as_image_copy()
            },
            bytemuck::cast_slice(image.pixels()),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: None,
            },
            size,
        );
        if self.trace {
            eprintln!("egui atlas_bytes={}", 4 * width * height);
        }
    }

    pub fn draw(
        &mut self,
        device: &Device,
        queue: &Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        ctx: &egui::Context,
        mut frame: egui::FullOutput,
    ) {
        for (id, changes) in frame.textures_delta.set.drain() {
            assert_eq!(
                id,
                egui::TextureId::default(),
                "only the egui atlas is used"
            );
            for change in changes {
                self.upload(device, queue, &change);
            }
        }
        frame.textures_delta.clear();
        let scale = frame.pixels_per_point;
        let width = target.texture().width() as f32;
        let height = target.texture().height() as f32;
        self.vertices.clear();
        let mut draws = Vec::new();
        for job in ctx.tessellate(frame.shapes, scale) {
            let Primitive::Mesh(mesh) = job.primitive else {
                continue;
            };
            assert_eq!(mesh.texture_id, egui::TextureId::default());
            let clip = job.clip_rect;
            let [x0, x1] =
                [clip.min.x, clip.max.x].map(|x| (x * scale).round().clamp(0., width) as u32);
            let [y0, y1] =
                [clip.min.y, clip.max.y].map(|y| (y * scale).round().clamp(0., height) as u32);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let start = self.vertices.len() as u32;
            self.vertices.extend(mesh.indices.iter().map(|&i| {
                let mut v = mesh.vertices[i as usize];
                v.pos.x = 2. * scale * v.pos.x / width - 1.;
                v.pos.y = 1. - 2. * scale * v.pos.y / height;
                v
            }));
            draws.push((x0, y0, x1 - x0, y1 - y0, start..self.vertices.len() as u32));
        }
        let bytes = bytemuck::cast_slice(&self.vertices);
        if bytes.is_empty() {
            return;
        }
        let n = bytes.len() as u64;
        if self.geometry.as_ref().is_none_or(|b| b.size() < n) {
            self.geometry = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Planner vertices"),
                size: n.next_power_of_two(),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            }));
        }
        let buffer = self.geometry.as_ref().unwrap();
        queue.write_buffer(buffer, 0, bytes);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Planner overlay"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, buffer.slice(..n));
        pass.set_bind_group(0, &self.atlas.as_ref().unwrap().1, &[]);
        if self.trace {
            eprintln!(
                "egui vertex_bytes={n} draw_calls={} surface={width}x{height}",
                draws.len()
            );
        }
        for (x, y, w, h, vertices) in draws {
            pass.set_scissor_rect(x, y, w, h);
            pass.draw(vertices, 0..1);
        }
    }
}
