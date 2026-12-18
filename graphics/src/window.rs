//! Minimal native window setup and fixed-input workload for the two winit clients.
use ebbstreet_engine::{City, Command, Crossing};

pub fn ferry() -> City {
    let mut city = City::new(42);
    city.apply(Command::Build(Crossing::Ferry))
        .expect("initial funds cover a ferry");
    city
}

pub fn ticks(arg: &str) -> Result<u64, String> {
    arg.parse::<u64>()
        .ok()
        .filter(|n| (1..=ebbstreet_engine::MAX_TICKS).contains(n))
        .ok_or_else(|| format!("Expected ticks in 1..={}", ebbstreet_engine::MAX_TICKS))
}

use super::{Display, Harbor, Mesh};
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

pub struct View {
    pub window: Arc<Window>,
    pub display: Display,
}

impl View {
    pub fn new(events: &ActiveEventLoop, title: &str) -> Result<Self, String> {
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(LogicalSize::new(1152, 720))
            .with_min_inner_size(LogicalSize::new(800, 500));
        let window = Arc::new(
            events
                .create_window(attributes)
                .map_err(|e| e.to_string())?,
        );
        let desc =
            wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone()));
        let display = pollster::block_on(Display::new(desc, window.clone()))?;
        window.request_redraw();
        Ok(Self { window, display })
    }
}

struct Replay<F> {
    view: Option<View>,
    city: City,
    ticks: u64,
    hud: F,
    error: Option<String>,
}

impl<F: Fn(&mut Mesh, &City)> ApplicationHandler for Replay<F> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        match View::new(events, "Ebbstreet  /  Bellwether Cut replay") {
            Ok(view) => self.view = Some(view),
            Err(e) => {
                self.error = Some(e);
                events.exit()
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else { return };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(_) => view.window.request_redraw(),
            WindowEvent::RedrawRequested => {
                let size = view.window.inner_size();
                if size.width == 0 || size.height == 0 {
                    return;
                }
                let result = view.display.frame(size.width, size.height, |mesh| {
                    self.city.step();
                    Harbor::from(&self.city).paint(mesh, self.city.tick() as f32 / 10.);
                    (self.hud)(mesh, &self.city);
                });
                if let Err(e) = result {
                    self.error = Some(e);
                    events.exit();
                } else if self.city.tick() == self.ticks {
                    println!("ticks={} hash={:016x}", self.ticks, self.city.hash());
                    events.exit();
                } else {
                    view.window.request_redraw();
                }
            }
            _ => (),
        }
    }
}

/// Advance exactly one tick per presented replay frame. A slow or skipped
/// presentation delays playback without changing which commands run.
pub fn replay(ticks: u64, hud: impl Fn(&mut Mesh, &City)) -> Result<(), String> {
    let mut replay = Replay {
        view: None,
        city: ferry(),
        ticks,
        hud,
        error: None,
    };
    EventLoop::new()
        .map_err(|e| e.to_string())?
        .run_app(&mut replay)
        .map_err(|e| e.to_string())?;
    if let Some(e) = replay.error {
        return Err(e);
    }
    if replay.city.tick() != ticks {
        return Err("Replay interrupted".into());
    }
    Ok(())
}
