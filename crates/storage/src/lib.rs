//! Shared native storage boundary. The caller chooses where to keep a save.
use ebbstreet_engine::{City, MAX_SAVE_BYTES, sandbox::Town};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

pub fn save_new(city: &City, path: &Path) -> io::Result<()> {
    write_new(&city.save(), path)
}

pub fn save_town_new(town: &Town, path: &Path) -> io::Result<()> {
    write_new(&town.save(), path)
}

fn write_new(text: &str, path: &Path) -> io::Result<()> {
    let mut out = File::create_new(path)?;
    out.write_all(text.as_bytes())?;
    out.sync_all()
}

pub fn load(path: &Path) -> io::Result<City> {
    City::load(&read_snapshot(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn load_town(path: &Path) -> io::Result<Town> {
    Town::load(&read_snapshot(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn read_snapshot(path: &Path) -> io::Result<String> {
    let mut text = String::new();
    File::open(path)?
        .take(MAX_SAVE_BYTES as u64 + 1)
        .read_to_string(&mut text)?;
    Ok(text)
}
