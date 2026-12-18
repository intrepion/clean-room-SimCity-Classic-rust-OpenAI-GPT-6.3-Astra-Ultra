use ebbstreet_engine::{City, Command, Crossing, DEADLINE, SHIFT_TICKS, Status, Tide};
use egui::{Button, Color32, Frame, Key, Margin, Panel, RichText, Ui, vec2};
use std::time::Duration;

const PAPER: Color32 = Color32::from_rgb(255, 246, 218);
const INK: Color32 = Color32::from_rgb(18, 55, 58);
const TIDE: Color32 = Color32::from_rgb(20, 105, 104);
const GOLD: Color32 = Color32::from_rgb(255, 197, 81);

const PLANS: [(Key, &str, Command, &str); 5] = [
    (
        Key::Num1,
        "Lane",
        Command::Build(Crossing::Lane),
        "Restore the tidal path. Open to walkers at low water and barges at high water.",
    ),
    (
        Key::Num2,
        "Ferry",
        Command::Build(Crossing::Ferry),
        "Carry four workers at high tide. Costs three extra coins each shift.",
    ),
    (
        Key::Num3,
        "Causeway",
        Command::Build(Crossing::Causeway),
        "Cross on foot at either tide. Blocks all flour deliveries.",
    ),
    (
        Key::Num4,
        "Bridge",
        Command::Build(Crossing::Bridge),
        "Keep both routes open. Costs one extra coin each shift.",
    ),
    (
        Key::Num5,
        "Homes",
        Command::Homes,
        "Build on the bakery bank for three extra workers each shift.",
    ),
];

pub struct Planner {
    city: City,
    running: bool,
    speed: u32,
    elapsed: Duration,
    note: String,
    confirming: bool,
    save_requested: bool,
}

impl Planner {
    pub fn new(city: City) -> Self {
        Self {
            city,
            running: false,
            speed: 1,
            elapsed: Duration::ZERO,
            note: String::new(),
            confirming: false,
            save_requested: false,
        }
    }
    pub fn city(&self) -> &City {
        &self.city
    }

    pub fn playing(&self) -> bool {
        self.running
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    pub fn replay_step(&mut self) {
        self.city.step();
    }

    pub fn save_if_requested(&mut self, dir: &std::path::Path) {
        if std::mem::take(&mut self.save_requested) {
            let path = dir.join(format!("{:016x}.json", self.city.hash()));
            let saved = std::fs::create_dir_all(dir)
                .and_then(|()| ebbstreet_storage::save_new(&self.city, &path));
            self.note = match saved {
                Ok(()) => format!("Saved {}", path.display()),
                Err(e) => format!("Could not save {} ({e})", path.display()),
            };
        }
    }

    pub fn elapse(&mut self, delta: Duration) {
        if self.running {
            self.elapsed += delta * self.speed;
            let ticks = self.elapsed.as_millis() as u64 / 100;
            self.city.advance(ticks);
            self.elapsed -= Duration::from_millis(ticks * 100);
        }
    }
    pub fn show(&mut self, ui: &mut Ui) {
        if self.confirming {
            let modal = egui::Modal::new(egui::Id::unique("reset")).show(ui.ctx(), |ui| {
                ui.heading("Restart Bellwether Cut?");
                ui.label("Unsaved progress in this city will be lost.");
                ui.horizontal(|ui| {
                    if ui.button("Cancel · Esc").clicked() {
                        self.confirming = false;
                    }
                    if ui.button("Restart · Enter").clicked()
                        || ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        *self = Self::new(City::new(42));
                    }
                });
            });
            if modal.should_close() {
                self.confirming = false;
            }
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Space)) {
            self.running = !self.running;
        }
        if ui.input(|i| i.key_pressed(Key::Minus)) {
            self.speed = (self.speed / 4).max(1);
        }
        if ui.input(|i| i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)) {
            self.speed = (self.speed * 4).min(16);
        }
        if ui.input(|i| i.key_pressed(Key::Period)) {
            self.running = false;
            self.elapsed = Duration::ZERO;
            self.city.step();
        }

        Panel::top("Harbor")
            .resizable(false)
            .frame(Frame::NONE.fill(INK).inner_margin(Margin::symmetric(16, 9)))
            .show(ui, |ui| self.header(ui));
        Panel::bottom("Planning")
            .resizable(false)
            .frame(
                Frame::NONE
                    .fill(PAPER)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, (key, name, command, hint)) in PLANS.iter().copied().enumerate() {
                        let (active, cost) = match command {
                            Command::Build(c) => (self.city.crossing() == c, c.cost()),
                            Command::Homes => (self.city.homes(), ebbstreet_engine::HOMES_COST),
                        };
                        let label = format!(
                            "{}   {name}   {}",
                            i + 1,
                            if active {
                                "Built".to_string()
                            } else {
                                cost.to_string()
                            }
                        );
                        let button = Button::new(RichText::new(label).strong().color(if active {
                            PAPER
                        } else {
                            INK
                        }))
                        .min_size(vec2(97., 31.))
                        .fill(if active {
                            TIDE
                        } else {
                            Color32::from_rgb(243, 226, 183)
                        })
                        .corner_radius(6);
                        let afford = cost == 0 || self.city.money() >= i64::from(cost);
                        let response = ui
                            .add_enabled(active || afford, button)
                            .on_hover_text(hint)
                            .on_disabled_hover_text(hint);
                        if !active && (response.clicked() || ui.input(|i| i.key_pressed(key))) {
                            self.note = match self.city.apply(command) {
                                Ok(()) => hint.to_owned(),
                                Err(e) => e.to_string(),
                            };
                        }
                    }
                    if ui.button("Save").on_hover_text("S").clicked()
                        || ui.input(|i| i.key_pressed(Key::S))
                    {
                        self.save_requested = true;
                    }
                    if ui.button("Reset").on_hover_text("R").clicked()
                        || ui.input(|i| i.key_pressed(Key::R))
                    {
                        self.confirming = true;
                        self.running = false;
                    }
                });
                ui.add_space(5.);
                let low = self.city.forecast(Tide::Low);
                let high = self.city.forecast(Tide::High);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("Low    {} workers", low.workers))
                            .strong()
                            .color(TIDE),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(format!(
                            "High    {} workers  ·  {} flour",
                            high.workers, high.delivery
                        ))
                        .strong()
                        .color(
                            if high.delivery == 0 || high.workers == 0 {
                                Color32::from_rgb(154, 58, 28)
                            } else {
                                TIDE
                            },
                        ),
                    );
                    ui.separator();
                    ui.label(RichText::new(format!("{} coins per shift", high.upkeep)).color(INK));
                });
                let hint = if self.note.is_empty() {
                    "Keep the bakery staffed at high tide. Hover over a plan for details."
                } else {
                    &self.note
                };
                ui.label(RichText::new(hint).color(INK));
            });
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Ebbstreet").strong().size(23.).color(GOLD));
            ui.label(RichText::new("Bellwether Cut").size(17.).color(PAPER));
            ui.add_space(8.);
            let until = (SHIFT_TICKS - self.city.tick() % SHIFT_TICKS).div_ceil(10);
            ui.label(
                RichText::new(format!(
                    "Cycle {} / {}    ·    {:?} tide    {until}s",
                    self.city.tick() / (2 * SHIFT_TICKS) + 1,
                    DEADLINE / (2 * SHIFT_TICKS),
                    self.city.tide()
                ))
                .strong()
                .color(PAPER),
            );
            ui.add_space(10.);
            let control = |label: &str, selected: bool| {
                Button::new(
                    RichText::new(label)
                        .strong()
                        .color(if selected { INK } else { PAPER }),
                )
                .fill(if selected { GOLD } else { TIDE })
                .corner_radius(5)
                .min_size(vec2(38., 27.))
            };
            if ui
                .add(control(if self.running { "Pause" } else { "Play" }, true))
                .on_hover_text("Space")
                .clicked()
            {
                self.running = !self.running;
            }
            if ui
                .add(control("Step", false))
                .on_hover_text("Period · advance one tick")
                .clicked()
            {
                self.running = false;
                self.elapsed = Duration::ZERO;
                self.city.step();
            }
            for speed in [1, 4, 16] {
                if ui
                    .add(control(&format!("{speed}×"), speed == self.speed))
                    .on_hover_text("+ / −")
                    .clicked()
                {
                    self.speed = speed;
                }
            }
        });
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            for text in [
                format!("{} coins", self.city.money()),
                format!("{} flour in store", self.city.flour()),
                format!("{} / 100 loaves", self.city.loaves()),
                format!("{} / 16 shifts", self.city.shifts()),
            ] {
                ui.label(RichText::new(text).strong().color(PAPER));
                ui.separator();
            }
            ui.label(
                RichText::new(match self.city.status() {
                    Status::Playing => "Avoid debt by cycle 10",
                    Status::Won => "Challenge won",
                    Status::Lost => "Challenge missed",
                })
                .strong()
                .color(GOLD),
            );
        });
    }
}
