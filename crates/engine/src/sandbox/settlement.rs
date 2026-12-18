use super::{Kind, MONTH, Town};

impl Town {
    /// A small town built with the same commands and starting budget as a new map.
    pub fn settled() -> Self {
        use Kind::*;
        let mut town = Town::new(42);
        let mut build = |x, y, kind| town.place(x, y, kind).expect("valid starter site");
        for x in 54..=65 {
            build(x, 64, Road);
        }
        for x in 56..=63 {
            build(x, 60, Road);
        }
        for y in [59, 61, 62, 63, 65, 66, 67, 68] {
            build(57, y, Road);
        }
        for y in [61, 62, 63, 65, 66] {
            build(62, y, Road);
        }
        for x in 58..=61 {
            build(x, 68, Road);
        }
        build(56, 68, Power);
        for (x, y) in [
            (56, 59),
            (58, 59),
            (59, 59),
            (61, 59),
            (56, 61),
            (58, 61),
            (59, 61),
            (63, 61),
            (61, 62),
            (56, 63),
            (58, 63),
            (59, 63),
            (63, 65),
            (61, 66),
        ] {
            build(x, y, Homes);
        }
        for (x, y) in [(60, 63), (61, 63), (63, 63), (60, 65), (61, 65)] {
            build(x, y, Shops);
        }
        for (x, y) in [(58, 67), (59, 67), (59, 69), (60, 69), (61, 69)] {
            build(x, y, Industry);
        }
        for (x, y) in [(60, 61), (60, 62), (58, 62), (64, 63), (64, 65), (55, 65)] {
            build(x, y, Park);
        }
        town.advance(3 * MONTH);
        town
    }
}
