//! Deterministic rules for Bellwether Cut. The caller decides when to advance.
pub mod sandbox;
mod save;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Playing = 0,
    Won = 1,
    Lost = 2,
}
pub const MAX_SAVE_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_TICKS: u64 = 100_000_000;
pub const MAX_ORDERS: usize = 65_536;
pub const RULES: u64 = 1;
pub const DEADLINE: u64 = 6000;
pub const SHIFT_TICKS: u64 = 300;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tide {
    Low,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forecast {
    pub workers: u32,
    pub upkeep: u32,
    pub delivery: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Crossing {
    Lane = 0,
    Ferry = 1,
    Causeway = 2,
    Bridge = 3,
}

impl Crossing {
    pub fn cost(self) -> u32 {
        match self {
            Self::Lane => 0,
            Self::Ferry => 16,
            Self::Causeway => 10,
            Self::Bridge => 100,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Build(Crossing),
    Homes,
}
pub const HOMES_COST: u32 = 50;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyBuilt,
    Funds,
    InvalidReplay,
    InvalidSave,
    Version,
    Limit,
}
pub type Order = (u64, Command);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::AlreadyBuilt => "Already built",
            Self::Funds => "Insufficient funds",
            Self::InvalidReplay => "Invalid command history",
            Self::Limit => "City exceeds scenario limits",
            Self::Version => "Unsupported save or rules version",
            Self::InvalidSave => "Invalid city save",
        })
    }
}
impl std::error::Error for Error {}

/// A validated city. Only the private snapshot can be deserialized directly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct City {
    state: Snapshot,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    commands: Vec<Order>,
    crossing: Crossing,
    homes: bool,
    status: Status,
    seed: u64,
    tick: u64,
    money: i64,
    flour: u32,
    loaves: u64,
    shifts: u64,
}

impl City {
    pub fn new(seed: u64) -> Self {
        Self {
            state: Snapshot {
                commands: Vec::new(),
                status: Status::Playing,
                homes: false,
                crossing: Crossing::Lane,
                seed,
                tick: 0,
                money: 70,
                flour: 6,
                loaves: 0,
                shifts: 0,
            },
        }
    }

    /// FNV-1a over the versioned little-endian state. Not a security boundary.
    pub fn hash(&self) -> u64 {
        [
            RULES,
            self.state.seed,
            self.state.tick,
            self.state.crossing as u64,
            u64::from(self.state.homes),
            self.state.money as u64,
            u64::from(self.state.flour),
            self.state.loaves,
            self.state.shifts,
            self.state.status as u64,
        ]
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .fold(0xcbf2_9ce4_8422_2325, |hash, b| {
            (hash ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
    }

    pub fn status(&self) -> Status {
        self.state.status
    }

    pub fn homes(&self) -> bool {
        self.state.homes
    }

    pub fn crossing(&self) -> Crossing {
        self.state.crossing
    }

    pub fn preview(&self, command: Command) -> Result<Self, Error> {
        let mut trial = self.clone();
        trial.apply(command)?;
        Ok(trial)
    }

    pub fn apply(&mut self, command: Command) -> Result<(), Error> {
        if self.state.commands.len() >= MAX_ORDERS {
            return Err(Error::Limit);
        }
        match command {
            Command::Homes => {
                if self.state.homes {
                    return Err(Error::AlreadyBuilt);
                }
                if self.state.money < i64::from(HOMES_COST) {
                    return Err(Error::Funds);
                }
                self.state.homes = true;
                self.state.money -= i64::from(HOMES_COST);
            }
            Command::Build(crossing) => {
                if self.state.crossing == crossing {
                    return Err(Error::AlreadyBuilt);
                }
                let cost = i64::from(crossing.cost());
                if cost > 0 && cost > self.state.money {
                    return Err(Error::Funds);
                }
                self.state.money -= cost;
                self.state.crossing = crossing;
            }
        }
        self.state.commands.push((self.state.tick, command));
        Ok(())
    }

    pub fn commands(&self) -> &[Order] {
        &self.state.commands
    }

    pub fn replay(seed: u64, end: u64, orders: &[Order]) -> Result<Self, Error> {
        if end > MAX_TICKS || orders.len() > MAX_ORDERS {
            return Err(Error::Limit);
        }
        let mut city = Self::new(seed);
        for &(at, command) in orders {
            if !(city.state.tick..=end).contains(&at) {
                return Err(Error::InvalidReplay);
            }
            city.advance(at - city.state.tick);
            city.apply(command)?;
        }
        city.advance(end - city.state.tick);
        Ok(city)
    }

    pub fn money(&self) -> i64 {
        self.state.money
    }

    pub fn flour(&self) -> u32 {
        self.state.flour
    }

    pub fn loaves(&self) -> u64 {
        self.state.loaves
    }

    pub fn shifts(&self) -> u64 {
        self.state.shifts
    }

    pub fn tick(&self) -> u64 {
        self.state.tick
    }

    pub fn tide(&self) -> Tide {
        if (self.state.tick / SHIFT_TICKS).is_multiple_of(2) {
            Tide::Low
        } else {
            Tide::High
        }
    }

    pub fn forecast(&self, tide: Tide) -> Forecast {
        let cycle = self.state.tick / (SHIFT_TICKS * 2);
        // Counter-based, so preview calls cannot consume randomness.
        let mut x = self
            .state
            .seed
            .wrapping_add(cycle.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let delivery = if tide == Tide::High && self.state.crossing != Crossing::Causeway {
            12 + ((x ^ (x >> 31)) % 5) as u32
        } else {
            0
        };
        let (high, upkeep) = match self.state.crossing {
            Crossing::Lane => (0, 2),
            Crossing::Ferry => (4, 5),
            Crossing::Causeway => (6, 2),
            Crossing::Bridge => (6, 3),
        };
        Forecast {
            delivery,
            workers: (if tide == Tide::Low { 6 } else { high }) + 3 * u32::from(self.state.homes),
            upkeep,
        }
    }

    pub fn step(&mut self) {
        if self.state.tick == MAX_TICKS {
            return;
        }
        if (self.state.tick + 1).is_multiple_of(SHIFT_TICKS) {
            let plan = self.forecast(self.tide());
            self.state.flour = self.state.flour.saturating_add(plan.delivery);
            let output = plan.workers.min(self.state.flour);
            self.state.flour -= output;
            self.state.loaves += u64::from(output);
            self.state.shifts += u64::from(output > 0);
            self.state.money += i64::from(output) - i64::from(plan.upkeep);
        }
        self.state.tick += 1;
        if self.state.tick == DEADLINE {
            self.state.status =
                if self.state.shifts >= 16 && self.state.loaves >= 100 && self.state.money >= 0 {
                    Status::Won
                } else {
                    Status::Lost
                };
        }
    }

    pub fn advance(&mut self, ticks: u64) {
        for _ in 0..ticks.min(MAX_TICKS.saturating_sub(self.state.tick)) {
            self.step();
        }
    }
}
