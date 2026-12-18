use ebbstreet_egui::Planner;
use ebbstreet_engine::{City, Crossing};
use egui::{Context, Event, Key, RawInput};

fn press(context: &Context, planner: &mut Planner, key: Key) {
    let input = RawInput {
        events: vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
        ..Default::default()
    };
    context
        .run_ui(input, |ui| planner.show(ui))
        .textures_delta
        .clear();
}

#[test]
fn keyboard_builds_a_ferry_without_advancing_time() {
    let mut planner = Planner::new(City::new(42));
    press(&Context::default(), &mut planner, Key::Num2);
    assert_eq!(planner.city().crossing(), Crossing::Ferry);
    assert_eq!(planner.city().money(), 54);
    assert_eq!(planner.city().tick(), 0);
}

#[test]
fn pause_speed_and_stepping_follow_fixed_ticks() {
    let ctx = Context::default();
    let mut p = Planner::new(City::new(42));
    p.elapse(std::time::Duration::from_secs(1));
    assert_eq!(p.city().tick(), 0);
    press(&ctx, &mut p, Key::Space);
    p.elapse(std::time::Duration::from_millis(50));
    press(&ctx, &mut p, Key::Plus);
    p.elapse(std::time::Duration::from_millis(113));
    assert_eq!(p.city().tick(), 5);
    press(&ctx, &mut p, Key::Period);
    p.elapse(std::time::Duration::from_secs(2));
    assert_eq!(p.city().tick(), 6);
}

#[test]
fn build_palette_exposes_crossing_tradeoffs_and_clickable_housing() {
    let mut planner = Planner::new(City::new(42));
    let ctx = Context::default();
    let mut frame = |events| {
        let mut frame = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900., 600.),
                )),
                events,
                ..Default::default()
            },
            |ui| planner.show(ui),
        );
        frame.textures_delta.clear();
        frame.shapes
    };
    let labels = frame(Vec::new());
    let pos = labels
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text().contains("Homes") => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        })
        .expect("Homes button");
    for pressed in [true, false] {
        frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
    assert!(planner.city().homes());
    assert_eq!(planner.city().money(), 20);
}

#[test]
fn high_water_forecast_warns_when_the_causeway_blocks_flour() {
    let ctx = Context::default();
    let mut planner = Planner::new(City::new(42));
    press(&ctx, &mut planner, Key::Num3);
    let mut output = ctx.run_ui(RawInput::default(), |ui| planner.show(ui));
    output.textures_delta.clear();
    assert!(
        output.shapes.iter().any(
            |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().contains("0 flour"))
        )
    );
}

#[test]
fn resetting_requires_confirmation_and_blocks_builds() {
    let ctx = Context::default();
    let mut p = Planner::new(City::new(42));
    press(&ctx, &mut p, Key::Num2);
    let expected = p.city().clone();
    press(&ctx, &mut p, Key::R);
    press(&ctx, &mut p, Key::Num1);
    assert_eq!(p.city(), &expected);
    press(&ctx, &mut p, Key::Enter);
    assert_eq!(p.city(), &City::new(42));
}

#[test]
fn save_creates_a_portable_file_and_never_overwrites_it() {
    let ctx = Context::default();
    let mut p = Planner::new(City::new(42));
    let dir = std::env::temp_dir().join(format!("ebbstreet-egui-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    press(&ctx, &mut p, Key::S);
    p.save_if_requested(&dir);
    let path = dir.join(format!("{:016x}.json", p.city().hash()));
    assert_eq!(ebbstreet_storage::load(&path).unwrap(), *p.city());
    std::fs::write(&path, "keep me").unwrap();
    press(&ctx, &mut p, Key::S);
    p.save_if_requested(&dir);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "keep me");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn fonts_cover_the_visible_english_controls_offline() {
    let ctx = Context::default();
    let mut p = Planner::new(City::new(42));
    press(&ctx, &mut p, Key::Num2);
    let mut out = ctx.run_ui(RawInput::default(), |ui| p.show(ui));
    out.textures_delta.clear();
    for item in out.shapes {
        if let egui::Shape::Text(t) = item.shape {
            let text = t.galley.text();
            assert!(
                ctx.fonts_mut(|f| f.has_glyphs(&egui::FontId::proportional(15.), text)),
                "Missing glyph for {text}"
            );
        }
    }
}

#[test]
#[ignore = "requires a desktop session and graphics adapter"]
fn graphical_ferry_matches_the_two_tick_headless_replay() {
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_ebbstreet-egui"))
        .args(["--replay", "2"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8(run.stdout).unwrap().trim(),
        "ticks=2 hash=33672fc7f241de1d"
    );
}
