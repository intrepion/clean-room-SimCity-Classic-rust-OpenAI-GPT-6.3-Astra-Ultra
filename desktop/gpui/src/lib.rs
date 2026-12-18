//! GPUI owns its shortcuts and interaction state.
use ebbstreet_engine::{City, Command, Crossing, SHIFT_TICKS};
use std::time::Duration;

pub struct Planner {
    pub city: City,
    pub notice: String,
    pub playing: bool,
    confirm: bool,
    pub speed: u32,
    remainder: Duration,
}

impl Planner {
    pub fn new(city: City) -> Self {
        Self {
            city,
            notice: String::new(),
            playing: false,
            confirm: false,
            speed: 1,
            remainder: Duration::ZERO,
        }
    }
    pub fn update(&mut self, elapsed: Duration) {
        if !self.playing {
            return;
        }
        let total = self.remainder + elapsed * self.speed;
        let ticks = (total.as_millis() / 100) as u64;
        self.remainder = total - Duration::from_millis(ticks * 100);
        self.city.advance(ticks);
    }
    pub fn press(&mut self, key: &str) {
        if key == "r" {
            if self.confirm {
                *self = Self::new(City::new(42));
            } else {
                self.confirm = true;
                self.playing = false;
                self.notice = "Press New again to discard unsaved changes.".into();
            }
            return;
        }
        self.confirm = false;
        self.notice.clear();
        let command = match key {
            "1" => Command::Build(Crossing::Lane),
            "2" => Command::Build(Crossing::Ferry),
            "3" => Command::Build(Crossing::Causeway),
            "4" => Command::Build(Crossing::Bridge),
            "5" => Command::Homes,
            "space" => {
                self.playing = !self.playing;
                return;
            }
            "+" | "=" => {
                self.speed = (4 * self.speed).min(16);
                return;
            }
            "-" => {
                self.speed = (self.speed / 4).max(1);
                return;
            }
            "." => {
                self.playing = false;
                self.city.step();
                return;
            }
            "n" => {
                self.playing = false;
                self.city
                    .advance(SHIFT_TICKS - self.city.tick() % SHIFT_TICKS);
                return;
            }
            _ => return,
        };
        if let Err(error) = self.city.apply(command) {
            self.notice = error.to_string();
        }
    }
}
