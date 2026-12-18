//! Iced application state. Clock messages are supplied by the Iced event loop.
use ebbstreet_engine::{City, Command, Crossing};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const PROJECTS: [(&str, Command); 5] = [
    ("Tidal lane", Command::Build(Crossing::Lane)),
    ("Ferry", Command::Build(Crossing::Ferry)),
    ("Causeway", Command::Build(Crossing::Causeway)),
    ("High bridge", Command::Build(Crossing::Bridge)),
    ("Bakery homes", Command::Homes),
];

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Build(Command),
    Toggle,
    Step,
    Faster,
    Slower,
    Restart,
    Save,
}

impl Action {
    pub fn shortcut(key: &str) -> Option<Self> {
        match key {
            "1" | "2" | "3" | "4" | "5" => Some(Self::Build(
                PROJECTS[usize::from(key.as_bytes()[0] - b'1')].1,
            )),
            " " => Some(Self::Toggle),
            "." => Some(Self::Step),
            "+" | "=" => Some(Self::Faster),
            "-" => Some(Self::Slower),
            "r" => Some(Self::Restart),
            "s" => Some(Self::Save),
            _ => None,
        }
    }
}

pub struct Planning {
    city: City,
    notice: String,
    confirming: bool,
    playing: bool,
    speed: u32,
    fraction: Duration,
}

impl Planning {
    pub fn new(city: City) -> Self {
        Self {
            city,
            confirming: false,
            notice: String::new(),
            playing: false,
            speed: 1,
            fraction: Duration::ZERO,
        }
    }

    pub fn city(&self) -> &City {
        &self.city
    }

    pub fn notice(&self) -> &str {
        &self.notice
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    pub fn animation_seconds(&self) -> f32 {
        self.city.tick() as f32 / 10. + self.fraction.as_secs_f32()
    }

    pub fn speed(&self) -> u32 {
        self.speed
    }

    pub fn elapse(&mut self, elapsed: Duration) {
        if !self.playing {
            return;
        }
        self.fraction += elapsed * self.speed;
        let ticks = (self.fraction.as_millis() / 100) as u64;
        self.fraction -= Duration::from_millis(ticks * 100);
        self.city.advance(ticks);
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join(format!("{:016x}.json", self.city.hash()));
        ebbstreet_storage::save_new(&self.city, &path)?;
        Ok(path)
    }

    pub fn update(&mut self, action: Action) {
        self.notice.clear();
        let confirmed = std::mem::take(&mut self.confirming);
        match action {
            Action::Toggle => self.playing = !self.playing,
            Action::Faster => self.speed = (self.speed * 4).min(16),
            Action::Slower => self.speed = (self.speed / 4).max(1),
            Action::Step => {
                self.playing = false;
                self.city.step();
            }
            Action::Restart if confirmed => *self = Self::new(City::new(42)),
            Action::Restart => {
                self.playing = false;
                self.notice = "Select New again to discard this city.".into();
                self.confirming = true;
            }
            Action::Save => {
                self.notice = match self.save(Path::new("saves")) {
                    Ok(path) => format!("Saved {}", path.display()),
                    Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                        "Save already exists. Existing file preserved.".into()
                    }
                    Err(err) => format!("Save failed. {err}"),
                };
                println!("{}", self.notice);
            }
            Action::Build(command) => {
                if let Err(error) = self.city.apply(command) {
                    self.notice = error.to_string();
                }
            }
        }
    }
}
mod view;
