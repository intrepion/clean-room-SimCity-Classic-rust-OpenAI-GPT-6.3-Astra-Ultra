use ebbstreet_engine::{City, Crossing};
use ebbstreet_slint::Planner;

#[test]
fn choosing_a_ferry_does_not_start_time() {
    let mut planner = Planner::new(City::new(42));
    planner.select("2");
    planner.elapse(std::time::Duration::from_secs(1));
    assert_eq!(
        (
            planner.city.crossing(),
            planner.city.money(),
            planner.city.tick()
        ),
        (Crossing::Ferry, 54, 0)
    );
}

#[test]
fn speed_controls_retain_fractional_time_and_step_pauses_play() {
    let mut game = Planner::new(City::new(42));
    game.select("+");
    game.select(" ");
    for _ in 0..10 {
        game.elapse(std::time::Duration::from_millis(10))
    }
    game.select(".");
    game.elapse(std::time::Duration::from_secs(1));
    assert_eq!(game.city.tick(), 5);
}

#[test]
fn each_project_changes_the_forecast_or_reports_the_reason_it_could_not() {
    let mut game = Planner::new(City::new(42));
    game.select("3");
    assert_eq!(game.city.crossing(), Crossing::Causeway);
    game.select("4");
    assert!(!game.message.is_empty());
    game.select("1");
    game.select("5");
    assert_eq!(game.city.crossing(), Crossing::Lane);
    assert!(game.city.homes());
    game.select("r");
    assert!(game.city.homes());
    game.select("r");
    assert!(!game.city.homes());
}

#[test]
fn snapshots_leave_an_existing_copy_intact() {
    let mut game = Planner::new(City::new(42));
    game.select("2");
    let dir = std::env::temp_dir().join(format!("ebbstreet-slint-{}", std::process::id()));
    let filename = game.save(&dir).unwrap();
    assert_eq!(
        game.save(&dir).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert_eq!(ebbstreet_storage::load(&filename).unwrap(), game.city);
    std::fs::remove_file(filename).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
