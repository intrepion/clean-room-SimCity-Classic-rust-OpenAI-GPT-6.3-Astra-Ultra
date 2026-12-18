//! The estuary sandbox and Bellwether Cut share a 960 × 600 logical chart.
//! [`paint_town`] and [`Harbor::paint`] append original procedural artwork to
//! the same triangle mesh. [`Mesh::panel`] places that chart inside a client HUD.
//! Presentation time drives decorative motion only. Drawing cannot mutate a town.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chart {
    width: f32,
    height: f32,
}
impl Chart {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width: width as f32,
            height: height as f32,
        }
    }

    pub fn point(self, x: f32, y: f32) -> [f32; 2] {
        let scale = (self.width / 960.).min(self.height / 600.);
        [
            self.width * 0.5 + (x - 480.) * scale,
            self.height * 0.5 + (y - 300.) * scale,
        ]
    }
}

mod mesh;
pub use mesh::Mesh;

mod harbor;
pub use harbor::Harbor;
mod painter;
pub use painter::Painter;
mod surface;
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub use surface::Canvas;
pub use surface::Display;

#[cfg(feature = "window")]
pub mod window;

#[cfg(feature = "readback")]
mod readback;
#[cfg(feature = "readback")]
pub use readback::Readback;

mod town;
pub use town::paint_town;
