//! Versioned sandbox command log. The save stores decisions, never derived power or access.
use super::{Kind, MONTH, Town};
use crate::{MAX_ORDERS, MAX_SAVE_BYTES, MAX_TICKS};
use serde::{Deserialize, Serialize};

const VERSION: u32 = 1;
const RULES: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Place(u32, u32, Kind),
    Tax(u32),
}

pub type Order = (u64, Action);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Save<T> {
    sandbox: u32,
    rules: u32,
    seed: u32,
    tick: u64,
    orders: T,
    hash: u64,
}

impl Town {
    /// FNV-1a over the authoritative state. Derived connectivity and input history
    /// do not affect this regression check. It does not authenticate a save.
    pub fn hash(&self) -> u64 {
        let header = [
            u64::from(RULES),
            u64::from(self.seed),
            self.tick,
            self.money as u64,
            self.balance as u64,
            u64::from(self.tax),
        ];
        header
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .chain(self.tiles.iter().flat_map(|t| [t.kind as u8, t.level]))
            .fold(0xcbf2_9ce4_8422_2325, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
            })
    }

    pub fn commands(&self) -> &[Order] {
        &self.orders
    }

    pub(super) fn record(&mut self, action: Action) -> Result<(), String> {
        if self.orders.len() >= MAX_ORDERS {
            return Err("Town command history full".into());
        }
        self.orders.push((self.tick, action));
        Ok(())
    }

    pub fn replay(seed: u32, end: u64, orders: &[Order]) -> Result<Self, String> {
        if end > MAX_TICKS || orders.len() > MAX_ORDERS {
            return Err("Town replay exceeds limits".into());
        }
        let mut town = Town::new(seed);
        let mut edited = false;
        for &(at, action) in orders {
            if !(town.tick..=end).contains(&at) {
                return Err("Invalid command order".into());
            }
            // Site checks depend on terrain and treasury. Only settlement
            // consumes connectivity during replay, so flood once per batch.
            if edited && at / u64::from(MONTH) != town.tick / u64::from(MONTH) {
                town.connect();
                edited = false;
            }
            town.advance((at - town.tick) as u32);
            match action {
                Action::Place(x, y, kind) => {
                    town.edit(x, y, kind)?;
                    edited = true;
                }
                Action::Tax(rate) => town.set_tax(rate)?,
            }
        }
        if edited {
            town.connect();
        }
        town.advance((end - town.tick) as u32);
        Ok(town)
    }

    pub fn save(&self) -> String {
        serde_json::to_string(&Save {
            sandbox: VERSION,
            rules: RULES,
            seed: self.seed,
            tick: self.tick,
            orders: self.commands(),
            hash: self.hash(),
        })
        .expect("integer and enum fields have a JSON encoding")
    }

    pub fn load(text: &str) -> Result<Self, String> {
        if text.len() > MAX_SAVE_BYTES {
            return Err("Town save exceeds limit".into());
        }
        let save: Save<Vec<Order>> = serde_json::from_str(text).map_err(|_| "Invalid town save")?;
        if save.sandbox != VERSION || save.rules != RULES {
            return Err("Unsupported town or rules version".into());
        }
        let town = Self::replay(save.seed, save.tick, &save.orders)?;
        if town.hash() != save.hash {
            return Err("Town save does not match its command log".into());
        }
        Ok(town)
    }
}
