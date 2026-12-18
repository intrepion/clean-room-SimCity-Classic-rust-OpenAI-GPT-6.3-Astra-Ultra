mod overlay;
use ebbstreet_egui::Planner;
use ebbstreet_engine::City;
use ebbstreet_graphics::{Harbor, window};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::WindowId,
};

struct Surface {
    view: window::View,
    input: egui_winit::State,
    overlay: Option<overlay::Overlay>,
}

impl Surface {
    fn new(events: &ActiveEventLoop) -> Result<Self, String> {
        let view = window::View::new(events, "Ebbstreet  /  Bellwether Cut  /  egui")?;
        let ctx = egui::Context::default();
        ctx.set_visuals(egui::Visuals::light());
        ctx.global_style_mut(|style| {
            style.spacing.button_padding = egui::vec2(9., 6.);
            style.spacing.item_spacing = egui::vec2(9., 4.);
        });
        let input = egui_winit::State::new(
            ctx,
            egui::ViewportId::ROOT,
            view.window.as_ref(),
            Some(view.window.scale_factor() as f32),
            None,
            Some(2048),
        );
        Ok(Self {
            view,
            input,
            overlay: None,
        })
    }

    fn draw(
        &mut self,
        events: &ActiveEventLoop,
        planner: &mut Planner,
        replay: bool,
    ) -> Result<bool, String> {
        let window = &self.view.window;
        let size = window.inner_size();
        let harbor = Harbor::from(planner.city());
        let seconds = planner.city().tick() as f32 / 10.;
        let mut presented = false;
        self.view.display.frame_with_overlay(
            size.width,
            size.height,
            |mesh| harbor.paint(mesh, seconds),
            |device, queue, encoder, target, format| {
                let ctx = self.input.egui_ctx().clone();
                let mut raw = self.input.take_egui_input(window);
                if replay {
                    raw.events.clear();
                }
                let interacted = !raw.events.is_empty();
                let mut frame = ctx.run_ui(raw, |ui| planner.show(ui));
                planner.save_if_requested(Path::new("saves"));
                self.input.handle_platform_output_with_event_loop(
                    window,
                    events,
                    std::mem::take(&mut frame.platform_output),
                );
                let delay = frame.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
                self.overlay
                    .get_or_insert_with(|| overlay::Overlay::new(device, format))
                    .draw(device, queue, encoder, target, &ctx, frame);
                if replay || planner.playing() || interacted || delay.is_zero() {
                    window.request_redraw();
                } else {
                    events.set_control_flow(ControlFlow::wait_duration(delay));
                }
                presented = true;
            },
        )?;
        if !presented && size.width > 0 && size.height > 0 {
            events.set_control_flow(ControlFlow::wait_duration(Duration::from_millis(100)));
        }
        Ok(presented)
    }
}

struct Client {
    surface: Option<Surface>,
    planner: Planner,
    last: Instant,
    replay: Option<u64>,
    failure: Option<String>,
}

impl ApplicationHandler for Client {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.surface.is_some() {
            return;
        }
        match Surface::new(events) {
            Ok(surface) => self.surface = Some(surface),
            Err(e) => {
                self.failure = Some(e);
                events.exit();
            }
        }
    }

    fn new_events(&mut self, events: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. })
            && let Some(surface) = &self.surface
        {
            events.set_control_flow(ControlFlow::Wait);
            surface.view.window.request_redraw();
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(surface) = &mut self.surface else {
            return;
        };
        let now = Instant::now();
        if self.replay.is_none() {
            self.planner.elapse(now.duration_since(self.last));
        }
        self.last = now;
        let window = &surface.view.window;
        // egui-winit requests a repaint on RedrawRequested as well. Forward
        // external events and let the frame's own deadline control idle redraws.
        if surface.input.on_window_event(window, &event).repaint
            && !matches!(event, WindowEvent::RedrawRequested)
        {
            window.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => {
                if self.replay.is_some() {
                    self.failure = Some("Replay interrupted".into());
                }
                events.exit();
            }
            WindowEvent::Focused(false) => self.planner.pause(),
            WindowEvent::RedrawRequested => {
                match surface.draw(events, &mut self.planner, self.replay.is_some()) {
                    Err(error) => {
                        self.failure = Some(error);
                        events.exit();
                    }
                    Ok(true) if self.replay.is_some() => {
                        let city = self.planner.city();
                        if Some(city.tick()) == self.replay {
                            println!("ticks={} hash={:016x}", city.tick(), city.hash());
                            events.exit();
                        } else {
                            self.planner.replay_step();
                        }
                    }
                    _ => (),
                }
            }
            _ => (),
        }
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (city, replay) = match args.as_slice() {
        [] => (City::new(42), None),
        [flag, ticks] if flag == "--replay" => (window::ferry(), Some(window::ticks(ticks)?)),
        [flag, path] if flag == "--load" => (
            ebbstreet_storage::load(Path::new(path)).map_err(|e| e.to_string())?,
            None,
        ),
        _ => return Err("Usage: ebbstreet-egui [--load PATH | --replay TICKS]".into()),
    };
    let mut planner = Planner::new(city);
    if replay.is_some() {
        planner.replay_step();
    }
    let mut app = Client {
        surface: None,
        planner,
        last: Instant::now(),
        replay,
        failure: None,
    };
    EventLoop::new()
        .map_err(|e| e.to_string())?
        .run_app(&mut app)
        .map_err(|e| e.to_string())?;
    app.failure.map_or(Ok(()), Err)
}
