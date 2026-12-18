use ebbstreet_engine::{City, Crossing};
use ebbstreet_raw::Session;
use std::time::Duration;

#[test]
fn placing_the_ferry_while_paused_leaves_the_player_time_to_read_the_forecast() {
    let mut game = Session::new(City::new(42));
    game.key("2");
    game.elapse(Duration::from_secs(30));
    assert_eq!(
        (game.city.crossing(), game.city.money(), game.city.tick()),
        (Crossing::Ferry, 54, 0)
    );
}

#[test]
fn accelerated_and_single_steps_keep_fractional_time_and_ignore_paused_time() {
    let mut game = Session::new(City::new(42));
    game.key(" ");
    game.key("+");
    game.elapse(Duration::from_millis(24));
    assert_eq!(game.city.tick(), 0);
    game.elapse(Duration::from_millis(76));
    assert_eq!(game.city.tick(), 4);
    game.key(" ");
    game.key(".");
    game.elapse(Duration::from_secs(10));
    assert_eq!(game.city.tick(), 5);
}

#[test]
fn physical_clicks_hit_the_same_build_and_speed_commands_after_resize() {
    let mut game = Session::new(City::new(42));
    game.click([1920, 1200], [600., 1056.]);
    game.click([1920, 1200], [1580., 1150.]);
    game.elapse(Duration::from_secs(1));
    assert_eq!(
        (game.city.crossing(), game.city.tick()),
        (Crossing::Ferry, 10)
    );
}

#[test]
fn the_plan_bar_offers_every_crossing_and_preserves_cash_on_failure() {
    let mut game = Session::new(City::new(42));
    game.key("3");
    assert_eq!(game.city.crossing(), Crossing::Causeway);
    game.key("4");
    assert_eq!(game.city.money(), 60);
    game.key("1");
    assert_eq!(game.city.crossing(), Crossing::Lane);
    game.key("5");
    assert!(game.city.homes());
    game.key("r");
    assert!(game.city.homes());
    game.key("r");
    assert!(!game.city.homes());
}

#[test]
fn raw_overlay_draws_the_controls_without_mutating_the_city() {
    let mut mesh = ebbstreet_graphics::Mesh::new(960, 600);
    let game = Session::new(City::new(42));
    let before = game.city.hash();
    game.hud(&mut mesh);
    assert!(mesh.vertex_count() > 0);
    assert_eq!(game.city.hash(), before);
}

#[test]
fn exported_snapshots_can_be_imported_without_overwriting_a_previous_save() {
    let dir = std::env::temp_dir().join(format!("ebbstreet-raw-test-{}", std::process::id()));
    let mut game = Session::new(City::new(42));
    game.key("2");
    let path = game.export(&dir).unwrap();
    assert_eq!(ebbstreet_storage::load(&path).unwrap(), game.city);
    assert_eq!(
        game.export(&dir).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
