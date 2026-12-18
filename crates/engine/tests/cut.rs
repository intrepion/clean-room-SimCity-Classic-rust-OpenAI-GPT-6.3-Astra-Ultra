use ebbstreet_engine::*;

#[test]
fn bakers_walk_at_low_water_then_yield_to_barges_at_high_water() {
    let mut city = City::new(42);
    assert_eq!(city.forecast(city.tide()).workers, 6);
    city.advance(299);
    assert_eq!(city.tide(), Tide::Low);
    city.step();
    assert_eq!(city.tick(), 300);
    assert_eq!(city.tide(), Tide::High);
    assert_eq!(city.forecast(city.tide()).workers, 0);
}

#[test]
fn the_first_low_shift_bakes_six_loaves_and_pays_two_coins_upkeep() {
    let mut city = City::new(42);
    city.advance(299);
    assert_eq!((city.loaves(), city.flour(), city.money()), (0, 6, 70));
    city.step();
    assert_eq!(
        (city.loaves(), city.flour(), city.money(), city.shifts()),
        (6, 0, 74, 1)
    );
}

#[test]
fn the_barge_brings_the_forecast_amount_even_when_the_bakery_is_empty() {
    let mut city = City::new(42);
    assert_eq!(city.forecast(Tide::Low).delivery, 0);
    let arrival = city.forecast(Tide::High).delivery;
    assert!((12..=16).contains(&arrival));
    city.advance(600);
    assert_eq!(
        (city.flour(), city.shifts(), city.money()),
        (arrival, 1, 72)
    );
    assert_ne!(city.forecast(Tide::High).delivery, arrival);
}

#[test]
fn ferry_preview_funds_a_four_baker_shift_without_spending_the_players_money() {
    let city = City::new(42);
    let mut proposal = city.preview(Command::Build(Crossing::Ferry)).unwrap();
    assert_eq!(city.money(), 70);
    assert_eq!(city.crossing(), Crossing::Lane);
    assert_eq!(proposal.money(), 54);
    proposal.advance(600);
    assert_eq!(
        (proposal.loaves(), proposal.money(), proposal.shifts()),
        (10, 54, 2)
    );
}

#[test]
fn a_filled_causeway_stops_barges_but_can_be_reopened() {
    let mut city = City::new(5);
    city.apply(Command::Build(Crossing::Causeway)).unwrap();
    assert_eq!(
        city.forecast(Tide::High),
        Forecast {
            workers: 6,
            delivery: 0,
            upkeep: 2
        }
    );
    city.advance(600);
    assert_eq!((city.flour(), city.money()), (0, 62));
    city.apply(Command::Build(Crossing::Lane)).unwrap();
    assert!(city.forecast(Tide::High).delivery > 0);
}

#[test]
fn the_high_bridge_requires_savings_and_keeps_both_routes_open() {
    let mut city = City::new(42);
    let before = city.clone();
    let bridge = Command::Build(Crossing::Bridge);
    assert_eq!(city.apply(bridge), Err(Error::Funds));
    assert_eq!(city, before);
    city.advance(15 * 600);
    city.apply(bridge).unwrap();
    assert_eq!(city.money(), 0);
    let view = city.forecast(Tide::High);
    assert_eq!((view.workers, view.upkeep), (6, 3));
    assert!(view.delivery > 0);
}

#[test]
fn building_close_to_work_provides_a_second_strategy_without_double_charging() {
    let mut city = City::new(42);
    city.apply(Command::Homes).unwrap();
    assert!(city.homes());
    assert_eq!(city.apply(Command::Homes), Err(Error::AlreadyBuilt));
    assert_eq!(city.money(), 20);
    assert_eq!(city.forecast(Tide::Low).workers, 9);
    assert_eq!(city.forecast(Tide::High).workers, 3);
}

#[test]
fn challenge_grades_at_cycle_ten_and_freezes_the_result_during_free_play() {
    for (command, expected) in [
        (None, Status::Lost),
        (Some(Command::Homes), Status::Won),
        (Some(Command::Build(Crossing::Ferry)), Status::Won),
    ] {
        let mut city = City::new(42);
        if let Some(command) = command {
            city.apply(command).unwrap();
        }
        city.advance(5999);
        assert_eq!(city.status(), Status::Playing);
        city.step();
        assert_eq!(city.status(), expected);
        city.advance(6000);
        assert_eq!(city.status(), expected);
    }
}
