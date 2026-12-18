use ebbstreet_engine::sandbox::{Kind, Town};
use ebbstreet_raw::Planner;

#[test]
fn a_drag_draws_an_unbroken_road_at_any_resolution() {
    let mut plan = Planner::new(Town::new(42));
    // A 960x600 chart centered within a window twice that size plus side gutters.
    let window = [2000, 1200];
    plan.press(window, [200., 600.]);
    plan.drag(window, [456., 600.]);
    plan.release();
    plan.drag(window, [520., 600.]);
    for x in 54..=58 {
        assert_eq!(plan.town().tile(x, 64).kind, Kind::Road);
    }
    assert_eq!(plan.town().tile(59, 64).kind, Kind::Empty);
}

#[test]
fn tools_let_a_player_zone_powered_housing_with_pointer_and_keys() {
    let mut plan = Planner::new(Town::new(42));
    let window = [960, 600];
    plan.press(window, [80., 300.]);
    plan.key("2");
    plan.press(window, [80., 332.]);
    // Third palette slot, Homes. A held button stays off the map.
    plan.press(window, [800., 202.]);
    plan.drag(window, [80., 236.]);
    plan.press(window, [80., 268.]);
    let home = plan.town().tile(54, 63);
    assert_eq!(home.kind, Kind::Homes);
    assert!(home.access && home.powered);
    assert_eq!(plan.town().tile(54, 62).kind, Kind::Empty);
}

#[test]
fn keyboard_placement_at_zoom_and_map_edges_matches_the_pointer() {
    let mut plan = Planner::new(Town::new(42));
    // Place a road just east of the starting cursor.
    plan.key("right");
    plan.key("+");
    plan.key("enter");
    assert_eq!(plan.town().tile(65, 64).kind, Kind::Road);
    for _ in 0..140 {
        plan.key("up");
        plan.key("left");
    }
    plan.key("enter");
    assert_eq!(plan.town().tile(0, 0).kind, Kind::Road);
    plan.key("8");
    plan.press([960, 600], [1., 61.]);
    assert_eq!(plan.town().tile(0, 0).kind, Kind::Empty);
}

#[test]
fn pacing_buttons_share_month_boundaries_with_the_keyboard() {
    use std::time::Duration;
    let mut plan = Planner::new(Town::new(42));
    let second = Duration::from_secs(1);
    plan.elapse(second);
    assert_eq!(plan.town().tick(), 0);
    plan.key(" ");
    plan.key("f");
    plan.elapse(second);
    assert_eq!(plan.town().tick(), 40);
    plan.press([960, 600], [680., 570.]); // next month
    plan.elapse(second);
    assert!(!plan.playing());
    assert_eq!(plan.town().tick(), 50);
}

#[test]
fn tax_buttons_and_keys_have_the_same_limits() {
    let mut plan = Planner::new(Town::new(42));
    let initial = plan.town().tax();
    plan.press([960, 600], [740., 30.]);
    assert_eq!(plan.town().tax(), initial + 1);
    plan.key("[");
    assert_eq!(plan.town().tax(), initial);
    for _ in 0..25 {
        plan.key("]");
    }
    assert_eq!(plan.town().tax(), 20);
    for _ in 0..25 {
        plan.press([960, 600], [636., 30.]);
    }
    assert_eq!(plan.town().tax(), 0);
}

#[test]
fn inspect_follows_the_pointer_and_explains_an_empty_zone_without_spending() {
    let mut plan = Planner::new(Town::new(42));
    let window = [960, 600];
    plan.key("3");
    plan.press(window, [80., 300.]);
    let before = plan.town().hash();
    plan.key("9");
    plan.drag(window, [80., 332.]);
    assert!(!plan.message().to_lowercase().contains("road"));
    plan.drag(window, [80., 300.]);
    assert!(plan.message().to_lowercase().contains("road"));
    plan.press(window, [80., 300.]);
    assert_eq!(plan.town().hash(), before);
}

#[test]
fn clearing_a_town_requires_two_consecutive_requests() {
    let mut plan = Planner::new(Town::settled());
    let original = plan.town().hash();
    plan.key("r");
    plan.key("1");
    plan.key("r");
    assert_eq!(plan.town().hash(), original);
    plan.key("r");
    assert_eq!(plan.town().hash(), Town::new(42).hash());
}

#[test]
fn saving_the_same_town_preserves_the_first_file() {
    let plan = Planner::new(Town::settled());
    let dir = std::env::temp_dir().join(format!("ebbstreet-raw-town-{}", std::process::id()));
    let path = plan.export(&dir).unwrap();
    assert_eq!(
        ebbstreet_storage::load_town(&path).unwrap().hash(),
        plan.town().hash()
    );
    assert_eq!(
        plan.export(&dir).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn toolbar_highlights_and_inspector_are_visual_only() {
    let mut plan = Planner::new(Town::settled());
    let initial = plan.town().hash();
    let mut frame = ebbstreet_graphics::Mesh::new(960, 600);
    plan.draw(&mut frame);
    assert!(frame.vertex_count() > 0);
    let mut inspected = ebbstreet_graphics::Mesh::new(960, 600);
    plan.key("9");
    plan.draw(&mut inspected);
    assert!(frame != inspected);
    assert_eq!(plan.town().hash(), initial);
}

#[test]
fn dragging_the_map_moves_a_site_without_building_anything() {
    let window = [960, 600];
    let mut plan = Planner::new(Town::new(42));
    let before = plan.town().hash();
    plan.key("0");
    plan.press(window, [200., 300.]);
    plan.drag(window, [136., 332.]);
    plan.release();
    assert_eq!(plan.town().hash(), before);
    plan.key("1");
    plan.press(window, [80., 300.]);
    assert_eq!(plan.town().tile(56, 63).kind, Kind::Road);
}

#[test]
fn selecting_pan_by_mouse_disarms_the_construction_tool() {
    let window = [960, 600];
    let mut plan = Planner::new(Town::new(42));
    plan.press(window, [912., 30.]);
    plan.press(window, [80., 300.]);
    assert_eq!(plan.town().tile(54, 64).kind, Kind::Empty);
}

#[test]
fn wheel_zoom_keeps_the_pointer_over_the_same_lot() {
    let mut plan = Planner::new(Town::new(42));
    let size = [960, 600];
    let cursor = [80., 300.];
    plan.drag(size, cursor);
    plan.wheel(size, cursor, true);
    plan.press(size, cursor);
    assert_eq!(plan.town().tile(54, 64).kind, Kind::Road);
}

#[test]
fn continuing_an_existing_street_reports_the_last_successful_site() {
    let size = [960, 600];
    let mut plan = Planner::new(Town::new(42));
    plan.press(size, [80., 300.]);
    plan.release();
    plan.press(size, [80., 300.]);
    plan.drag(size, [144., 300.]);
    assert_eq!(plan.message(), plan.town().inspect(56, 64));
}
