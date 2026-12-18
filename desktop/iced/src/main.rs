use ebbstreet_engine::City;
use ebbstreet_graphics::{Readback, window as workload};
use ebbstreet_iced::{Action, Planning};
use iced::{Event, Size, Subscription, Task, event, keyboard, widget::image::Handle, window};
use iced_runtime::image;
use std::{cell::RefCell, path::Path, rc::Rc, time::Instant};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (city, replay) = match &args[..] {
        [] => (City::new(42), None),
        [flag, count] if flag == "--replay" => (workload::ferry(), Some(workload::ticks(count)?)),
        [flag, path] if flag == "--load" => (
            ebbstreet_storage::load(Path::new(path)).map_err(|e| e.to_string())?,
            None,
        ),
        _ => return Err("Usage: ebbstreet-iced [--load path | --replay ticks]".into()),
    };
    let outcome = Rc::new(RefCell::new(if replay.is_some() {
        Err("Replay interrupted".into())
    } else {
        Ok(())
    }));
    let initial = RefCell::new(Some(Harbor {
        planner: Planning::new(city),
        replay,
        world: Readback::new()?,
        picture: None,
        pending: false,
        dirty: replay.is_none(),
        last: Instant::now(),
        outcome: outcome.clone(),
        readbacks: 0,
        bytes: 0,
    }));
    iced::application(
        move || initial.take().expect("boot once"),
        Harbor::update,
        Harbor::view,
    )
    .title("Ebbstreet   /   Bellwether Cut   /   Iced")
    .theme(iced::Theme::Light)
    .subscription(Harbor::subscription)
    .window(window::Settings {
        size: Size::new(1152., 720.),
        min_size: Some(Size::new(800., 500.)),
        ..Default::default()
    })
    .centered()
    .run()
    .map_err(|error| error.to_string())?;
    outcome.borrow().clone()
}

struct Harbor {
    planner: Planning,
    replay: Option<u64>,
    world: Readback,
    picture: Option<image::Allocation>,
    pending: bool,
    dirty: bool,
    last: Instant,
    outcome: Rc<RefCell<Result<(), String>>>,
    readbacks: u64,
    bytes: u64,
}

#[derive(Debug, Clone)]
enum Message {
    Frame(Instant),
    Uploaded(Result<image::Allocation, image::Error>),
    Act(Action),
    Blur,
    Quit,
}

impl Harbor {
    fn view(&self) -> iced::Element<'_, Message> {
        self.planner
            .view(self.picture.as_ref().map(|image| image.handle().clone()))
            .map(Message::Act)
    }
    fn subscription(&self) -> Subscription<Message> {
        let actions = event::listen_with(|event, _, _| match event {
            Event::Window(window::Event::Unfocused) => Some(Message::Blur),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key, repeat: false, ..
            }) => match key.as_ref() {
                keyboard::Key::Named(keyboard::key::Named::Escape) => Some(Message::Quit),
                keyboard::Key::Named(keyboard::key::Named::Space) => {
                    Some(Message::Act(Action::Toggle))
                }
                keyboard::Key::Character(ch) => {
                    Action::shortcut(&ch.to_ascii_lowercase()).map(Message::Act)
                }
                _ => None,
            },
            _ => None,
        });
        // Keep listening during an upload to drive the renderer. Only a redraw
        // after the upload completes is allowed to advance a replay.
        if self.pending || self.dirty || self.replay.is_some() || self.planner.playing() {
            Subscription::batch([actions, window::frames().map(Message::Frame)])
        } else {
            actions
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Quit => return iced::exit(),
            Message::Uploaded(Ok(frame)) => {
                self.pending = false;
                self.picture = Some(frame);
                if self.replay.is_some() {
                    self.last = Instant::now();
                }
            }
            Message::Uploaded(Err(error)) => return self.fail(error.to_string()),
            Message::Frame(at) if !self.pending && at >= self.last => {
                if let Some(target) = self.replay {
                    if self.planner.city().tick() == target {
                        println!("ticks={target} hash={:016x}", self.planner.city().hash());
                        eprintln!("readbacks={} bytes={}", self.readbacks, self.bytes);
                        *self.outcome.borrow_mut() = Ok(());
                        return iced::exit();
                    }
                    self.planner.update(Action::Step);
                    self.dirty = true;
                } else if self.planner.playing() {
                    self.planner.elapse(at.saturating_duration_since(self.last));
                    self.last = at;
                    self.dirty = true;
                }
            }
            Message::Act(action) if self.replay.is_none() => {
                let now = Instant::now();
                self.planner
                    .elapse(now.saturating_duration_since(self.last));
                self.last = now;
                self.planner.update(action);
                self.dirty = true;
            }
            Message::Blur if self.planner.playing() => self.planner.update(Action::Toggle),
            _ => {}
        }
        if !self.pending && self.dirty {
            let city = self.planner.city();
            let pixels = match self.world.rgba(city, self.planner.animation_seconds()) {
                Ok(pixels) => pixels,
                Err(error) => return self.fail(error),
            };
            self.bytes += pixels.len() as u64;
            self.readbacks += 1;
            self.pending = true;
            self.dirty = false;
            // The chart exceeds Iced's synchronous image threshold. Keep the
            // displayed allocation alive until the next upload is complete.
            return image::allocate(Handle::from_rgba(960, 600, pixels)).map(Message::Uploaded);
        }
        Task::none()
    }

    fn fail(&self, error: String) -> Task<Message> {
        *self.outcome.borrow_mut() = Err(error);
        iced::exit()
    }
}
