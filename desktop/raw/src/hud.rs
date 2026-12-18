use super::{Session, buttons};
use ebbstreet_engine::{City, Crossing, HOMES_COST, SHIFT_TICKS, Status, Tide};
use ebbstreet_graphics::Mesh;

const INK: u32 = 0x15333b;
const PAPER: u32 = 0xfff2d1;
const SKY: u32 = 0x9cdbcc;
const GOLD: u32 = 0xffbf50;
const GREEN: u32 = 0x1c6766;

// Original five-column lettering for the chart legend. Bit 4 is the left edge.
fn glyph(c: char) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [15, 16, 16, 16, 16, 16, 15],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [15, 16, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '.' => [0, 0, 0, 0, 0, 6, 6],
        ':' => [0, 6, 6, 0, 6, 6, 0],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '%' => [17, 18, 2, 4, 8, 9, 17],
        '·' => [0, 0, 0, 4, 0, 0, 0],
        ',' => [0, 0, 0, 0, 0, 6, 4],
        '\\' => [16, 16, 8, 4, 2, 1, 1],
        _ => [0; 7],
    }
}

pub(crate) fn text(m: &mut Mesh, x: f32, y: f32, label: &str, scale: f32, color: u32) {
    for (i, c) in label.chars().enumerate() {
        let x = x + i as f32 * 6. * scale;
        for (j, bits) in glyph(c).into_iter().enumerate() {
            let mut k = 0;
            while k < 5 {
                if bits & (16 >> k) == 0 {
                    k += 1;
                    continue;
                }
                let start = k;
                while k < 5 && bits & (16 >> k) != 0 {
                    k += 1;
                }
                m.rect(
                    x + start as f32 * scale,
                    y + j as f32 * scale,
                    (k - start) as f32 * scale,
                    scale,
                    color,
                );
            }
        }
    }
}

fn caption(m: &mut Mesh, x: f32, y: f32, label: &str) {
    let width = label.len() as f32 * 9.;
    m.rect(x - 10., y - 6., width + 19., 23., INK);
    m.polygon(
        &[
            [x + width / 2. - 6., y + 16.],
            [x + width / 2. + 6., y + 16.],
            [x + width / 2., y + 23.],
        ],
        INK,
    );
    text(m, x, y, label, 1.5, PAPER);
}

fn heading(m: &mut Mesh, c: &City) {
    m.rect(0., 0., 960., 66., INK);
    m.rect(0., 66., 960., 3., GOLD);
    text(m, 18., 13., "EBBSTREET", 3., GOLD);
    text(m, 19., 42., "BELLWETHER CUT", 1.5, PAPER);
    for (x, w, label, val) in [
        (208., 100., "COINS", c.money().to_string()),
        (319., 100., "FLOUR", c.flour().to_string()),
        (431., 128., "LOAVES", format!("{}/100", c.loaves())),
        (572., 114., "SHIFTS", format!("{}/16", c.shifts())),
        (
            698.,
            102.,
            "CYCLE",
            format!("{}/10", c.tick() / (SHIFT_TICKS * 2) + 1),
        ),
        (
            813.,
            136.,
            if c.tide() == Tide::Low {
                "LOW TIDE"
            } else {
                "HIGH TIDE"
            },
            format!("{} S", (SHIFT_TICKS - c.tick() % SHIFT_TICKS).div_ceil(10)),
        ),
    ] {
        m.rect(x - 14., 12., 1., 40., 0x3e6565);
        text(m, x, 13., label, 1.5, SKY);
        text(
            m,
            x,
            34.,
            &val,
            (w / (val.len() as f32 * 6.)).min(2.5),
            PAPER,
        );
    }
    m.rect(
        802.,
        62.,
        148. * (c.tick() % SHIFT_TICKS) as f32 / SHIFT_TICKS as f32,
        4.,
        SKY,
    );
    caption(m, 138., 83., "HOMES");
    caption(m, 633., 104., "BAKERY");
}

fn plan(m: &mut Mesh, x: f32, y: f32, w: f32, key: &str, c: &City) {
    let (name, cost, active, hint) = match key {
        "1" => ("LANE", 0, c.crossing() == Crossing::Lane, "WALK AT LOW"),
        "2" => (
            "FERRY",
            Crossing::Ferry.cost(),
            c.crossing() == Crossing::Ferry,
            "4 AT HIGH / +3 COST",
        ),
        "3" => (
            "CAUSEWAY",
            Crossing::Causeway.cost(),
            c.crossing() == Crossing::Causeway,
            "6 / BLOCKS FLOUR",
        ),
        "4" => (
            "BRIDGE",
            Crossing::Bridge.cost(),
            c.crossing() == Crossing::Bridge,
            "6 AT HIGH / +1 COST",
        ),
        _ => ("HOMES", HOMES_COST, c.homes(), "+3 BOTH TIDES"),
    };
    let enabled = cost == 0 || c.money() >= i64::from(cost);
    let bg = if active {
        GOLD
    } else if enabled {
        PAPER
    } else {
        0xa2b6ac
    };
    m.rect(x, y, w, 50., bg);
    m.rect(x + 6., y + 7., 20., 20., INK);
    text(m, x + 11., y + 10., key, 2., bg);
    text(m, x + 32., y + 10., name, 2., INK);
    if active {
        m.oval(x + w - 16., y + 17., 7., 7., INK);
        m.line([x + w - 20., y + 17.], [x + w - 17., y + 20.], 2., PAPER);
        m.line([x + w - 17., y + 20.], [x + w - 12., y + 14.], 2., PAPER);
    } else {
        let price = cost.to_string();
        text(
            m,
            x + w - 8. - price.len() as f32 * 11.,
            y + 10.,
            &price,
            1.8,
            INK,
        );
    }
    text(m, x + 8., y + 32., hint, 1.42, INK);
}

impl Session {
    pub fn hud(&self, mesh: &mut Mesh) {
        paint(mesh, &self.city, self.playing, self.speed, &self.notice)
    }
}

pub fn paint(m: &mut Mesh, city: &City, playing: bool, speed: u32, notice: &str) {
    heading(m, city);
    let low = city.forecast(Tide::Low);
    let high = city.forecast(Tide::High);
    m.rect(0., 460., 960., 140., INK);
    m.rect(0., 460., 960., 32., GREEN);
    text(
        m,
        16.,
        470.,
        &format!("LOW  {} BAKERS", low.workers),
        1.8,
        PAPER,
    );
    text(
        m,
        214.,
        470.,
        &format!("HIGH  {} BAKERS", high.workers),
        1.8,
        if high.workers == 0 { GOLD } else { PAPER },
    );
    text(
        m,
        421.,
        470.,
        &format!("DELIVERY  {} FLOUR", high.delivery),
        1.8,
        if high.delivery == 0 { GOLD } else { PAPER },
    );
    text(
        m,
        695.,
        470.,
        &format!("UPKEEP  {} PER SHIFT", high.upkeep),
        1.8,
        PAPER,
    );
    for b in buttons() {
        let label = match b.key {
            "s" => "S SAVE".into(),
            "r" => "R NEW".into(),
            "." => "STEP".into(),
            " " => format!("{} {}X", if playing { "PAUSE" } else { "PLAY" }, speed),
            "+" | "-" => b.key.to_string(),
            _ => {
                plan(m, b.x, b.y, b.w, b.key, city);
                continue;
            }
        };
        m.rect(b.x, b.y, b.w, b.h, if b.key == " " { GOLD } else { SKY });
        let scale = if label.len() == 1 { 2.5 } else { 1.7 };
        text(
            m,
            b.x + b.w * 0.5 - label.len() as f32 * 3. * scale,
            b.y + (b.h - 7. * scale) * 0.5,
            &label,
            scale,
            INK,
        );
    }
    let tip = match city.status() {
        _ if !notice.is_empty() => notice,
        Status::Won => "CONTRACT WON! KEEP BUILDING OR START FRESH.",
        Status::Lost => "CONTRACT MISSED. TRY A DIFFERENT CROSSING.",
        Status::Playing if high.delivery == 0 => "THE CAUSEWAY BLOCKS FLOUR DELIVERIES.",
        Status::Playing if high.workers == 0 => "HIGH TIDE CUTS OFF THE BAKERS. TRY A FERRY.",
        Status::Playing if !playing => "SPACE TO PLAY. KEEP THE OVENS RUNNING.",
        Status::Playing => "BAKE 100 LOAVES IN 16+ SHIFTS BY CYCLE 10.",
    };
    text(
        m,
        16.,
        569.,
        tip,
        (480. / (tip.len() as f32 * 6.)).min(1.7),
        PAPER,
    );
}
