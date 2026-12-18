//! Shared native storage boundary. The caller chooses where to keep a save.
use ebbstreet_engine::{City, MAX_SAVE_BYTES};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

pub fn save_new(city: &City, path: &Path) -> io::Result<()> {
    let mut out = File::create_new(path)?;
    out.write_all(city.save().as_bytes())?;
    out.sync_all()
}

pub fn load(path: &Path) -> io::Result<City> {
    let mut text = String::new();
    File::open(path)?
        .take(MAX_SAVE_BYTES as u64 + 1)
        .read_to_string(&mut text)?;
    City::load(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
