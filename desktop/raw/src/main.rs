use ebbstreet_engine::{City, sandbox::Town};
use ebbstreet_graphics::{Harbor, window};
use ebbstreet_raw::{Planner, Session, hud};
use std::path::Path;
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::WindowId,
};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let game = match &args[..] {
        [] => Game::Town(Planner::new(Town::settled())),
        [flag, path] if flag == "--town" => {
            let town = ebbstreet_storage::load_town(Path::new(path)).map_err(|e| e.to_string())?;
            Game::Town(Planner::new(town))
        }
        [flag, seed] if flag == "--seed" => {
            let seed = seed
                .parse()
                .map_err(|_| "Expected seed in 0..=4294967295")?;
            Game::Town(Planner::new(Town::new(seed)))
        }
        [flag] if flag == "--challenge" => Game::Challenge(Session::new(City::new(42))),
        [flag, n] if flag == "--replay" => {
            return window::replay(window::ticks(n)?, |mesh, c| {
                hud::paint(mesh, c, true, 1, "FERRY REPLAY")
            });
        }
        [flag, path] if flag == "--load" => {
            let city = ebbstreet_storage::load(Path::new(path)).map_err(|e| e.to_string())?;
            Game::Challenge(Session::new(city))
        }
        _ => {
            return Err(
                "Usage: ebbstreet-raw [--seed N | --town path | --challenge | --load path | --replay ticks]"
                    .into(),
            );
        }
    };
    let mut client = Client {
        view: None,
        game,
        cursor: [0.; 2],
        wheel: 0.,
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

enum Game {
    Town(Planner),
    Challenge(Session),
}

impl Game {
    fn playing(&self) -> bool {
        match self {
            Self::Town(p) => p.playing(),
            Self::Challenge(c) => c.playing(),
        }
    }
    fn key(&mut self, key: &str) {
        match self {
            Self::Town(p) => p.key(key),
            Self::Challenge(c) => c.key(key),
        }
    }
}

struct Client {
    view: Option<window::View>,
    game: Game,
    cursor: [f32; 2],
    wheel: f64,
    last: Instant,
    animation: Duration,
    failure: Option<String>,
}

impl ApplicationHandler for Client {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        let title = match self.game {
            Game::Town(_) => "Ebbstreet  /  City sandbox",
            Game::Challenge(_) => "Ebbstreet  /  Bellwether Cut",
        };
        match window::View::new(events, title) {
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
            match &mut self.game {
                Game::Town(p) => p.elapse(elapsed),
                Game::Challenge(c) => {
                    self.animation += elapsed;
                    c.elapse(elapsed);
                }
            }
        }
        let size: [u32; 2] = view.window.inner_size().into();
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = [position.x as f32, position.y as f32];
                if let Game::Town(p) = &mut self.game {
                    p.drag(size, self.cursor);
                    view.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                if let Game::Town(p) = &mut self.game {
                    p.grab(size, self.cursor);
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                match &mut self.game {
                    Game::Town(p) => p.press(size, self.cursor),
                    Game::Challenge(c) => c.click(size, self.cursor),
                }
                view.window.request_redraw();
            }
            WindowEvent::CursorLeft { .. }
            | WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left | MouseButton::Right,
                ..
            } => {
                if let Game::Town(p) = &mut self.game {
                    p.release();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let Game::Town(p) = &mut self.game else {
                    return;
                };
                self.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => f64::from(y),
                    MouseScrollDelta::PixelDelta(d) => d.y / (60. * view.window.scale_factor()),
                };
                if self.wheel.abs() >= 1. {
                    p.wheel(size, self.cursor, self.wheel > 0.);
                    self.wheel = 0.;
                    view.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.logical_key {
                    Key::Named(NamedKey::ArrowUp) => self.game.key("up"),
                    Key::Named(NamedKey::ArrowDown) => self.game.key("down"),
                    Key::Named(NamedKey::ArrowLeft) => self.game.key("left"),
                    Key::Named(NamedKey::ArrowRight) => self.game.key("right"),
                    _ if event.repeat => return,
                    Key::Named(NamedKey::Escape) => match &mut self.game {
                        Game::Challenge(_) => events.exit(),
                        Game::Town(p) => p.key("9"),
                    },
                    Key::Named(NamedKey::Space) => self.game.key(" "),
                    Key::Named(NamedKey::Enter) => self.game.key("enter"),
                    Key::Character(ch) => self.game.key(&ch.to_ascii_lowercase()),
                    _ => return,
                }
                view.window.request_redraw();
            }
            WindowEvent::Focused(false) => {
                if let Game::Town(p) = &mut self.game {
                    p.release();
                }
                if self.game.playing() {
                    self.game.key(" ");
                    view.window.request_redraw();
                }
            }
            WindowEvent::Resized(_) => {
                if let Game::Town(p) = &mut self.game {
                    p.release();
                }
                view.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                let result = view
                    .display
                    .frame(size[0], size[1], |mesh| match &self.game {
                        Game::Town(p) => p.draw(mesh),
                        Game::Challenge(c) => {
                            Harbor::from(&c.city).paint(mesh, self.animation.as_secs_f32());
                            c.hud(mesh);
                        }
                    });
                if let Err(e) = result {
                    self.failure = Some(e);
                    events.exit()
                } else if self.game.playing() && !size.contains(&0) {
                    view.window.request_redraw();
                }
            }
            _ => (),
        }
    }
}
