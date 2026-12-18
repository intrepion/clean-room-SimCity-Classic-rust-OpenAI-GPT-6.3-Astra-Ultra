use super::{Mesh, Painter};
use wgpu::CurrentSurfaceTexture as Frame;

/// Single-device presentation for the raw clients and the browser canvas.
pub struct Display {
    gpu: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    painter: Painter,
    mesh: Mesh,
    reconfigure: bool,
}

impl Display {
    pub async fn new(
        desc: wgpu::InstanceDescriptor,
        target: impl Into<wgpu::SurfaceTarget<'static>>,
    ) -> Result<Self, String> {
        let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
        let surface = instance.create_surface(target).map_err(|e| e.to_string())?;
        let adapter = wgpu::util::initialize_adapter_from_env_or_default(&instance, Some(&surface))
            .await
            .map_err(|e| e.to_string())?;
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!("Graphics adapter: {:?}", adapter.get_info());
        let (gpu, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let config = surface
            .get_default_config(&adapter, 1, 1)
            .ok_or("Unsupported presentation surface")?;
        let painter = Painter::new(&gpu, config.format);
        Ok(Self {
            gpu,
            queue,
            surface,
            config,
            painter,
            mesh: Mesh::new(1, 1),
            reconfigure: true,
        })
    }

    /// Zero-sized or unavailable surfaces never change the simulation.
    pub fn frame(
        &mut self,
        width: u32,
        height: u32,
        paint: impl FnOnce(&mut Mesh),
    ) -> Result<(), String> {
        self.frame_with_overlay(width, height, paint, |_, _, _, _, _| {})
    }

    /// The host may submit its own UI to the same target on the same device.
    pub fn frame_with_overlay(
        &mut self,
        width: u32,
        height: u32,
        paint: impl FnOnce(&mut Mesh),
        overlay: impl FnOnce(
            &wgpu::Device,
            &wgpu::Queue,
            &mut wgpu::CommandEncoder,
            &wgpu::TextureView,
            wgpu::TextureFormat,
        ),
    ) -> Result<(), String> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        if self.reconfigure || (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.gpu, &self.config);
            self.mesh = Mesh::new(width, height);
            self.reconfigure = false;
        }
        let output = match self.surface.get_current_texture() {
            Frame::Success(frame) => frame,
            Frame::Suboptimal(frame) => {
                self.reconfigure = true;
                frame
            }
            Frame::Timeout | Frame::Occluded => return Ok(()),
            Frame::Outdated => {
                self.reconfigure = true;
                return Ok(());
            }
            Frame::Lost | Frame::Validation => {
                return Err("The graphics surface was lost. Reopen the chart.".into());
            }
        };
        self.mesh.clear();
        paint(&mut self.mesh);
        let target = output.texture.create_view(&Default::default());
        let mut encoder = self.gpu.create_command_encoder(&Default::default());
        self.painter
            .draw(&self.gpu, &self.queue, &mut encoder, &target, &self.mesh);
        overlay(
            &self.gpu,
            &self.queue,
            &mut encoder,
            &target,
            self.config.format,
        );
        self.queue.submit([encoder.finish()]);
        self.queue.present(output);
        Ok(())
    }
}

#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub struct Canvas {
    display: Display,
    element: web_sys::HtmlCanvasElement,
}
#[cfg(all(feature = "web", target_arch = "wasm32"))]
impl Canvas {
    pub async fn new(element: web_sys::HtmlCanvasElement) -> Result<Self, String> {
        let display = Display::new(
            wgpu::InstanceDescriptor::new_without_display_handle_from_env(),
            wgpu::SurfaceTarget::Canvas(element.clone()),
        )
        .await?;
        Ok(Self { display, element })
    }

    pub fn draw(&mut self, city: &ebbstreet_engine::City, seconds: f32) -> Result<(), String> {
        self.display
            .frame(self.element.width(), self.element.height(), |mesh| {
                super::Harbor::from(city).paint(mesh, seconds)
            })
    }

    pub fn draw_town(
        &mut self,
        town: &ebbstreet_engine::sandbox::Town,
        left: u32,
        top: u32,
        cols: u32,
        seconds: f32,
    ) -> Result<(), String> {
        self.display
            .frame(self.element.width(), self.element.height(), |mesh| {
                super::paint_town(mesh, town, left, top, cols, seconds)
            })
    }
}
