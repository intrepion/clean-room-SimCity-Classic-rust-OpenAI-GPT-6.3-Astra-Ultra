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
        if let Ok(dir) = std::env::var("EBBSTREET_CAPTURE_DIR") {
            let name = if water { "high" } else { "low" };
            let file = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
            let mut encoder = png::Encoder::new(file, 960, 600);
            encoder.set_color(png::ColorType::Rgba);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&frame)
                .unwrap();
        }
        city.advance(300);
    }
}
