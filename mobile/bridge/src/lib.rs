//! One city per app process. Only the adapters at the bottom touch foreign memory.
use ebbstreet_engine::{City, Command, Crossing, MAX_TICKS, Tide};
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString, c_char},
    sync::{LazyLock, Mutex},
};

static CITY: LazyLock<Mutex<City>> = LazyLock::new(|| Mutex::new(City::new(42)));

fn snapshot(city: &City) -> Value {
    let high = city.forecast(Tide::High);
    json!({
        "abi": 1,
        "costs": {
            "lane": Crossing::Lane.cost(), "ferry": Crossing::Ferry.cost(),
            "causeway": Crossing::Causeway.cost(), "bridge": Crossing::Bridge.cost(),
            "homes": ebbstreet_engine::HOMES_COST
        },
        "tick":city.tick(),"money":city.money(),"flour":city.flour(),
        "loaves":city.loaves(),"shifts":city.shifts(),"homes":city.homes(),
        "low":city.forecast(Tide::Low).workers, "high":high.workers,
        "delivery":high.delivery, "upkeep":high.upkeep, "crossing":city.crossing(),
        "tide":format!("{:?}",city.tide()), "status":city.status(),
        "hash":format!("{:016x}",city.hash()),
    })
}

fn execute(city: &mut City, input: &str) -> Result<Value, String> {
    match input {
        "new" => *city = City::new(42),
        "state" => {}
        "save" => {
            let mut reply = snapshot(city);
            reply["save"] = city.save().into();
            return Ok(reply);
        }
        data if data.starts_with("load ") => {
            *city = City::load(&data[5..]).map_err(|e| e.to_string())?;
        }
        action if action.starts_with("advance ") => {
            let ticks = action[8..]
                .parse::<u64>()
                .map_err(|_| "Invalid step count")?;
            if ticks > MAX_TICKS - city.tick() {
                return Err("Step limit exceeded".into());
            }
            city.advance(ticks);
        }
        action => {
            let preview = action.strip_prefix("preview ");
            let plan = match preview.unwrap_or(action) {
                "lane" => Command::Build(Crossing::Lane),
                "ferry" => Command::Build(Crossing::Ferry),
                "causeway" => Command::Build(Crossing::Causeway),
                "bridge" => Command::Build(Crossing::Bridge),
                "homes" => Command::Homes,
                _ => return Err("Unknown action".into()),
            };
            if preview.is_some() {
                return city
                    .preview(plan)
                    .map(|c| snapshot(&c))
                    .map_err(|e| e.to_string());
            }
            city.apply(plan).map_err(|e| e.to_string())?;
        }
    }
    Ok(snapshot(city))
}
fn command(input: &str) -> String {
    let mut city = CITY.lock().expect("city unavailable");
    execute(&mut city, input)
        .unwrap_or_else(|message| {
            let mut reply = snapshot(&city);
            reply["error"] = message.into();
            reply
        })
        .to_string()
}

/// Run a single command. Returns null on an invalid pointer argument or internal panic.
/// # Safety
/// A non-null input must point at a readable, NUL-terminated string for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ebb_command(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    std::panic::catch_unwind(|| {
        // SAFETY: the caller retains the input until the call returns.
        let text = unsafe { CStr::from_ptr(input) }.to_str().unwrap_or("");
        CString::new(command(text))
            .expect("JSON escapes nul")
            .into_raw()
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Release a command result.
/// # Safety
/// Pass null or an unmodified, live result of ebb_command exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ebb_free(output: *mut c_char) {
    if !output.is_null() {
        // SAFETY: ownership of an allocation from into_raw is returned by the caller.
        drop(unsafe { CString::from_raw(output) });
    }
}

thread_local! {
    static RENDERER:std::cell::RefCell<Option<ebbstreet_graphics::Readback>>=
        std::cell::RefCell::new(ebbstreet_graphics::Readback::new().ok());
}

fn frame() -> Option<Vec<u8>> {
    let city = CITY.lock().ok()?.clone();
    RENDERER.with_borrow_mut(|slot| {
        slot.as_mut()?
            .rgba(&city, (city.tick() % 36_000) as f32 / 10.)
            .ok()
    })
}

/// Write an opaque 960 x 600 chart, without touching memory on failure.
/// # Safety
/// A non-null output pointer must identify an exclusively writable buffer of at least capacity bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ebb_rgba(out: *mut u8, capacity: usize) -> i32 {
    const SIZE: usize = 960 * 600 * 4;
    if out.is_null() || capacity < SIZE {
        return 0;
    }
    let Ok(Some(bytes)) = std::panic::catch_unwind(frame) else {
        return 0;
    };
    if bytes.len() != SIZE {
        return 0;
    }
    // SAFETY: buffer sizes checked above. Rust allocated bytes separately from caller storage.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, SIZE);
    }
    1
}

#[cfg(any(target_os = "android", target_os = "linux"))]
mod android;
