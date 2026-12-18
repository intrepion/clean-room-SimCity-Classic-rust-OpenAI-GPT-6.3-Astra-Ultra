use crate::{Action, PROJECTS, Planning};
use ebbstreet_engine::{Command, HOMES_COST, SHIFT_TICKS, Status, Tide};
use iced::widget::{button, column, container, image, progress_bar, row, scrollable, space, text};
use iced::{Alignment::Center, Border, Color, Element, Fill, Font, Theme, color, font};

const INK: Color = color!(0x143841);
const PAPER: Color = color!(0xfff9e9);
const OAT: Color = color!(0xeee9d5);
const SEA: Color = color!(0x237a83);
const GOLD: Color = color!(0xffcc69);
const SERIF: Font = Font {
    family: font::Family::Serif,
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};
const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

fn card(bg: Color, foreground: Color) -> container::Style {
    container::Style::default()
        .background(bg)
        .color(foreground)
        .border(Border::default().rounded(9))
}

fn control(theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Active => PAPER,
        button::Status::Disabled => color!(0xbed9c4),
        button::Status::Hovered => GOLD,
        button::Status::Pressed => color!(0xf19c42),
    };
    button::Style {
        text_color: INK,
        border: Border::default()
            .width(1)
            .color(color!(0x9faa98))
            .rounded(7),
        ..button::secondary(theme, status).with_background(background)
    }
}

fn key(label: &str, action: Action) -> Element<'_, Action> {
    button(text(label).size(15).font(BOLD))
        .style(control)
        .padding([8, 12])
        .on_press(action)
        .into()
}

impl Planning {
    fn projects(&self) -> Element<'_, Action> {
        let projects = PROJECTS
            .into_iter()
            .enumerate()
            .map(|(i, (name, command))| {
                let (built, cost) = match command {
                    Command::Build(crossing) => (self.city.crossing() == crossing, crossing.cost()),
                    Command::Homes => (self.city.homes(), HOMES_COST),
                };
                let price = if built {
                    "Built".to_owned()
                } else if cost == 0 {
                    "Free".to_owned()
                } else {
                    format!("{cost} coins")
                };
                button(
                    row![
                        text(i + 1).font(Font::MONOSPACE).color(SEA).size(14),
                        text(name).font(BOLD).size(16),
                        space::horizontal(),
                        text(price).size(14)
                    ]
                    .spacing(9)
                    .align_y(Center),
                )
                .padding([10, 12])
                .width(Fill)
                .style(control)
                .on_press_maybe((!built).then_some(Action::Build(command)))
                .into()
            });
        column(projects).spacing(6).into()
    }

    fn goal(&self) -> Element<'_, Action> {
        let title = match self.city.status() {
            Status::Playing => "Keep the ovens lit",
            Status::Won => "Challenge complete",
            Status::Lost => "Challenge missed",
        };
        let cycle = self.city.tick() / (SHIFT_TICKS * 2) + 1;
        let remaining = if self.city.status() == Status::Playing {
            format!("Cycle {cycle} of 10")
        } else {
            format!("Cycle {cycle}")
        };
        let progress = |count: u64, target: u64, label: &str| {
            column![
                text(format!("{label}   {count} / {target}")).size(14),
                progress_bar(0.0..=target as f32, count as f32)
                    .girth(6)
                    .style(progress_bar::secondary)
            ]
            .spacing(4)
        };
        container(
            column![
                text(remaining).font(BOLD).size(14),
                text(title).font(SERIF).size(21),
                progress(self.city.loaves(), 100, "Loaves"),
                progress(self.city.shifts(), 16, "Staffed shifts"),
                text("Finish with at least 0 coins.").size(13)
            ]
            .spacing(8),
        )
        .width(Fill)
        .padding(14)
        .style(|_| card(color!(0xffe2a1), INK))
        .into()
    }

    fn deck(&self) -> Element<'_, Action> {
        let remaining = SHIFT_TICKS - self.city.tick() % SHIFT_TICKS;
        let state = match self.city.tide() {
            Tide::Low => "Low tide",
            Tide::High => "High tide",
        };
        let notice = if !self.notice().is_empty() {
            self.notice()
        } else if self.city.forecast(Tide::High).delivery == 0 {
            "The causeway blocks flour deliveries."
        } else if self.city.forecast(Tide::High).workers == 0 {
            "Bakers cannot reach the ovens at high tide."
        } else {
            "Both shifts have bakers. The channel is clear."
        };
        let timeline = row![
            column![
                text(state).font(SERIF).size(21),
                text(format!("Changes in {:.1}s", remaining as f32 / 10.)).size(14),
            ],
            space::horizontal(),
            key(
                if self.playing() { "Pause" } else { "Play" },
                Action::Toggle
            ),
            key("Step", Action::Step),
            space::horizontal(),
            key("-", Action::Slower),
            text(format!("{}×", self.speed())).font(BOLD).size(16),
            key("+", Action::Faster)
        ]
        .align_y(Center)
        .spacing(10);
        column![
            container(timeline)
                .padding(12)
                .width(Fill)
                .style(|_| card(INK, PAPER)),
            text(notice).size(15).font(BOLD),
        ]
        .spacing(10)
        .into()
    }

    /// The UI owns an Iced image handle. Cloning the handle shares the allocation.
    pub fn view(&self, picture: Option<image::Handle>) -> Element<'_, Action> {
        let chart: Element<'_, Action> = match picture {
            Some(frame) => image(frame)
                .width(Fill)
                .height(Fill)
                .filter_method(image::FilterMethod::Nearest)
                .border_radius(6)
                .into(),
            None => text("Opening Bellwether Cut…").color(PAPER).into(),
        };
        let map = container(chart)
            .center(Fill)
            .padding(3)
            .style(|_| card(INK, PAPER));
        let header = container(
            row![
                text("Ebbstreet").font(SERIF).size(27),
                text("Bellwether Cut").font(BOLD).size(17).color(SEA),
                space::horizontal(),
                text(format!("{} coins", self.city.money())).font(BOLD),
                text(format!("{} flour", self.city.flour())).font(BOLD),
                key("Save", Action::Save),
                key("New", Action::Restart)
            ]
            .align_y(Center)
            .spacing(16),
        )
        .style(|_| card(PAPER, INK))
        .padding([10, 16])
        .width(Fill);

        let high = self.city.forecast(Tide::High);
        let low = self.city.forecast(Tide::Low);
        let works = container(
            column![
                text("Harbor works").font(SERIF).size(21),
                text("Select a project to build it.").size(14),
                self.projects(),
                text("Bakery crew").font(BOLD),
                row![
                    text(format!("{} at low tide", low.workers)).size(14),
                    space::horizontal(),
                    text(format!("{} at high tide", high.workers)).size(14)
                ],
                text(format!("High tide delivery     {} flour", high.delivery)).size(14),
                text(format!("Upkeep per shift     {} coins", high.upkeep)).size(14)
            ]
            .spacing(8),
        )
        .width(Fill)
        .padding(14)
        .style(|_| card(PAPER, INK));
        let sidebar = scrollable(column![self.goal(), works].spacing(12)).width(280);
        let content = row![column![map, self.deck()].spacing(10).width(Fill), sidebar].spacing(14);
        container(column![header, content].spacing(14))
            .padding(16)
            .width(Fill)
            .height(Fill)
            .style(|_| container::background(OAT).color(INK))
            .into()
    }
}
