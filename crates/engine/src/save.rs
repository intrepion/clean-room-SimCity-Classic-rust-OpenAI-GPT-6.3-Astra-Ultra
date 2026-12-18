use super::{City, Error, MAX_SAVE_BYTES, RULES, Snapshot};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Save<T> {
    version: u32,
    rules: u64,
    city: T,
    hash: u64,
}

impl City {
    pub fn save(&self) -> String {
        serde_json::to_string(&Save {
            version: 1,
            rules: RULES,
            city: &self.state,
            hash: self.hash(),
        })
        .expect("city fields are JSON primitives, records and arrays")
    }

    pub fn load(text: &str) -> Result<Self, Error> {
        if text.len() > MAX_SAVE_BYTES {
            return Err(Error::Limit);
        }
        let save: Save<Snapshot> = serde_json::from_str(text).map_err(|_| Error::InvalidSave)?;
        if save.version != 1 || save.rules != RULES {
            return Err(Error::Version);
        }
        let city = Self { state: save.city };
        if city.hash() != save.hash {
            return Err(Error::InvalidSave);
        }
        if Self::replay(city.state.seed, city.tick(), city.commands())? != city {
            return Err(Error::InvalidReplay);
        }
        Ok(city)
    }
}
