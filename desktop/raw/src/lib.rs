//! Raw desktop interaction. Widget state and event mapping stay local to this client.
use ebbstreet_engine::{City, Command, Crossing};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct Session {
    pub city: City,
    notice: String,
    reset_requested: bool,
    speed: u32,
    playing: bool,
    remainder: Duration,
}

impl Session {
    pub fn new(city: City) -> Self {
        Self {
            city,
            notice: String::new(),
            reset_requested: false,
            speed: 1,
            playing: false,
            remainder: Duration::ZERO,
        }
    }
    pub fn export(&self, dir: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join(format!("{:016x}.json", self.city.hash()));
        ebbstreet_storage::save_new(&self.city, &path)?;
        Ok(path)
    }

    pub fn key(&mut self, key: &str) {
        if key == "r" {
            if self.reset_requested {
                *self = Self::new(City::new(42));
            } else {
                self.reset_requested = true;
                self.playing = false;
                self.notice = "R AGAIN TO DISCARD THIS CITY".into();
            }
            return;
        }
        self.reset_requested = false;
        self.notice.clear();
        match key {
            "s" => {
                self.notice = match self.export(Path::new("saves")) {
                    Ok(path) => {
                        println!("Saved {}", path.display());
                        format!("SAVED  SAVES/{:016x}.JSON", self.city.hash())
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        "FILE EXISTS. SAVED COPY UNCHANGED.".into()
                    }
                    Err(e) => {
                        eprintln!("Save failed: {e}");
                        "SAVE FAILED. CHECK DIRECTORY ACCESS.".into()
                    }
                }
            }
            " " => self.playing = !self.playing,
            "+" | "=" => self.speed = (self.speed * 4).min(16),
            "-" => self.speed = (self.speed / 4).max(1),
            "." => {
                self.playing = false;
                self.city.step()
            }
            _ => (),
        }
        let plan = match key {
            "1" => Command::Build(Crossing::Lane),
            "2" => Command::Build(Crossing::Ferry),
            "3" => Command::Build(Crossing::Causeway),
            "4" => Command::Build(Crossing::Bridge),
            "5" => Command::Homes,
            _ => return,
        };
        if let Err(e) = self.city.apply(plan) {
            self.notice = e.to_string()
        }
    }
    pub fn playing(&self) -> bool {
        self.playing
    }
    pub fn elapse(&mut self, duration: Duration) {
        if !self.playing {
            return;
        }
        let time = self.remainder + duration * self.speed;
        let ticks = (time.as_millis() / 100) as u64;
        self.remainder = time - Duration::from_millis(ticks * 100);
        self.city.advance(ticks);
    }
}

struct Button {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    key: &'static str,
}

const fn control(x: f32, w: f32, key: &'static str) -> Button {
    Button {
        x,
        y: 559.,
        w,
        h: 31.,
        key,
    }
}

fn buttons() -> impl Iterator<Item = Button> {
    ["1", "2", "3", "4", "5"]
        .into_iter()
        .enumerate()
        .map(|(i, key)| Button {
            x: 12. + 188. * i as f32,
            y: 501.,
            w: 182.,
            h: 50.,
            key,
        })
        .chain([
            control(506., 80., "s"),
            control(592., 80., "r"),
            control(678., 72., "."),
            control(756., 108., " "),
            control(870., 35., "-"),
            control(911., 35., "+"),
        ])
}

impl Session {
    pub fn click(&mut self, size: [u32; 2], cursor: [f32; 2]) {
        let chart = ebbstreet_graphics::Chart::new(size[0], size[1]);
        for button in buttons() {
            let [x, y] = chart.point(button.x, button.y);
            let [r, b] = chart.point(button.x + button.w, button.y + button.h);
            if (x..r).contains(&cursor[0]) && (y..b).contains(&cursor[1]) {
                self.key(button.key);
                return;
            }
        }
    }
}
pub mod hud;
mod planner;
pub use planner::Planner;
