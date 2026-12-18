//! Open-ended estuary planning. Time only advances on explicit fixed steps.
mod replay;
mod settlement;
pub use replay::{Action, Order};
pub const SIZE: u32 = 128;
pub const MONTH: u32 = 50;
const WIDTH: usize = SIZE as usize;

#[repr(u8)]
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Empty,
    Road,
    Homes,
    Shops,
    Industry,
    Power,
    Park,
    Water,
    Bridge,
}

impl Kind {
    pub fn cost(self) -> u32 {
        match self {
            Self::Empty | Self::Water => 0,
            Self::Road => 5,
            Self::Homes => 20,
            Self::Shops => 25,
            Self::Industry => 30,
            Self::Power => 250,
            Self::Park => 15,
            Self::Bridge => 40,
        }
    }
    fn street(self) -> bool {
        matches!(self, Self::Road | Self::Bridge)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile {
    pub kind: Kind,
    pub level: u8,
    pub powered: bool,
    pub access: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Town {
    seed: u32,
    orders: Vec<Order>,
    money: i64,
    balance: i64,
    tax: u32,
    tick: u64,
    tiles: Vec<Tile>,
}

fn index(x: u32, y: u32) -> usize {
    (y * SIZE + x) as usize
}

/// Fixed visitation order, with no wrapping across map edges.
fn neighbors(i: usize) -> impl Iterator<Item = usize> {
    [
        i.checked_sub(WIDTH),
        (!i.is_multiple_of(WIDTH)).then_some(i.wrapping_sub(1)),
        (!(i + 1).is_multiple_of(WIDTH)).then_some(i + 1),
        (i + WIDTH < WIDTH * WIDTH).then_some(i + WIDTH),
    ]
    .into_iter()
    .flatten()
}

/// Mix two integers with fixed-width operations on every platform.
fn sample(seed: u32, key: u32) -> u32 {
    let n = seed.wrapping_add(key.wrapping_mul(0x9e37_79b9));
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    let n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
    n ^ (n >> 16)
}

impl Town {
    pub fn new(seed: u32) -> Self {
        let mut tiles = vec![Tile::default(); WIDTH * WIDTH];
        // Interpolate the western bank every sixteen rows. Anchor the starter
        // seed at (66,64) and widen the mouth below the central building site.
        let bank = |band: u32| 66 + sample(seed ^ 42, band.wrapping_sub(4)) % 10;
        for y in 0..SIZE {
            let (band, step) = (y / 16, y % 16);
            let west = (bank(band) * (16 - step) + bank(band + 1) * step) / 16;
            let width = 3 + y.saturating_sub(80) / 4;
            for x in west..west + width {
                tiles[index(x, y)].kind = Kind::Water;
            }
        }
        Self {
            seed,
            tick: 0,
            orders: Vec::new(),
            tiles,
            money: 5000,
            balance: 0,
            tax: 8,
        }
    }
    pub fn seed(&self) -> u32 {
        self.seed
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn balance(&self) -> i64 {
        self.balance
    }
    pub fn tax(&self) -> u32 {
        self.tax
    }
    pub fn set_tax(&mut self, rate: u32) -> Result<(), String> {
        if rate > 20 {
            return Err("Tax must be between 0 and 20 percent".into());
        }
        self.record(Action::Tax(rate))?;
        self.tax = rate;
        Ok(())
    }
    pub fn money(&self) -> i64 {
        self.money
    }
    pub fn tile(&self, x: u32, y: u32) -> Tile {
        if x >= SIZE || y >= SIZE {
            return Tile::default();
        }
        self.tiles[index(x, y)]
    }
    pub fn place(&mut self, x: u32, y: u32, kind: Kind) -> Result<(), String> {
        self.edit(x, y, kind)?;
        self.connect();
        Ok(())
    }

    fn edit(&mut self, x: u32, y: u32, kind: Kind) -> Result<(), String> {
        if x >= SIZE || y >= SIZE {
            return Err("Outside the map".into());
        }
        let i = index(x, y);
        let target = match (self.tiles[i].kind, kind) {
            (Kind::Empty | Kind::Water, Kind::Empty) => return Err("Nothing to clear".into()),
            (Kind::Bridge, Kind::Empty) => Kind::Water,
            (_, Kind::Empty) => Kind::Empty,
            (Kind::Water, Kind::Bridge) => Kind::Bridge,
            (_, Kind::Water) => return Err("Cannot build water".into()),
            (_, Kind::Bridge) => return Err("Place a bridge on water".into()),
            (Kind::Water, _) => return Err("Use a bridge to cross water".into()),
            (Kind::Empty, kind) => kind,
            _ => return Err("Clear the site first".into()),
        };
        let cost = i64::from(target.cost());
        if cost > 0 && cost > self.money {
            return Err("Insufficient funds".into());
        }
        self.record(Action::Place(x, y, kind))?;
        self.money -= cost;
        self.tiles[i] = Tile {
            kind: target,
            ..Tile::default()
        };
        Ok(())
    }

    fn connect(&mut self) {
        let mut frontier = Vec::new();
        for (i, t) in self.tiles.iter_mut().enumerate() {
            t.powered = t.kind == Kind::Power;
            t.access = false;
            if t.powered {
                frontier.push(i);
            }
        }
        while let Some(i) = frontier.pop() {
            for j in neighbors(i) {
                let t = &mut self.tiles[j];
                if t.kind.street() && !t.powered {
                    t.powered = true;
                    frontier.push(j);
                }
            }
        }
        for i in 0..self.tiles.len() {
            if self.tiles[i].kind.street() {
                for j in neighbors(i) {
                    self.tiles[j].access = true;
                    self.tiles[j].powered |= self.tiles[i].powered;
                }
            }
        }
    }

    pub fn advance(&mut self, ticks: u32) {
        let end = (self.tick + u64::from(ticks)).min(crate::MAX_TICKS);
        let month = u64::from(MONTH);
        let months = end / month - self.tick / month;
        for completed in 1..=months {
            if !self.settle() {
                // Between orders, only levels can influence next month's growth.
                // A fixed point repeats the same balance for every remaining month.
                self.money += self.balance * ((months - completed) as i64);
                break;
            }
        }
        self.tick = end;
    }

    fn capacity(&self, kind: Kind) -> u32 {
        self.tiles
            .iter()
            .filter(|t| t.kind == kind)
            .map(|t| u32::from(t.level))
            .sum()
    }

    pub fn population(&self) -> u32 {
        self.capacity(Kind::Homes) * 20
    }

    pub fn jobs(&self) -> u32 {
        10 * self.capacity(Kind::Shops) + 20 * self.capacity(Kind::Industry)
    }

    /// Signed pressure for homes, shops and industry, in that order.
    /// A settlement can attract its first sixty residents before jobs open.
    pub fn demand(&self) -> [i32; 3] {
        let p = self.population() as i32;
        let shops = 10 * self.capacity(Kind::Shops) as i32;
        let industry = 20 * self.capacity(Kind::Industry) as i32;
        let penalty = 10 * self.tax.saturating_sub(8) as i32;
        [
            (60 + 2 * (industry + shops), p),
            (p, 3 * shops),
            (p, 2 * industry),
        ]
        .map(|(target, supply)| {
            let gap = (target - supply) * 100 / target.max(supply).max(1);
            (gap - penalty).max(-100)
        })
    }

    /// The inspector and the simulation share the same next-month decision.
    fn forecast(&self, i: usize, [homes, shops, industry]: [i32; 3]) -> (u8, &'static str) {
        let t = self.tiles[i];
        let need = match t.kind {
            Kind::Homes => homes,
            Kind::Shops => shops,
            Kind::Industry => industry,
            Kind::Power => return (0, "Power station · supplies adjacent streets"),
            Kind::Park => return (0, "Park · buffers industrial noise"),
            Kind::Road | Kind::Bridge => {
                return (
                    0,
                    if t.powered {
                        "Powered street"
                    } else {
                        "Link this street to power"
                    },
                );
            }
            Kind::Empty => return (0, "Open land · ready to build"),
            Kind::Water => return (0, "Water · cross with a bridge"),
        };
        let decline = t.level.saturating_sub(1);
        if !t.access {
            return (decline, "Needs an adjacent road");
        }
        if !t.powered {
            return (decline, "Street needs power");
        }
        if self.tax >= 18 {
            return (decline, "Lower taxes to prevent departures");
        }
        if t.kind == Kind::Homes
            && t.level > 0
            && neighbors(i).any(|j| self.tiles[j].kind == Kind::Industry)
            && !neighbors(i).any(|j| self.tiles[j].kind == Kind::Park)
        {
            return (
                decline.max(1),
                "Add an adjacent park to buffer industrial noise",
            );
        }
        if t.level == 3 {
            return (3, "At capacity");
        }
        if need <= 0 {
            return (t.level, "Waiting for demand");
        }
        (t.level + 1, "Ready to grow")
    }

    pub fn inspect(&self, x: u32, y: u32) -> String {
        if x >= SIZE || y >= SIZE {
            return "Outside the map".into();
        }
        let i = index(x, y);
        let t = self.tiles[i];
        let (_, reason) = self.forecast(i, self.demand());
        if matches!(t.kind, Kind::Homes | Kind::Shops | Kind::Industry) {
            format!("{:?} · {}/3 · {reason}", t.kind, t.level)
        } else {
            reason.into()
        }
    }

    fn settle(&mut self) -> bool {
        let mut changed = false;
        let mut sites = Vec::new();
        let demand = self.demand();
        let projects = 3 + self.population() / 1000;
        let (mut homes, mut shops, mut industry) = (projects * 2, projects, projects);
        let mut upkeep = 0;
        let mut roads = 0_u32;
        for i in 0..self.tiles.len() {
            match self.tiles[i].kind {
                Kind::Power => upkeep += 4,
                Kind::Park => upkeep += 1,
                Kind::Road | Kind::Bridge => roads += 1,
                Kind::Empty | Kind::Water => (),
                _ => {
                    let level = self.forecast(i, demand).0;
                    let current = self.tiles[i].level;
                    if level > current {
                        sites.push((current, sample(self.seed, i as u32), i));
                    } else {
                        changed |= level < current;
                        self.tiles[i].level = level;
                    }
                }
            }
        }
        // Fill empty plots before densifying. Seeded site priority and then
        // cell index break ties without relying on input or draw order.
        sites.sort_unstable();
        for (_, _, i) in sites {
            let tile = &mut self.tiles[i];
            let slots = match tile.kind {
                Kind::Homes => &mut homes,
                Kind::Shops => &mut shops,
                _ => &mut industry,
            };
            if *slots > 0 {
                *slots -= 1;
                tile.level += 1;
                changed = true;
            }
        }
        upkeep += roads.div_ceil(4);
        let income = (self.population() + self.jobs() * 2) * self.tax / 100;
        self.balance = i64::from(income) - i64::from(upkeep);
        self.money += self.balance;
        changed
    }
}
