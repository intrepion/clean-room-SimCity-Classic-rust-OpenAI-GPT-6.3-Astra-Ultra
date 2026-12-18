use ebbstreet_engine::{City, Crossing};
use ebbstreet_gpui::Planner;

#[test]
fn build_a_ferry_then_step_one_shift_from_the_keyboard() {
    let mut planner = Planner::new(City::new(42));
    planner.press("2");
    planner.press("n");
    assert_eq!(planner.city.crossing(), Crossing::Ferry);
    assert_eq!(planner.city.money(), 55);
    assert_eq!(planner.city.tick(), 300);
}

#[test]
fn play_accumulates_subticks_and_stepping_returns_to_pause() {
    let mut p = Planner::new(City::new(42));
    p.press("space");
    p.press("+");
    p.update(std::time::Duration::from_millis(24));
    assert_eq!(p.city.tick(), 0);
    p.update(std::time::Duration::from_millis(1));
    assert_eq!(p.city.tick(), 1);
    p.press(".");
    p.update(std::time::Duration::from_secs(1));
    assert_eq!(p.city.tick(), 2);
}

#[test]
fn restart_takes_two_consecutive_presses_to_clear_the_city() {
    let mut p = Planner::new(City::new(42));
    p.press("5");
    p.press("r");
    assert!(p.city.homes());
    p.press("n");
    p.press("r");
    assert!(p.city.homes());
    p.press("r");
    assert_eq!(p.city, City::new(42));
}
