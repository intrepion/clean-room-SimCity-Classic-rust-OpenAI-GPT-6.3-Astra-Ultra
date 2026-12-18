//! The planning desk shares the world mesh. All measurements are chart units.
use super::{CONTROLS, MAP_TOP, MAP_WIDTH, MONTH, Planner, TAX, TOOLS, Tool, palette_row};
use crate::hud::text;
use ebbstreet_engine::sandbox::Kind;
use ebbstreet_graphics::{Mesh, paint_town};

const INK: u32 = 0x15333b;
const DEEP: u32 = 0x0f282e;
const SEA: u32 = 0x2c595c;
const MINT: u32 = 0x9cdbcc;
const GOLD: u32 = 0xffc65c;
const PAPER: u32 = 0xfff2d1;
const GRASS: u32 = 0x9acb86;
const BLUE: u32 = 0x90c6ef;
const CLAY: u32 = 0xf69f72;

fn tool(kind: Tool) -> (&'static str, u32, &'static str) {
    match kind {
        Tool::Place(Kind::Road) => (
            "Road",
            MINT,
            "Drag a street. Roads carry power to nearby lots.",
        ),
        Tool::Place(Kind::Power) => (
            "Power",
            GOLD,
            "Build beside a road to power the connected network.",
        ),
        Tool::Place(Kind::Homes) => (
            "Homes",
            GRASS,
            "Zone homes beside a powered road and press Play.",
        ),
        Tool::Place(Kind::Shops) => (
            "Shops",
            BLUE,
            "Zone shops on a powered street near residents.",
        ),
        Tool::Place(Kind::Industry) => (
            "Industry",
            CLAY,
            "Zone factories along roads away from quiet homes.",
        ),
        Tool::Place(Kind::Park) => (
            "Park",
            GRASS,
            "Build beside homes to buffer industrial noise.",
        ),
        Tool::Place(Kind::Bridge) => ("Bridge", BLUE, "Drag across water between two roads."),
        Tool::Place(Kind::Empty) => ("Clear", CLAY, "Drag to clear sites. No refunds."),
        Tool::Place(Kind::Water) => unreachable!("water is terrain"),
        Tool::Pan => ("Pan", MINT, "Drag the map or use arrows. Scroll to zoom."),
        Tool::Inspect => (
            "Inspect",
            MINT,
            "Arrows to move. Scroll to zoom. Enter to place.",
        ),
    }
}

fn centered(m: &mut Mesh, x: f32, y: f32, s: &str, scale: f32, color: u32) {
    text(
        m,
        x - 3. * scale * s.len() as f32,
        y - 3.5 * scale,
        s,
        scale,
        color,
    );
}

impl Planner {
    pub fn draw(&self, m: &mut Mesh) {
        let seconds = (self.town.tick() % 36000) as f32 / 10. + self.remainder.as_secs_f32();
        m.panel(0., MAP_TOP, MAP_WIDTH / 960., |m| {
            paint_town(m, &self.town, self.left, self.top, self.cols, seconds)
        });
        let size = MAP_WIDTH / self.cols as f32;
        let x = (self.cursor[0] - self.left) as f32 * size;
        let y = MAP_TOP + (self.cursor[1] - self.top) as f32 * size;
        let highlight = if self.tool == Tool::Place(Kind::Empty) {
            0xff895b
        } else {
            0xfff19a
        };
        for (offset, width, color) in [(0., 4., INK), (1., 2., highlight)] {
            let span = size - 2. * offset;
            for edge in [offset, size - offset - width] {
                m.rect(x + edge, y + offset, width, span, color);
                m.rect(x + offset, y + edge, span, width, color);
            }
        }
        self.header(m);
        self.palette(m);
        self.footer(m);
    }

    fn header(&self, m: &mut Mesh) {
        m.rect(0., 0., 960., 60., INK);
        // A harbor light marks the city ledger.
        m.polygon(&[[12., 46.], [17., 18.], [28., 18.], [33., 46.]], PAPER);
        m.rect(15., 30., 15., 6., CLAY);
        m.rect(13., 17., 19., 4., GOLD);
        m.polygon(&[[13., 15.], [22.5, 8.], [32., 15.]], CLAY);
        m.rect(9., 46., 27., 3., MINT);
        text(m, 44., 13., "Ebbstreet", 2.25, GOLD);
        text(
            m,
            44.,
            36.,
            &format!("Map {}", self.town.seed()),
            1.35,
            MINT,
        );
        for (x, width, label, value) in [
            (184., 104., "Treasury", self.town.money().to_string()),
            (303., 96., "Residents", self.town.population().to_string()),
            (421., 72., "Jobs", self.town.jobs().to_string()),
            (512., 90., "Net/mo", format!("{:+}", self.town.balance())),
        ] {
            m.rect(x - 11., 11., 1., 38., SEA);
            text(m, x, 10., label, 1.42, MINT);
            text(
                m,
                x,
                30.,
                &value,
                (width / (value.len() as f32 * 6.)).min(2.5),
                PAPER,
            );
        }
        centered(m, 690., 16., "Tax", 1.45, MINT);
        centered(m, 690., 38., &format!("{}%", self.town.tax()), 2.25, PAPER);
        for (x, key) in TAX {
            m.rect(x, 12., 34., 36., SEA);
            centered(
                m,
                x + 17.,
                30.,
                if key == "[" { "-" } else { "+" },
                2.4,
                PAPER,
            );
        }
        m.rect(MAP_WIDTH, 0., 192., 60., DEEP);
        let month = self.town.tick() / u64::from(MONTH);
        let name = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ][(month % 12) as usize];
        let date = format!("{name}  {}", month / 12 + 1900);
        text(
            m,
            780.,
            12.,
            &date,
            (96. / (date.len() as f32 * 6.)).min(2.),
            PAPER,
        );
        let moving = self.tool == Tool::Pan;
        m.rect(880., 12., 70., 36., if moving { GOLD } else { SEA });
        centered(m, 915., 30., "0 Pan", 1.8, if moving { INK } else { PAPER });
        text(
            m,
            780.,
            35.,
            if self.playing { "Running" } else { "Paused" },
            1.5,
            GOLD,
        );
        m.rect(
            768.,
            56.,
            192. * (self.town.tick() % u64::from(MONTH)) as f32 / MONTH as f32,
            4.,
            GOLD,
        );
    }

    fn palette(&self, m: &mut Mesh) {
        m.rect(MAP_WIDTH, 60., 192., 480., INK);
        text(m, 780., 72., "Town works", 1.5, MINT);
        text(m, 914., 72., "Cost", 1.4, MINT);
        for (i, kind) in TOOLS.into_iter().enumerate() {
            let y = palette_row(i);
            let (label, badge, _) = tool(kind);
            let active = self.tool == kind;
            let bg = if active { GOLD } else { PAPER };
            let width = 172.;
            m.rect(778., y, width, 39., bg);
            if active {
                m.polygon(&[[772., y + 20.], [778., y + 13.], [778., y + 27.]], GOLD);
            }
            m.rect(784., y + 6., 27., 27., if active { INK } else { badge });
            centered(
                m,
                798.,
                y + 19.,
                &(i + 1).to_string(),
                1.85,
                if active { GOLD } else { INK },
            );
            text(m, 819., y + 14., label, 1.75, INK);
            if let Tool::Place(kind) = kind {
                let cost = kind.cost().to_string();
                text(m, 944. - 9. * cost.len() as f32, y + 14., &cost, 1.5, SEA);
            }
        }
        text(m, 780., 493., "Demand", 1.35, MINT);
        for (i, ((letter, color), d)) in [("H", GRASS), ("S", BLUE), ("I", CLAY)]
            .into_iter()
            .zip(self.town.demand())
            .enumerate()
        {
            let x = 780. + i as f32 * 58.;
            text(m, x, 515., letter, 1.6, color);
            m.rect(x + 13., 516., 38., 9., DEEP);
            let delta = 18. * (d as f32 / 100.);
            m.rect(x + 32. + delta.min(0.), 516., delta.abs(), 9., color);
            m.rect(x + 31., 513., 2., 15., PAPER);
        }
    }

    fn footer(&self, m: &mut Mesh) {
        m.rect(0., 540., 960., 60., DEEP);
        let [x, y] = self.cursor;
        let detail = format!("{x},{y}  {}", self.message());
        let scale = (525. / (detail.chars().count() as f32 * 6.)).min(1.8);
        text(m, 14., 552., &detail, scale, PAPER);
        let hint = tool(self.tool).2;
        text(m, 14., 576., hint, 1.5, MINT);
        for &(x, w, key) in CONTROLS {
            let label = match key {
                " " => {
                    if self.playing {
                        "Pause"
                    } else {
                        "Play"
                    }
                }
                "." => "Month",
                "f" => &format!("{}x", self.speed),
                "s" => "Save",
                _ => {
                    if self.resetting {
                        "Sure"
                    } else {
                        "New"
                    }
                }
            };
            m.rect(
                x,
                550.,
                w,
                40.,
                match key {
                    " " => GOLD,
                    "r" if self.resetting => CLAY,
                    _ => SEA,
                },
            );
            centered(
                m,
                x + w * 0.5,
                570.,
                label,
                1.8,
                if key == " " || key == "r" && self.resetting {
                    INK
                } else {
                    PAPER
                },
            );
        }
    }
}
