use ebbstreet_engine::{City, Command, Crossing, MAX_TICKS, Status, Tide};
use ebbstreet_gpui::Planner;
use ebbstreet_graphics::Readback;
use gpui::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, ObjectFit, QuitMode, RenderImage, Role,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, img, prelude::*, px, rgb, size,
};
use std::{cell::Cell, path::Path, rc::Rc, sync::Arc, time::Instant};

struct HarborWindow {
    planner: Planner,
    gpu: Readback,
    focus: FocusHandle,
    last: Instant,
    texture: Option<Arc<RenderImage>>,
    drawn: Option<u64>,
    scheduled: bool,
    replay: Option<u64>,
    finished: Rc<Cell<bool>>,
}

impl HarborWindow {
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        let city = &self.planner.city;
        let id = city.hash();
        if Some(id) == self.drawn {
            return Ok(());
        }
        let mut pixels = self.gpu.rgba(city, (city.tick() % 36_000) as f32 / 10.)?;
        // RenderImage takes bytes in the same BGRA order as GPUI's image decoder.
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let image = image::RgbaImage::from_raw(960, 600, pixels).ok_or("Unexpected chart size")?;
        let next = Arc::new(RenderImage::new(vec![image::Frame::new(image)]));
        if let Some(previous) = self.texture.replace(next) {
            cx.drop_image(previous, Some(window));
        }
        self.drawn = Some(id);
        Ok(())
    }

    fn press(&mut self, key: &str, cx: &mut Context<Self>) {
        if self.replay.is_some() {
            return;
        }
        self.advance_clock();
        self.planner.press(key);
        if key == "s" {
            let city = &self.planner.city;
            let name = format!("saves/{:016x}.json", city.hash());
            self.planner.notice = match std::fs::create_dir_all("saves")
                .and_then(|()| ebbstreet_storage::save_new(city, Path::new(&name)))
            {
                Ok(()) => format!("Saved {name}"),
                Err(e) => format!("Could not save a new copy. {e}"),
            }
        }
        cx.notify();
    }
    fn advance_clock(&mut self) {
        let now = Instant::now();
        self.planner.update(now.duration_since(self.last));
        self.last = now;
    }

    fn button(
        &self,
        key: &'static str,
        label: String,
        selected: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(key)
            .tab_stop(true)
            .role(Role::Button)
            .aria_label(label.clone())
            .rounded_md()
            .bg(rgb(if selected { 0xffc959 } else { 0xfffae9 }))
            .border_1()
            .border_color(rgb(0x8da598))
            .px_3()
            .py_2()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0xa4e1cd)))
            .on_click(cx.listener(move |this, _, _, cx| this.press(key, cx)))
            .child(label)
    }
}

impl Render for HarborWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Err(error) = self.refresh(window, cx) {
            eprintln!("Drawing harbor failed: {error}");
            self.finished.set(false);
            window.remove_window();
            return div().into_any_element();
        }
        if !self.scheduled && (self.planner.playing || self.replay.is_some()) {
            self.scheduled = true;
            cx.on_next_frame(window, |this, window, cx| {
                this.scheduled = false;
                if let Some(end) = this.replay {
                    if this.planner.city.tick() == end {
                        println!("ticks={end} hash={:016x}", this.planner.city.hash());
                        this.finished.set(true);
                        window.remove_window();
                        return;
                    }
                    this.planner.city.step();
                } else if window.is_window_active() {
                    this.advance_clock();
                } else {
                    this.planner.playing = false;
                }
                cx.notify();
            });
        }
        let planner = &self.planner;
        let city = &planner.city;
        let low = city.forecast(Tide::Low);
        let high = city.forecast(Tide::High);
        let message = if !planner.notice.is_empty() {
            planner.notice.clone()
        } else {
            match city.status() {
                Status::Won => "Challenge complete. Keep building or start another city.",
                Status::Lost => "Challenge missed. Keep building or try another plan.",
                Status::Playing if high.delivery == 0 => {
                    "The causeway blocks the barges. Reopen the waterway for flour."
                }
                Status::Playing if high.workers == 0 => {
                    "At high tide the bakers cannot cross the lane."
                }
                Status::Playing => {
                    "Both shifts can reach the ovens. Keep the treasury above water."
                }
            }
            .to_owned()
        };
        let hud = div()
            .flex()
            .items_center()
            .justify_between()
            .text_color(rgb(0xfff7de))
            .bg(rgb(0x103f43))
            .p_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child("Ebbstreet    /    Bellwether Cut"),
            )
            .child(format!(
                "{} coins      {} flour      {} / 100 loaves      {} / 16 shifts",
                city.money(),
                city.flour(),
                city.loaves(),
                city.shifts()
            ));
        let water = div()
            .flex()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .bg(rgb(0xffe2a1))
            .child(format!(
                "{:?} tide    ·    Cycle {}    ·    {}s to change",
                city.tide(),
                city.tick() / 600 + 1,
                (300 - city.tick() % 300).div_ceil(10)
            ))
            .child(format!(
                "Crew   {} low  /  {} high      Delivery   {}      Upkeep   {}",
                low.workers, high.workers, high.delivery, low.upkeep
            ));
        let chart = div().flex_1().min_h(px(0.)).bg(rgb(0x227b80)).child(
            img(self.texture.as_ref().unwrap().clone())
                .size_full()
                .object_fit(ObjectFit::Contain),
        );
        let mut builds = div().flex().gap_2();
        for (key, name, crossing) in [
            ("1", "Lane", Crossing::Lane),
            ("2", "Ferry", Crossing::Ferry),
            ("3", "Causeway", Crossing::Causeway),
            ("4", "Bridge", Crossing::Bridge),
        ] {
            builds = builds.child(self.button(
                key,
                format!("{key}  {name}   {}", crossing.cost()),
                city.crossing() == crossing,
                cx,
            ));
        }
        builds = builds.child(self.button(
            "5",
            format!("5  Homes   {}", ebbstreet_engine::HOMES_COST),
            city.homes(),
            cx,
        ));
        let mut controls = div().flex().items_center().gap_2();
        for (key, label) in [
            ("space", if planner.playing { "Pause" } else { "Play" }),
            (".", "Step"),
            ("n", "Next tide"),
            ("-", "Slower"),
            ("+", "Faster"),
            ("s", "Save"),
            ("r", "New"),
        ] {
            controls = controls.child(self.button(key, label.to_string(), key == "space", cx));
        }
        controls = controls.child(format!("{}×", planner.speed));
        div()
            .size_full()
            .flex()
            .flex_col()
            .text_color(rgb(0x123e44))
            .text_sm()
            .bg(rgb(0xf3efd9))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                if e.is_held {
                    return;
                }
                let key = e.keystroke.key.to_lowercase();
                if key == "escape" {
                    window.remove_window();
                } else {
                    this.press(&key, cx);
                }
            }))
            .child(hud)
            .child(water)
            .child(chart)
            .child(
                div()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .items_center()
                    .child(message)
                    .child(builds)
                    .child(controls),
            )
            .into_any_element()
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut city = City::new(42);
    let replay = match args.as_slice() {
        [] => None,
        [mode, path] if mode == "--load" => {
            city = ebbstreet_storage::load(Path::new(path)).map_err(|e| e.to_string())?;
            None
        }
        [mode, ticks] if mode == "--replay" => {
            let end = ticks
                .parse()
                .ok()
                .filter(|v| (1..=MAX_TICKS).contains(v))
                .ok_or("Invalid replay length")?;
            city.apply(Command::Build(Crossing::Ferry))
                .map_err(|e| e.to_string())?;
            city.step();
            Some(end)
        }
        _ => return Err("Usage: ebbstreet-gpui [--load PATH | --replay TICKS]".into()),
    };
    let gpu = Readback::new()?;
    let done = Rc::new(Cell::new(false));
    let finished = done.clone();
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1100.), px(810.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(820.), px(560.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Ebbstreet · Bellwether Cut".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let opened = cx.open_window(options, move |window, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    finished.set(replay.is_none());
                    HarborWindow {
                        planner: Planner::new(city),
                        focus,
                        gpu,
                        last: Instant::now(),
                        texture: None,
                        drawn: None,
                        scheduled: false,
                        replay,
                        finished,
                    }
                })
            });
            cx.spawn(async move |cx| {
                if let Err(e) = opened.await {
                    eprintln!("Failed to open GPUI: {e}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
    if done.get() {
        Ok(())
    } else {
        Err("Window failed or replay interrupted".into())
    }
}
