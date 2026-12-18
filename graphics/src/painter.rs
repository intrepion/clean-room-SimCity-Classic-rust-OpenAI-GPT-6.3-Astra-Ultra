use super::{Mesh, mesh::Vertex};

/// Renders into a caller-provided color attachment. No surface or device ownership.
pub struct Painter {
    pipeline: wgpu::RenderPipeline,
    buffer: Option<wgpu::Buffer>,
}

impl Painter {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("chart.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Ebbstreet chart"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("transform"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Unorm8x4],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(if format.has_srgb_suffix() {
                    "linear"
                } else {
                    "encoded"
                }),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            buffer: None,
        }
    }

    /// Upload once per submitted frame. The vertex buffer grows geometrically.
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        mesh: &Mesh,
    ) {
        let data = bytemuck::cast_slice(&mesh.vertices);
        let length = data.len() as u64;
        if length == 0 {
            return;
        }
        if self.buffer.as_ref().is_none_or(|b| b.size() < length) {
            self.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Chart vertices"),
                size: length.next_power_of_two(),
                mapped_at_creation: false,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            }));
        }
        let buffer = self.buffer.as_ref().unwrap();
        queue.write_buffer(buffer, 0, data);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.016,
                        g: 0.19,
                        b: 0.227,
                        a: 1.,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, buffer.slice(..length));
        pass.draw(0..mesh.vertex_count() as u32, 0..1);
    }
}
