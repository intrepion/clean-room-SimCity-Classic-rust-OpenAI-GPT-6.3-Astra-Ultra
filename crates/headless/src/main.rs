use ebbstreet_engine::{City, Command, Crossing, Order, sandbox::Town};
use std::error::Error;
use std::path::Path;

const USAGE: &str = "usage: ebbstreet-headless (starter | town FILE | run SEED TICKS [TICK:ACTION ...] | replay FILE) [--save NEW_FILE]";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn order(text: &str) -> Result<Order> {
    let (at, action) = text.split_once(':').ok_or("expected tick:action")?;
    let command = match action {
        "lane" => Command::Build(Crossing::Lane),
        "ferry" => Command::Build(Crossing::Ferry),
        "causeway" => Command::Build(Crossing::Causeway),
        "bridge" => Command::Build(Crossing::Bridge),
        "homes" => Command::Homes,
        _ => return Err("unknown action".into()),
    };
    Ok((at.parse()?, command))
}

fn report_town(town: &Town, destination: Option<&Path>) -> Result<()> {
    if let Some(path) = destination {
        ebbstreet_storage::save_town_new(town, path)?;
    }
    println!(
        "tick={} residents={} jobs={} coins={} hash={:016x}",
        town.tick(),
        town.population(),
        town.jobs(),
        town.money(),
        town.hash()
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (input, destination) = match args.as_slice() {
        [input @ .., flag, path] if flag == "--save" => (input, Some(Path::new(path))),
        input => (input, None),
    };
    let city = match input {
        [mode] if mode == "starter" => return report_town(&Town::settled(), destination),
        [mode, seed, ticks, commands @ ..] if mode == "run" => {
            let orders = commands
                .iter()
                .map(|s| order(s))
                .collect::<Result<Vec<_>>>()?;
            City::replay(seed.parse()?, ticks.parse()?, &orders)?
        }
        [mode, file] if mode == "town" => {
            let town = ebbstreet_storage::load_town(Path::new(file))?;
            return report_town(&town, destination);
        }
        [mode, file] if mode == "replay" => ebbstreet_storage::load(Path::new(file))?,
        _ => return Err(USAGE.into()),
    };
    if let Some(path) = destination {
        ebbstreet_storage::save_new(&city, path)?;
    }
    println!(
        "tick={} tide={:?} crossing={:?} homes={} coins={} flour={} loaves={} shifts={} status={:?} hash={:016x}",
        city.tick(),
        city.tide(),
        city.crossing(),
        city.homes(),
        city.money(),
        city.flour(),
        city.loaves(),
        city.shifts(),
        city.status(),
        city.hash()
    );
    Ok(())
}
