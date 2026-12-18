//! State for the Slint planning panel and its keyboard actions.
use ebbstreet_engine::{City, Command, Crossing};
use std::time::Duration;

pub struct Planner {
    pub city: City,
    pub message: String,
    confirm: bool,
    pub playing: bool,
    pub speed: u32,
    fraction: u128,
}

impl Planner {
    pub fn new(city: City) -> Self {
        Self {
            city,
            message: String::new(),
            confirm: false,
            playing: false,
            speed: 1,
            fraction: 0,
        }
    }
    pub fn save(&self, dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join(format!("{:016x}.json", self.city.hash()));
        ebbstreet_storage::save_new(&self.city, &path)?;
        Ok(path)
    }
    pub fn select(&mut self, key: &str) {
        match key {
            " " => self.playing = !self.playing,
            "." => {
                self.playing = false;
                self.city.step()
            }
            "+" | "=" => self.speed = (self.speed * 4).min(16),
            "-" => self.speed = (self.speed / 4).max(1),
            _ => {}
        }
        self.message.clear();
        let previous = std::mem::replace(&mut self.confirm, key == "r");
        let command = match key {
            "r" => {
                if previous {
                    *self = Self::new(City::new(42))
                } else {
                    self.playing = false;
                    self.message = "Press New again to discard this city.".into()
                }
                return;
            }
            "s" => {
                self.message = match self.save(std::path::Path::new("saves")) {
                    Ok(path) => format!("Saved {}", path.display()),
                    Err(err) => format!("Could not save. {err}"),
                };
                return;
            }
            "1" => Command::Build(Crossing::Lane),
            "2" => Command::Build(Crossing::Ferry),
            "3" => Command::Build(Crossing::Causeway),
            "4" => Command::Build(Crossing::Bridge),
            "5" => Command::Homes,
            _ => return,
        };
        if let Err(e) = self.city.apply(command) {
            self.message = e.to_string()
        }
    }
    pub fn elapse(&mut self, elapsed: Duration) {
        if self.playing {
            self.fraction += elapsed.as_nanos() * u128::from(self.speed);
            self.city.advance((self.fraction / 100_000_000) as u64);
            self.fraction %= 100_000_000;
        }
    }
}
