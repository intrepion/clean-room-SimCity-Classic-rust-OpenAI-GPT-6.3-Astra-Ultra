//! Browser input uses map coordinates. All rules and saves live in the engine.
use super::Chart;
use ebbstreet_engine::sandbox::{Kind, Town};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Sandbox(Town);

fn project(tool: &str) -> Result<Kind, String> {
    Ok(match tool {
        "Road" => Kind::Road,
        "Bridge" => Kind::Bridge,
        "Homes" => Kind::Homes,
        "Shops" => Kind::Shops,
        "Industry" => Kind::Industry,
        "Park" => Kind::Park,
        "Power" => Kind::Power,
        "Clear" => Kind::Empty,
        _ => return Err("Select a building tool".into()),
    })
}

#[wasm_bindgen]
impl Sandbox {
    pub fn start() -> Sandbox {
        Sandbox(Town::settled())
    }

    pub fn empty(seed: u32) -> Sandbox {
        Sandbox(Town::new(seed))
    }

    pub fn place(&mut self, x: u32, y: u32, tool: &str) -> Result<(), String> {
        self.0.place(x, y, project(tool)?)
    }

    pub fn inspect(&self, x: u32, y: u32) -> String {
        self.0.inspect(x, y)
    }

    pub fn advance(&mut self, steps: u32) {
        self.0.advance(steps);
    }

    pub fn money(&self) -> i64 {
        self.0.money()
    }

    pub fn population(&self) -> u32 {
        self.0.population()
    }
}

#[wasm_bindgen]
impl Chart {
    pub fn town(
        &mut self,
        game: &Sandbox,
        left: u32,
        top: u32,
        cols: u32,
        seconds: f32,
    ) -> Result<(), String> {
        self.0.draw_town(&game.0, left, top, cols, seconds)
    }
}

#[wasm_bindgen]
impl Sandbox {
    pub fn cost(tool: &str) -> Result<u32, String> {
        Ok(project(tool)?.cost())
    }

    pub fn tick(&self) -> u64 {
        self.0.tick()
    }

    pub fn jobs(&self) -> u32 {
        self.0.jobs()
    }

    pub fn tax(&self) -> u32 {
        self.0.tax()
    }

    pub fn set_tax(&mut self, rate: u32) -> Result<(), String> {
        self.0.set_tax(rate)
    }

    pub fn balance(&self) -> i64 {
        self.0.balance()
    }

    pub fn demand(&self) -> Vec<i32> {
        self.0.demand().to_vec()
    }
}

#[wasm_bindgen]
impl Sandbox {
    pub fn save(&self) -> String {
        self.0.save()
    }

    pub fn load(text: &str) -> Result<Sandbox, String> {
        Town::load(text).map(Sandbox)
    }

    pub fn hash(&self) -> String {
        format!("{:016x}", self.0.hash())
    }
}
