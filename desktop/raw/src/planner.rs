//! Desktop planning tools. Pointer events use physical window pixels.
use ebbstreet_engine::sandbox::{Kind, MONTH, SIZE, Town};
use ebbstreet_graphics::Chart;
use std::path::{Path, PathBuf};
use std::time::Duration;

const MAP_WIDTH: f32 = 768.;
const MAP_TOP: f32 = 60.;
const MAP_HEIGHT: f32 = 480.;

type Cell = [u32; 2];

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Place(Kind),
    Inspect,
    Pan,
}

const TOOLS: [Tool; 9] = [
    Tool::Place(Kind::Road),
    Tool::Place(Kind::Power),
    Tool::Place(Kind::Homes),
    Tool::Place(Kind::Shops),
    Tool::Place(Kind::Industry),
    Tool::Place(Kind::Park),
    Tool::Place(Kind::Bridge),
    Tool::Place(Kind::Empty),
    Tool::Inspect,
];

enum Drag {
    Paint(Cell),
    Pan(Cell),
}

fn palette_row(i: usize) -> f32 {
    94. + 44. * i as f32
}

// Left edge, width, key. These same hit areas drive the visible buttons.
const CONTROLS: &[(f32, f32, &str)] = &[
    (554., 78., " "),
    (638., 90., "."),
    (734., 64., "f"),
    (804., 72., "s"),
    (882., 68., "r"),
];
const TAX: [(f32, &str); 2] = [(620., "["), (726., "]")];

pub struct Planner {
    town: Town,
    tool: Tool,
    left: u32,
    top: u32,
    cols: u32,
    cursor: Cell,
    stroke: Option<Drag>,
    notice: String,
    playing: bool,
    speed: u32,
    remainder: Duration,
    resetting: bool,
}

fn logical([w, h]: Cell, [x, y]: [f32; 2]) -> [f32; 2] {
    let [dx, dy] = Chart::new(w, h).point(0., 0.);
    let scale = (w as f32 / 960.).min(h as f32 / 600.);
    [(x - dx) / scale, (y - dy) / scale]
}

impl Planner {
    pub fn new(town: Town) -> Self {
        Self {
            town,
            tool: TOOLS[0],
            left: 52,
            top: 57,
            cols: 24,
            cursor: [64, 64],
            stroke: None,
            notice: String::new(),
            playing: false,
            speed: 1,
            remainder: Duration::ZERO,
            resetting: false,
        }
    }

    pub fn town(&self) -> &Town {
        &self.town
    }
    pub fn playing(&self) -> bool {
        self.playing
    }
    pub fn export(&self, dir: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join(format!("town-{:016x}.json", self.town.hash()));
        ebbstreet_storage::save_town_new(&self.town, &path)?;
        Ok(path)
    }
    pub fn message(&self) -> String {
        if !self.notice.is_empty() {
            return self.notice.clone();
        }
        let [x, y] = self.cursor;
        self.town.inspect(x, y)
    }

    pub fn elapse(&mut self, elapsed: Duration) {
        if self.playing {
            let time = self.remainder + elapsed * self.speed;
            let ticks = (time.as_millis() / 100) as u32;
            self.remainder = time - Duration::from_millis(u64::from(ticks) * 100);
            self.town.advance(ticks);
        }
    }

    fn cell(&self, [x, y]: [f32; 2]) -> Option<Cell> {
        let size = MAP_WIDTH / self.cols as f32;
        if !(0.0..MAP_WIDTH).contains(&x) || !(MAP_TOP..MAP_TOP + MAP_HEIGHT).contains(&y) {
            return None;
        }
        Some([
            self.left + ((x / size) as u32).min(self.cols - 1),
            self.top + (((y - MAP_TOP) / size) as u32).min(self.rows() - 1),
        ])
    }

    fn paint(&mut self, [x, y]: Cell) {
        self.cursor = [x, y];
        if let Tool::Place(kind) = self.tool {
            self.notice = self.town.place(x, y, kind).err().unwrap_or_default();
        }
    }

    fn rows(&self) -> u32 {
        self.cols * 5 / 8
    }

    fn pan(&mut self, dx: i32, dy: i32) {
        self.left = self.left.saturating_add_signed(dx).min(SIZE - self.cols);
        self.top = self.top.saturating_add_signed(dy).min(SIZE - self.rows());
        self.cursor[0] = self.cursor[0].saturating_add_signed(dx).min(SIZE - 1);
        self.cursor[1] = self.cursor[1].saturating_add_signed(dy).min(SIZE - 1);
    }

    fn zoom(&mut self, delta: i32, [x, y]: [f32; 2]) {
        self.cols = self.cols.saturating_add_signed(delta).clamp(8, 48);
        let side = MAP_WIDTH / self.cols as f32;
        self.left = self.cursor[0]
            .saturating_sub((x / side) as u32)
            .min(SIZE - self.cols);
        self.top = self.cursor[1]
            .saturating_sub(((y - MAP_TOP) / side) as u32)
            .min(SIZE - self.rows());
    }

    pub fn wheel(&mut self, size: Cell, cursor: [f32; 2], closer: bool) {
        let anchor = logical(size, cursor);
        if self.stroke.is_none()
            && let Some(cell) = self.cell(anchor)
        {
            self.cursor = cell;
            self.zoom(if closer { -8 } else { 8 }, anchor);
            self.cursor = self.cell(anchor).unwrap_or(cell);
        }
    }

    pub fn key(&mut self, key: &str) {
        self.release();
        self.notice.clear();
        let confirming = std::mem::replace(&mut self.resetting, key == "r");
        if let Ok(n) = key.parse::<usize>()
            && (1..=TOOLS.len()).contains(&n)
        {
            self.tool = TOOLS[n - 1];
        }
        match key {
            "0" => self.tool = Tool::Pan,
            "s" => {
                self.notice = match self.export(Path::new("saves")) {
                    Ok(path) => {
                        println!("Saved {}", path.display());
                        format!("Saved {}", path.display())
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                        "A save with this name already exists. File unchanged.".into()
                    }
                    Err(error) => format!("Save failed. {error}"),
                };
            }
            "r" if confirming => *self = Self::new(Town::new(self.town.seed())),
            "r" => {
                self.playing = false;
                self.notice = "New again to discard this town and start on empty land".into();
            }
            "[" | "]" => {
                let next = self
                    .town
                    .tax()
                    .saturating_add_signed(if key == "[" { -1 } else { 1 })
                    .min(20);
                if self.town.tax() != next
                    && let Err(reason) = self.town.set_tax(next)
                {
                    self.notice = reason;
                }
            }
            " " => self.playing = !self.playing,
            "f" => self.speed = if self.speed == 16 { 1 } else { self.speed * 4 },
            "." => {
                self.playing = false;
                self.town
                    .advance(MONTH - (self.town.tick() % u64::from(MONTH)) as u32);
            }
            "left" => self.pan(-1, 0),
            "right" => self.pan(1, 0),
            "up" => self.pan(0, -1),
            "down" => self.pan(0, 1),
            "+" | "=" => self.zoom(-8, [MAP_WIDTH / 2., 300.]),
            "-" => self.zoom(8, [MAP_WIDTH / 2., 300.]),
            "enter" => self.paint(self.cursor),
            _ => (),
        }
    }

    pub fn press(&mut self, size: Cell, cursor: [f32; 2]) {
        let [x, y] = logical(size, cursor);
        self.release();
        if let Some(cell) = self.cell([x, y]) {
            self.resetting = false;
            self.notice.clear();
            if self.tool == Tool::Pan {
                self.grab(size, cursor);
            } else {
                self.stroke = Some(Drag::Paint(cell));
                self.paint(cell);
            }
        } else if (12.0..48.).contains(&y) {
            if (880.0..950.).contains(&x) {
                self.key("0");
            }
            for (left, key) in TAX {
                if (left..left + 34.).contains(&x) {
                    self.key(key);
                }
            }
        } else if (550.0..590.).contains(&y) {
            for &(left, width, key) in CONTROLS {
                if (left..left + width).contains(&x) {
                    self.key(key);
                }
            }
        } else if (778.0..950.).contains(&x) {
            for i in 0..TOOLS.len() {
                let top = palette_row(i);
                if (top..top + 39.).contains(&y) {
                    self.key(&(i + 1).to_string());
                }
            }
        }
    }

    pub fn grab(&mut self, size: Cell, cursor: [f32; 2]) {
        self.stroke = self.cell(logical(size, cursor)).map(Drag::Pan);
    }

    pub fn drag(&mut self, size: Cell, cursor: [f32; 2]) {
        let Some(end) = self.cell(logical(size, cursor)) else {
            self.release();
            return;
        };
        self.cursor = end;
        let mut here = match self.stroke {
            None => return,
            Some(Drag::Pan([x, y])) => {
                self.pan(x as i32 - end[0] as i32, y as i32 - end[1] as i32);
                return;
            }
            Some(Drag::Paint(last)) => last,
        };
        self.stroke = Some(Drag::Paint(end));
        // Cardinal steps keep roads connected even when a mouse event skips tiles.
        while here != end {
            let axis = usize::from(here[1].abs_diff(end[1]) > here[0].abs_diff(end[0]));
            if here[axis] < end[axis] {
                here[axis] += 1;
            } else {
                here[axis] -= 1;
            }
            self.paint(here);
        }
    }

    pub fn release(&mut self) {
        self.stroke = None;
    }
}
mod panel;
