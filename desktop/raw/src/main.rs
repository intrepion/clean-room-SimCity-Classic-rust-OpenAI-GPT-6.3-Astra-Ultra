use ebbstreet_engine::City;
use std::path::Path;

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let city = match &args[..] {
        [] => City::new(42),
        [flag, n] if flag == "--replay" => {
            return window::replay(window::ticks(n)?, |mesh, c| {
                hud::paint(mesh, c, true, 1, "FERRY REPLAY")
            });
        }
        [flag, path] if flag == "--load" => {
            ebbstreet_storage::load(Path::new(path)).map_err(|e| e.to_string())?
        }
        _ => return Err("Usage: ebbstreet-raw [--load path | --replay ticks]".into()),
    };
    let mut client = Client {
        view: None,
        game: Session::new(city),
        cursor: [0.; 2],
        last: Instant::now(),
        animation: Duration::ZERO,
        failure: None,
    };
    EventLoop::new()
        .map_err(|e| e.to_string())?
        .run_app(&mut client)
        .map_err(|e| e.to_string())?;
    client.failure.map_or(Ok(()), Err)
}

use ebbstreet_graphics::{Harbor, window};
use ebbstreet_raw::{Session, hud};
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::WindowId,
};

struct Client {
    view: Option<window::View>,
    game: Session,
    cursor: [f32; 2],
    last: Instant,
    animation: Duration,
    failure: Option<String>,
}

impl ApplicationHandler for Client {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        match window::View::new(events, "Ebbstreet  /  Bellwether Cut") {
            Ok(view) => self.view = Some(view),
            Err(e) => {
                self.failure = Some(e);
                events.exit()
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else { return };
        let now = Instant::now();
        let elapsed = now.duration_since(self.last);
        self.last = now;
        if self.game.playing() {
            self.animation += elapsed;
            self.game.elapse(elapsed)
        }
        let size = view.window.inner_size();
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = [position.x as f32, position.y as f32]
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                self.game.click([size.width, size.height], self.cursor);
                view.window.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match event.logical_key {
                    Key::Named(NamedKey::Escape) => events.exit(),
                    Key::Named(NamedKey::Space) => self.game.key(" "),
                    Key::Character(ch) => self.game.key(&ch.to_ascii_lowercase()),
                    _ => return,
                }
                view.window.request_redraw();
            }
            WindowEvent::Focused(false) if self.game.playing() => {
                self.game.key(" ");
                view.window.request_redraw();
            }
            WindowEvent::Resized(_) => view.window.request_redraw(),
            WindowEvent::RedrawRequested => {
                let result = view.display.frame(size.width, size.height, |mesh| {
                    Harbor::from(&self.game.city).paint(mesh, self.animation.as_secs_f32());
                    self.game.hud(mesh);
                });
                if let Err(e) = result {
                    self.failure = Some(e);
                    events.exit()
                } else if self.game.playing() && size.width > 0 && size.height > 0 {
                    view.window.request_redraw();
                }
            }
            _ => (),
        }
    }
}
