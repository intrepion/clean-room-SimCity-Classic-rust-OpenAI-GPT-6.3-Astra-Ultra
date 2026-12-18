//! Deterministic rules for Bellwether Cut. The caller decides when to advance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Playing,
    Won,
    Lost,
}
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Crossing {
    Lane,
    Ferry,
    Causeway,
    Bridge,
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Build(Crossing),
    Homes,
}
pub const HOMES_COST: u32 = 50;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyBuilt,
    Funds,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct City {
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
            status: Status::Playing,
            homes: false,
            crossing: Crossing::Lane,
            seed,
            tick: 0,
            money: 70,
            flour: 6,
            loaves: 0,
            shifts: 0,
        }
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn homes(&self) -> bool {
        self.homes
    }
    pub fn crossing(&self) -> Crossing {
        self.crossing
    }
    pub fn preview(&self, command: Command) -> Result<Self, Error> {
        let mut trial = self.clone();
        trial.apply(command)?;
        Ok(trial)
    }
    pub fn apply(&mut self, command: Command) -> Result<(), Error> {
        match command {
            Command::Homes => {
                if self.homes {
                    return Err(Error::AlreadyBuilt);
                }
                if self.money < i64::from(HOMES_COST) {
                    return Err(Error::Funds);
                }
                self.homes = true;
                self.money -= i64::from(HOMES_COST);
            }
            Command::Build(crossing) => {
                if self.crossing == crossing {
                    return Err(Error::AlreadyBuilt);
                }
                let cost = i64::from(crossing.cost());
                if cost > 0 && cost > self.money {
                    return Err(Error::Funds);
                }
                self.money -= cost;
                self.crossing = crossing;
            }
        }
        Ok(())
    }
    pub fn money(&self) -> i64 {
        self.money
    }
    pub fn flour(&self) -> u32 {
        self.flour
    }
    pub fn loaves(&self) -> u64 {
        self.loaves
    }
    pub fn shifts(&self) -> u64 {
        self.shifts
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn tide(&self) -> Tide {
        if (self.tick / SHIFT_TICKS).is_multiple_of(2) {
            Tide::Low
        } else {
            Tide::High
        }
    }
    pub fn forecast(&self, tide: Tide) -> Forecast {
        let cycle = self.tick / (SHIFT_TICKS * 2);
        // Counter-based, so preview calls cannot consume randomness.
        let mut x = self
            .seed
            .wrapping_add(cycle.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let delivery = if tide == Tide::High && self.crossing != Crossing::Causeway {
            12 + ((x ^ (x >> 31)) % 5) as u32
        } else {
            0
        };
        let (high, upkeep) = match self.crossing {
            Crossing::Lane => (0, 2),
            Crossing::Ferry => (4, 5),
            Crossing::Causeway => (6, 2),
            Crossing::Bridge => (6, 3),
        };
        Forecast {
            delivery,
            workers: (if tide == Tide::Low { 6 } else { high }) + 3 * u32::from(self.homes),
            upkeep,
        }
    }
    pub fn step(&mut self) {
        if (self.tick + 1).is_multiple_of(SHIFT_TICKS) {
            let plan = self.forecast(self.tide());
            self.flour = self.flour.saturating_add(plan.delivery);
            let output = plan.workers.min(self.flour);
            self.flour -= output;
            self.loaves += u64::from(output);
            self.shifts += u64::from(output > 0);
            self.money += i64::from(output) - i64::from(plan.upkeep);
        }
        self.tick += 1;
        if self.tick == DEADLINE {
            self.status = if self.shifts >= 16 && self.loaves >= 100 && self.money >= 0 {
                Status::Won
            } else {
                Status::Lost
            };
        }
    }
    pub fn advance(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.step();
        }
    }
}
