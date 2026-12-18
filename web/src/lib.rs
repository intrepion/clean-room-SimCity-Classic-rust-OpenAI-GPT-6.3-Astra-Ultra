//! The browser schedules steps. The shared engine owns all game decisions.
mod town;
use ebbstreet_engine::{City, Command, Crossing, DEADLINE, HOMES_COST, SHIFT_TICKS, Tide};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Game(City);

#[wasm_bindgen]
impl Game {
    pub fn start() -> Game {
        Game(City::new(42))
    }

    pub fn advance(&mut self, steps: u32) {
        // The challenge deadline is a hard stop even if a slow frame requested more ticks.
        let mut count = u64::from(steps);
        if self.0.tick() < DEADLINE {
            count = count.min(DEADLINE - self.0.tick());
        }
        self.0.advance(count);
    }

    pub fn remaining(&self) -> u32 {
        (SHIFT_TICKS - self.0.tick() % SHIFT_TICKS) as u32
    }

    pub fn high(&self) -> bool {
        self.0.tide() == Tide::High
    }
}

#[wasm_bindgen]
pub struct Chart(ebbstreet_graphics::Canvas);

#[wasm_bindgen]
impl Chart {
    pub async fn open(canvas: web_sys::HtmlCanvasElement) -> Result<Chart, String> {
        ebbstreet_graphics::Canvas::new(canvas).await.map(Chart)
    }

    pub fn draw(&mut self, game: &Game, seconds: f32) -> Result<(), String> {
        self.0.draw(&game.0, seconds)
    }
}

fn plan(name: &str) -> Result<Command, String> {
    Ok(match name {
        "ferry" => Command::Build(Crossing::Ferry),
        "bridge" => Command::Build(Crossing::Bridge),
        "causeway" => Command::Build(Crossing::Causeway),
        "lane" => Command::Build(Crossing::Lane),
        "homes" => Command::Homes,
        _ => return Err("Unknown harbor plan".into()),
    })
}

#[wasm_bindgen]
impl Game {
    pub fn cost(name: &str) -> Result<u32, String> {
        Ok(match plan(name)? {
            Command::Build(crossing) => crossing.cost(),
            Command::Homes => HOMES_COST,
        })
    }

    pub fn built(&self, name: &str) -> Result<bool, String> {
        Ok(match plan(name)? {
            Command::Build(crossing) => crossing == self.0.crossing(),
            Command::Homes => self.0.homes(),
        })
    }

    /// The returned game is an independent city until the player commits it.
    pub fn preview(&self, name: &str) -> Result<Game, String> {
        self.0
            .preview(plan(name)?)
            .map(Game)
            .map_err(|e| e.to_string())
    }

    pub fn workers(&self, high: bool) -> u32 {
        self.0
            .forecast(if high { Tide::High } else { Tide::Low })
            .workers
    }

    pub fn delivery(&self) -> u32 {
        self.0.forecast(Tide::High).delivery
    }

    pub fn upkeep(&self) -> u32 {
        self.0.forecast(self.0.tide()).upkeep
    }

    pub fn money(&self) -> i64 {
        self.0.money()
    }

    pub fn flour(&self) -> u32 {
        self.0.flour()
    }

    pub fn loaves(&self) -> u64 {
        self.0.loaves()
    }

    pub fn tick(&self) -> u64 {
        self.0.tick()
    }
}

#[wasm_bindgen]
impl Game {
    pub fn shifts(&self) -> u64 {
        self.0.shifts()
    }

    pub fn cycle(&self) -> u64 {
        self.0.tick() / (SHIFT_TICKS * 2) + 1
    }

    pub fn result(&self) -> Option<bool> {
        match self.0.status() {
            ebbstreet_engine::Status::Playing => None,
            ebbstreet_engine::Status::Won => Some(true),
            ebbstreet_engine::Status::Lost => Some(false),
        }
    }
}

#[wasm_bindgen]
impl Game {
    pub fn save(&self) -> String {
        self.0.save()
    }

    pub fn load(text: &str) -> Result<Game, String> {
        City::load(text)
            .map(Game)
            .map_err(|error| error.to_string())
    }

    pub fn hash(&self) -> String {
        format!("{:016x}", self.0.hash())
    }
}
