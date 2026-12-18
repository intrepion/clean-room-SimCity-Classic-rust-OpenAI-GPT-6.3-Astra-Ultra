//! Original estuary map. Scenery depends only on world coordinates and seed.
use crate::Mesh;
use ebbstreet_engine::sandbox::{Kind, SIZE, Town};
mod lots;
mod parks;
mod river;
mod streets;

const MEADOW: [u32; 5] = [0xafcf7d, 0xb1d281, 0xadcf7d, 0xb5d582, 0xb6d186];
const INK: u32 = 0x284647;
const LINEN: u32 = 0xfff5d5;

// No call order, viewport size or animation phase enters the scenery pattern.
fn motif(x: u32, y: u32, seed: u32) -> u32 {
    let n = seed ^ x.wrapping_mul(0x85ebca6b) ^ y.wrapping_mul(0x9e3779b9);
    let n = (n ^ (n >> 16)).wrapping_mul(0xc2b2ae35);
    n ^ (n >> 16)
}

fn neighbors(town: &Town, x: u32, y: u32) -> [Kind; 4] {
    [
        (x.wrapping_sub(1), y),
        (x, y.wrapping_sub(1)),
        (x + 1, y),
        (x, y + 1),
    ]
    .map(|(x, y)| town.tile(x, y).kind)
}

/// Paint the square lots starting at (`left`, `top`). Use a multiple of eight
/// for `cols` to see whole lots across the 8:5 viewport. The world ends at its
/// final lot and any remaining space keeps the map's backing color.
///
/// Houses, shop awnings and factory sawtooths mark vacant sites. Their level
/// determines the occupied building, a yellow bolt flags missing power and
/// lights indicate powered streets. Pass zero seconds for reduced motion.
pub fn paint_town(m: &mut Mesh, town: &Town, left: u32, top: u32, cols: u32, seconds: f32) {
    let cols = cols.clamp(1, SIZE);
    let side = 960. / cols as f32;
    m.rect(0., 0., 960., 600., 0x96be74);
    for y in top..top.saturating_add(cols * 5 / 8).min(SIZE) {
        for x in left..left.saturating_add(cols).min(SIZE) {
            let random = motif(x, y, town.seed());
            let tile = town.tile(x, y);
            // Motifs use a 40 × 40 local square at every magnification.
            m.panel(
                (x - left) as f32 * side,
                (y - top) as f32 * side,
                side / 40.,
                |m| {
                    if matches!(tile.kind, Kind::Water | Kind::Bridge) {
                        river::paint(m, town, x, y, random, seconds);
                    } else {
                        m.rect(0., 0., 39.3, 39.3, MEADOW[random as usize % 5]);
                    }
                    match tile.kind {
                        Kind::Water => {}
                        Kind::Road | Kind::Bridge => {
                            streets::paint(m, neighbors(town, x, y), tile, x, y, seconds)
                        }
                        Kind::Empty => parks::verge(m, x, y, town.seed(), random),
                        Kind::Park => parks::square(m),
                        Kind::Power => lots::power(m, seconds),
                        Kind::Homes | Kind::Shops | Kind::Industry => {
                            lots::zone(m, tile, random, seconds)
                        }
                    }
                },
            );
        }
    }
}
