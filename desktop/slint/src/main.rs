use ebbstreet_engine::{City, Command, Crossing, MAX_TICKS};
use std::path::Path;

fn options() -> Result<(City, Option<u64>), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match &args[..] {
        [] => Ok((City::new(42), None)),
        [mode, path] if mode == "--load" => Ok((
            ebbstreet_storage::load(Path::new(path)).map_err(|e| e.to_string())?,
            None,
        )),
        [mode, n] if mode == "--replay" => {
            let n = n
                .parse::<u64>()
                .ok()
                .filter(|v| (1..=MAX_TICKS).contains(v))
                .ok_or("Invalid replay length")?;
            let mut c = City::new(42);
            c.apply(Command::Build(Crossing::Ferry))
                .map_err(|e| e.to_string())?;
            Ok((c, Some(n)))
        }
        _ => Err("Usage: ebbstreet-slint [--load PATH | --replay TICKS]".into()),
    }
}

use ebbstreet_graphics::Readback;
use slint::{
    ComponentHandle, Image, RenderingState, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};
slint::include_modules!();

use ebbstreet_engine::{HOMES_COST, SHIFT_TICKS, Status, Tide};
use ebbstreet_slint::Planner;

fn update(ui: &HarborWindow, planner: &Planner) {
    let city = &planner.city;
    ui.set_coins(city.money().to_string().into());
    let high = city.forecast(Tide::High);
    ui.set_high(high.workers.to_string().into());
    ui.set_low(city.forecast(Tide::Low).workers.to_string().into());
    ui.set_delivery(high.delivery.to_string().into());
    ui.set_cost(high.upkeep.to_string().into());
    ui.set_tide(
        if city.tide() == Tide::High {
            "High tide"
        } else {
            "Low tide"
        }
        .into(),
    );
    ui.set_remaining(
        (SHIFT_TICKS - city.tick() % SHIFT_TICKS)
            .div_ceil(10)
            .to_string()
            .into(),
    );
    ui.set_loaves(city.loaves().to_string().into());
    ui.set_shifts(city.shifts().to_string().into());
    ui.set_cycle((city.tick() / (SHIFT_TICKS * 2) + 1).to_string().into());
    ui.set_flour(city.flour().to_string().into());
    ui.set_build(
        match city.crossing() {
            Crossing::Lane => "lane",
            Crossing::Ferry => "ferry",
            Crossing::Causeway => "causeway",
            Crossing::Bridge => "bridge",
        }
        .into(),
    );
    ui.set_east(city.homes());
    ui.set_playback(
        format!(
            "{}  {}×",
            if planner.playing { "Pause" } else { "Play" },
            planner.speed
        )
        .into(),
    );
    ui.set_advice(
        match city.status() {
            _ if !planner.message.is_empty() => planner.message.as_str(),
            Status::Won => "Contract met! Keep playing or try another crossing.",
            Status::Lost => "Contract missed. Start a new city to try again.",
            Status::Playing if high.delivery == 0 => {
                "The causeway blocks flour deliveries. Reopen the channel."
            }
            Status::Playing if high.workers == 0 => {
                "High tide cuts off the bakers. Fund a ferry or east-bank homes."
            }
            Status::Playing if !planner.playing => "Press Space to play. Keep both shifts staffed.",
            Status::Playing => "Bakers can reach the ovens at both tides.",
        }
        .into(),
    );
}
fn prices(ui: &HarborWindow) {
    let price = |n: u32| slint::SharedString::from(format!("{n} coins"));
    ui.set_ferry_price(price(Crossing::Ferry.cost()));
    ui.set_fill_price(price(Crossing::Causeway.cost()));
    ui.set_bridge_price(price(Crossing::Bridge.cost()));
    ui.set_homes_price(price(HOMES_COST));
}

fn connect(ui: &HarborWindow, city: City) -> Rc<RefCell<Planner>> {
    prices(ui);
    let planner = Rc::new(RefCell::new(Planner::new(city)));
    let actions = Rc::clone(&planner);
    let weak = ui.as_weak();
    ui.on_choose(move |key| {
        if let Some(window) = weak.upgrade() {
            let mut state = actions.borrow_mut();
            state.select(&key.to_ascii_lowercase());
            update(&window, &state);
        }
    });
    update(ui, &planner.borrow());
    planner
}

fn refresh(
    window: &HarborWindow,
    renderer: &mut Readback,
    city: &City,
    seconds: f32,
) -> Result<(), String> {
    #[cfg(feature = "diagnostics")]
    let start = Instant::now();
    let bytes = renderer.rgba(city, seconds)?;
    #[cfg(feature = "diagnostics")]
    let mapped = Instant::now();
    let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&bytes, 960, 600);
    window.set_chart(Image::from_rgba8(pixels));
    #[cfg(feature = "diagnostics")]
    eprintln!(
        "chart,{},{},{},{}",
        city.tick(),
        (mapped - start).as_nanos(),
        mapped.elapsed().as_nanos(),
        bytes.len()
    );
    Ok(())
}

fn main() -> Result<(), String> {
    let (mut city, replay) = options()?;
    let mut renderer = Readback::new()?;
    let ui = HarborWindow::new().map_err(|e| e.to_string())?;
    let weak = ui.as_weak();
    let timer = Timer::default();
    if let Some(target) = replay {
        // Queue the next chart only after FemtoVG has rendered this one.
        let rendered = Rc::new(Cell::new(false));
        let flag = rendered.clone();
        ui.window()
            .set_rendering_notifier(move |state, _| {
                if let RenderingState::AfterRendering = state {
                    flag.set(true);
                }
            })
            .map_err(|e| e.to_string())?;
        prices(&ui);
        ui.set_replay(true);
        city.step();
        let mut planner = Planner::new(city);
        planner.message = "Ferry replay in progress".into();
        update(&ui, &planner);
        refresh(&ui, &mut renderer, &planner.city, 0.1)?;
        let result = Rc::new(RefCell::new(Err("Replay interrupted".to_owned())));
        let outcome = result.clone();
        let mut done = false;
        timer.start(TimerMode::Repeated, Duration::from_millis(1), move || {
            if done || !rendered.replace(false) {
                return;
            }
            let Some(window) = weak.upgrade() else { return };
            if planner.city.tick() >= target {
                #[cfg(feature = "diagnostics")]
                if let Ok(path) = std::env::var("EBBSTREET_SLINT_CAPTURE")
                    && let Err(e) = capture(&window, &path)
                {
                    eprintln!("Snapshot failed: {e}");
                }
                println!(
                    "ticks={} hash={:016x}",
                    planner.city.tick(),
                    planner.city.hash()
                );
                *outcome.borrow_mut() = Ok(());
            } else {
                planner.city.step();
                update(&window, &planner);
                match refresh(
                    &window,
                    &mut renderer,
                    &planner.city,
                    planner.city.tick() as f32 / 10.,
                ) {
                    Ok(()) => return,
                    Err(e) => *outcome.borrow_mut() = Err(e),
                }
            }
            done = true;
            let _ = slint::quit_event_loop();
        });
        ui.run().map_err(|e| e.to_string())?;
        result.replace(Ok(()))
    } else {
        refresh(&ui, &mut renderer, &city, 0.)?;
        let mut last = Instant::now();
        let mut animation = Duration::ZERO;
        let mut snapshot = (city.tick(), city.crossing(), city.homes());
        let game = connect(&ui, city);
        use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};
        let focus = game.clone();
        let window_handle = ui.as_weak();
        ui.window().on_winit_window_event(move |_, event| {
            if matches!(event, WindowEvent::Focused(false))
                && let Some(window) = window_handle.upgrade()
            {
                let mut state = focus.borrow_mut();
                state.playing = false;
                update(&window, &state);
            }
            EventResult::Propagate
        });
        let failure = Rc::new(RefCell::new(None));
        let error = failure.clone();
        timer.start(TimerMode::Repeated, Duration::from_millis(16), move || {
            let Some(window) = weak.upgrade() else { return };
            let now = Instant::now();
            let elapsed = now - last;
            last = now;
            let mut planner = game.borrow_mut();
            if planner.playing {
                planner.elapse(elapsed);
                animation += elapsed;
            }
            let city = &planner.city;
            let next = (city.tick(), city.crossing(), city.homes());
            if next == snapshot && !planner.playing {
                return;
            }
            if next != snapshot {
                update(&window, &planner);
                snapshot = next
            }
            if let Err(e) = refresh(&window, &mut renderer, city, animation.as_secs_f32()) {
                *error.borrow_mut() = Some(e);
                let _ = slint::quit_event_loop();
            }
        });
        ui.run().map_err(|e| e.to_string())?;
        failure.take().map_or(Ok(()), Err)
    }
}

#[cfg(feature = "diagnostics")]
fn capture(ui: &HarborWindow, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Write;
    let image = ui.window().take_snapshot()?;
    let mut file = std::io::BufWriter::new(std::fs::File::create_new(path)?);
    writeln!(file, "P6 {} {} 255", image.width(), image.height())?;
    for pixel in image.as_bytes().as_chunks::<4>().0 {
        file.write_all(&pixel[..3])?
    }
    file.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressing_two_in_the_window_updates_the_forecast_and_treasury() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = HarborWindow::new().unwrap();
        let _planner = connect(&ui, City::new(42));
        ui.show().unwrap();
        ui.window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: "2".into() });
        assert_eq!(ui.get_coins(), "54");
        assert_eq!(ui.get_high(), "4");
    }

    #[test]
    fn play_changes_the_default_high_water_warning_to_the_end_of_shift_status() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = HarborWindow::new().unwrap();
        let game = connect(&ui, City::new(42));
        assert!(ui.get_advice().contains("High tide"));
        ui.invoke_choose("2".into());
        ui.invoke_choose(" ".into());
        game.borrow_mut().elapse(Duration::from_secs(30));
        update(&ui, &game.borrow());
        assert_eq!(ui.get_tide(), "High tide");
        assert_eq!(ui.get_loaves(), "6");
    }
}
