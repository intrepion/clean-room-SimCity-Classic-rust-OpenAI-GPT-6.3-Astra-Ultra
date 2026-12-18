#![cfg(feature = "readback")]
use ebbstreet_engine::City;
use ebbstreet_graphics::Readback;

#[test]
#[ignore = "requires an offscreen graphics adapter"]
fn repeated_readbacks_are_opaque_and_switch_from_road_to_water() {
    let mut renderer = Readback::new().unwrap();
    let mut city = City::new(42);
    for water in [false, true, false] {
        let frame = renderer.rgba(&city, 0.).unwrap();
        assert_eq!(frame.len(), 960 * 600 * 4);
        let i = 4 * (960 * 300 + 480);
        assert_eq!(frame[i + 3], 255);
        assert_eq!(frame[i] < frame[i + 2], water);
        capture(if water { "high" } else { "low" }, &frame);
        city.advance(300);
    }
}

fn capture(name: &str, frame: &[u8]) {
    if let Ok(dir) = std::env::var("EBBSTREET_CAPTURE_DIR") {
        let file = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
        let mut encoder = png::Encoder::new(file, 960, 600);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(frame)
            .unwrap();
    }
}

#[test]
#[ignore = "requires an offscreen graphics adapter"]
fn new_town_has_a_green_bank_and_a_blue_shipping_channel() {
    let town = ebbstreet_engine::sandbox::Town::new(42);
    let mut renderer = Readback::new().unwrap();
    let frame = renderer.town_rgba(&town, 52, 57, 24, 0.).unwrap();
    capture("town", &frame);
    let at = |x: usize, y: usize| {
        let i = 4 * (960 * y + x);
        &frame[i..i + 4]
    };
    let land = at(21, 300);
    let sea = at(620, 300);
    assert!(land[1] > land[2]);
    assert!(sea[2] > sea[0]);
}

#[test]
#[ignore = "requires an offscreen graphics adapter"]
fn settled_blocks_replace_their_zone_markers() {
    use ebbstreet_engine::sandbox::{Kind, MONTH, Town};
    let mut town = Town::new(42);
    town.place(53, 63, Kind::Power).unwrap();
    for x in 54..74 {
        let kind = if town.tile(x, 63).kind == Kind::Water {
            Kind::Bridge
        } else {
            Kind::Road
        };
        town.place(x, 63, kind).unwrap();
    }
    for x in [55, 60, 65, 71] {
        for y in 60..68 {
            if y != 63 {
                town.place(x, y, Kind::Road).unwrap();
            }
        }
    }
    for x in (56..60).chain(61..65) {
        town.place(x, 60, Kind::Road).unwrap();
        town.place(x, 67, Kind::Road).unwrap();
    }
    for y in [59, 61, 62, 64, 66, 68] {
        for x in 54..=64 {
            if town.tile(x, y).kind != Kind::Empty || (y == 68 && x % 4 != 0) {
                continue;
            }
            let kind = match (x, y) {
                (57 | 58 | 62, 64) | (57, 61) => Kind::Park,
                (61.., 66..) => Kind::Industry,
                (_, 62) | (61.., 64) => Kind::Shops,
                _ => Kind::Homes,
            };
            town.place(x, y, kind).unwrap();
        }
    }
    for y in 60..68 {
        if y == 63 {
            continue;
        }
        town.place(72, y, Kind::Industry).unwrap();
        town.place(73, y, Kind::Industry).unwrap();
    }

    let mut renderer = Readback::new().unwrap();
    let before = renderer.town_rgba(&town, 52, 57, 24, 0.).unwrap();
    capture("planned", &before);
    town.advance(6 * MONTH);
    assert!(town.population() > 0);
    let after = renderer.town_rgba(&town, 52, 57, 24, 0.).unwrap();
    capture("settled", &after);
    // At fixed animation time, a zoned plot changes and the river far
    // downstream stays put. Compare patches rather than backend-specific hashes.
    for (x, y, changed) in [
        (56, 59, true),
        (57, 62, true),
        (72, 62, true),
        (66, 64, false),
    ] {
        let differs = (0..40).any(|row| {
            let i = 4 * (960 * ((y - 57) * 40 + row) + (x - 52) * 40);
            before[i..i + 160] != after[i..i + 160]
        });
        assert_eq!(differs, changed, "lot {x}, {y}");
    }
    if std::env::var_os("EBBSTREET_CAPTURE_DIR").is_some() {
        capture(
            "district",
            &renderer.town_rgba(&town, 57, 61, 8, 0.).unwrap(),
        );
    }
}

#[test]
#[ignore = "requires an offscreen graphics adapter"]
fn cars_cross_cell_boundaries_without_skipping_the_seam() {
    use ebbstreet_engine::sandbox::{Kind, Town};
    let mut town = Town::new(42);
    town.place(56, 63, Kind::Power).unwrap();
    for x in 57..61 {
        town.place(x, 63, Kind::Road).unwrap();
    }
    let mut renderer = Readback::new().unwrap();
    let without_car = renderer.town_rgba(&town, 52, 57, 24, 0.).unwrap();
    let crossing = renderer.town_rgba(&town, 52, 57, 24, 0.7).unwrap();
    for x in [279, 280] {
        let i = 4 * (960 * 265 + x);
        assert_ne!(&crossing[i..i + 3], &without_car[i..i + 3]);
    }
}
