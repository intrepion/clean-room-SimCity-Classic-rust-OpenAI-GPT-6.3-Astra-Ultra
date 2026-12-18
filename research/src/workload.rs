use crate::Result;
use ebbstreet_engine::{City, Command, Crossing};
use ebbstreet_research::RUNS;
use serde::{Deserialize, Serialize};
use std::{env, hint::black_box, process, time::Instant};

const SEED: u64 = 42;
pub const TICKS: u64 = 6000;
pub const WARMUPS: usize = 3;
pub const NAMES: &[&str] = &["simulate", "save", "load"];
const BATCH: usize = if cfg!(debug_assertions) { 8 } else { 128 };

#[derive(Serialize, Deserialize, PartialEq)]
pub struct Scenario {
    state_hash: String,
    save_bytes: usize,
    rules: u64,
    seed: u64,
    ticks: u64,
    loaves: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Series {
    pub name: String,
    pub operations: u32,
    pub batch_ns: [u64; RUNS],
}

struct Ferry {
    start: City,
    finish: City,
    saved: String,
}

impl Ferry {
    fn new() -> Self {
        let mut start = City::new(SEED);
        start
            .apply(Command::Build(Crossing::Ferry))
            .expect("valid opening move");
        let mut finish = start.clone();
        finish.advance(TICKS);
        Self {
            start,
            saved: finish.save(),
            finish,
        }
    }

    fn measure(&self, name: &str) -> Result<u64> {
        let elapsed = match name {
            "simulate" => {
                let mut cities = vec![self.start.clone(); BATCH];
                let timer = Instant::now();
                for city in &mut cities {
                    black_box(city).advance(black_box(TICKS));
                }
                let elapsed = timer.elapsed();
                if cities.iter().any(|city| city != &self.finish) {
                    return Err("simulation diverged".into());
                }
                elapsed
            }
            "save" => {
                let mut saves = Vec::with_capacity(BATCH);
                let timer = Instant::now();
                for _ in 0..BATCH {
                    saves.push(black_box(&self.finish).save());
                }
                let elapsed = timer.elapsed();
                if saves.iter().any(|s| s != &self.saved) {
                    return Err("save diverged".into());
                }
                elapsed
            }
            "load" => {
                let mut cities = Vec::with_capacity(BATCH);
                let timer = Instant::now();
                for _ in 0..BATCH {
                    cities.push(City::load(black_box(&self.saved))?);
                }
                let elapsed = timer.elapsed();
                if cities.iter().any(|city| city != &self.finish) {
                    return Err("load diverged".into());
                }
                elapsed
            }
            _ => return Err("unsupported workload".into()),
        };
        Ok(elapsed.as_nanos().try_into()?)
    }
}

// Worker startup, fixture preparation and correctness checks are outside the timed region.
pub fn worker(name: &str) -> Result<()> {
    let fixture = Ferry::new();
    for _ in 0..WARMUPS {
        fixture.measure(name)?;
    }
    println!(
        "{}",
        serde_json::to_string(&(fixture.measure(name)?, fixture.finish.hash()))?
    );
    Ok(())
}

#[derive(Serialize, Deserialize)]
pub struct Samples {
    pub scenario: Scenario,
    pub series: Vec<Series>,
    pub order: Vec<Vec<String>>,
}

pub fn collect(names: &[&str]) -> Result<Samples> {
    let workload = Ferry::new();
    let scenario = Scenario {
        state_hash: format!("{:016x}", workload.finish.hash()),
        seed: SEED,
        rules: ebbstreet_engine::RULES,
        save_bytes: workload.saved.len(),
        ticks: TICKS,
        loaves: workload.finish.loaves(),
    };
    let mut series = names
        .iter()
        .map(|name| Series {
            name: name.to_string(),
            operations: BATCH as u32,
            batch_ns: [0; RUNS],
        })
        .collect::<Vec<_>>();
    let binary = env::current_exe()?;
    let mut order = Vec::with_capacity(RUNS);
    for round in 0..RUNS {
        order.push(series.iter().map(|s| s.name.clone()).collect());
        for entry in &mut series {
            let child = process::Command::new(&binary)
                .args(["worker", &entry.name])
                .output()?;
            if !child.status.success() {
                return Err(format!(
                    "{} worker failed: {}",
                    entry.name,
                    String::from_utf8_lossy(&child.stderr)
                )
                .into());
            }
            let (ns, hash): (u64, u64) = serde_json::from_slice(&child.stdout)?;
            if hash != workload.finish.hash() {
                return Err("worker state hash differs from reference".into());
            }
            entry.batch_ns[round] = ns;
        }
        series.rotate_left(1);
    }
    Ok(Samples {
        scenario,
        series,
        order,
    })
}

impl Series {
    pub fn summary(&self) -> Result<ebbstreet_research::Summary> {
        ebbstreet_research::summarize(&self.batch_ns, self.operations)
            .ok_or_else(|| "invalid batch count or duration".into())
    }
}
