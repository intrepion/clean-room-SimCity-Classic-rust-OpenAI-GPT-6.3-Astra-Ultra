use super::{Harbor, Mesh, Painter};
use ebbstreet_engine::City;

const EXTENT: wgpu::Extent3d = wgpu::Extent3d {
    width: 960,
    height: 600,
    depth_or_array_layers: 1,
};
const STRIDE: u32 = EXTENT.width * 4;
const _: () = assert!(STRIDE.is_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));

/// Compatibility path for compositors that cannot accept our device's TextureView.
/// A successful call synchronously copies 2,304,000 bytes to CPU memory.
pub struct Readback {
    device: wgpu::Device,
    queue: wgpu::Queue,
    target: wgpu::Texture,
    view: wgpu::TextureView,
    staging: wgpu::Buffer,
    painter: Painter,
    mesh: Mesh,
}
impl Readback {
    pub fn new() -> Result<Self, String> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(wgpu::util::initialize_adapter_from_env_or_default(
            &instance, None,
        ))
        .map_err(|e| e.to_string())?;
        eprintln!("World adapter: {:?}", adapter.get_info());
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .map_err(|e| e.to_string())?;
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Offscreen harbor"),
            size: EXTENT,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = target.create_view(&Default::default());
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Harbor readback"),
            size: u64::from(STRIDE * EXTENT.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let painter = Painter::new(&device, format);
        Ok(Self {
            device,
            queue,
            target,
            view,
            staging,
            painter,
            mesh: Mesh::new(EXTENT.width, EXTENT.height),
        })
    }
    pub fn rgba(&mut self, city: &City, seconds: f32) -> Result<Vec<u8>, String> {
        self.read(|m| Harbor::from(city).paint(m, seconds))
    }

    pub fn town_rgba(
        &mut self,
        town: &ebbstreet_engine::sandbox::Town,
        left: u32,
        top: u32,
        cols: u32,
        seconds: f32,
    ) -> Result<Vec<u8>, String> {
        self.read(|m| super::paint_town(m, town, left, top, cols, seconds))
    }

    fn read(&mut self, paint: impl FnOnce(&mut Mesh)) -> Result<Vec<u8>, String> {
        self.mesh.clear();
        paint(&mut self.mesh);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.painter.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            &self.view,
            &self.mesh,
        );
        encoder.copy_texture_to_buffer(
            self.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(STRIDE),
                    rows_per_image: None,
                },
            },
            EXTENT,
        );
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        self.staging
            .map_async(wgpu::MapMode::Read, .., move |result| {
                let _ = tx.send(result);
            });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let rgba = self
            .staging
            .get_mapped_range(..)
            .map_err(|e| e.to_string())?
            .to_vec();
        self.staging.unmap();
        Ok(rgba)
    }
}
