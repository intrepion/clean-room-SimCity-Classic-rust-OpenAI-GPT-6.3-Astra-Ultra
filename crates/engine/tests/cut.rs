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

#[test]
fn seed_42_ferry_fingerprint_matches_the_v1_integer_layout() {
    let mut city = City::new(42);
    city.apply(Command::Build(Crossing::Ferry)).unwrap();
    city.advance(6000);
    assert_eq!(
        (city.money(), city.flour(), city.loaves(), city.shifts()),
        (54, 44, 100, 20)
    );
    assert_eq!(city.hash(), 0x76fa_8d44_ed99_6bd5);
}

#[test]
fn replay_respects_same_tick_order_and_omits_rejected_orders() {
    let mut city = City::new(567);
    city.advance(62);
    city.apply(Command::Build(Crossing::Causeway)).unwrap();
    city.apply(Command::Build(Crossing::Lane)).unwrap();
    assert_eq!(
        city.apply(Command::Build(Crossing::Lane)),
        Err(Error::AlreadyBuilt)
    );
    city.advance(301);
    city.apply(Command::Homes).unwrap();
    city.advance(100);
    assert_eq!(city.commands().len(), 3);
    assert_eq!(City::replay(567, 463, city.commands()).unwrap(), city);
}

#[test]
fn mid_shift_json_save_reloads_and_continues_exactly() {
    let mut city = City::new(u64::MAX);
    city.advance(281);
    city.apply(Command::Build(Crossing::Ferry)).unwrap();
    let mut loaded = City::load(&city.save()).unwrap();
    assert_eq!(loaded, city);
    city.advance(5719);
    loaded.advance(5719);
    assert_eq!(loaded.hash(), city.hash());
}

#[test]
fn unknown_versions_are_rejected_even_if_the_city_hash_is_valid() {
    let save = City::new(1).save();
    for field in ["version", "rules"] {
        let mut value: serde_json::Value = serde_json::from_str(&save).unwrap();
        value[field] = 99.into();
        assert_eq!(City::load(&value.to_string()), Err(Error::Version));
    }
}

#[test]
fn imports_reject_inconsistent_history_even_when_snapshot_matches_its_hash() {
    let mut city = City::new(42);
    city.apply(Command::Homes).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&city.save()).unwrap();
    value["city"]["commands"] = serde_json::json!([]);
    assert_eq!(City::load(&value.to_string()), Err(Error::InvalidReplay));
}

#[test]
fn untrusted_replay_work_is_bounded_before_stepping() {
    assert_eq!(
        City::replay(1, 0, &vec![(0, Command::Homes); MAX_ORDERS + 1]),
        Err(Error::Limit)
    );
    assert_eq!(
        City::replay(42, u64::MAX, &[(0, Command::Build(Crossing::Bridge))]),
        Err(Error::Limit)
    );
    assert_eq!(
        City::load(&" ".repeat(4 * 1024 * 1024 + 1)),
        Err(Error::Limit)
    );
}

#[test]
fn invalid_inputs_explain_the_failure_and_do_not_change_the_city() {
    let mut city = City::new(1);
    city.apply(Command::Build(Crossing::Causeway)).unwrap();
    city.apply(Command::Build(Crossing::Ferry)).unwrap();
    let snapshot = city.clone();
    assert_eq!(
        city.apply(Command::Homes).unwrap_err().to_string(),
        "Insufficient funds"
    );
    assert_eq!(city, snapshot);
    assert_eq!(
        city.apply(Command::Build(Crossing::Ferry))
            .unwrap_err()
            .to_string(),
        "Already built"
    );
    assert_eq!(
        City::load("{").unwrap_err().to_string(),
        "Invalid city save"
    );
    let altered = city.save().replace("\"money\":44", "\"money\":45");
    assert_eq!(City::load(&altered), Err(Error::InvalidSave));
    let reversed = [(1, Command::Homes), (0, Command::Build(Crossing::Ferry))];
    assert_eq!(
        City::replay(1, 1, &reversed).unwrap_err().to_string(),
        "Invalid command history"
    );
    assert_eq!(City::replay(1, 0, &reversed), Err(Error::InvalidReplay));
    assert_eq!(Error::Limit.to_string(), "City exceeds scenario limits");
    assert_eq!(
        Error::Version.to_string(),
        "Unsupported save or rules version"
    );
}

#[test]
fn forecasts_and_chunking_cannot_change_one_hundred_generated_histories() {
    for seed in 0..100 {
        let mut city = City::new(seed);
        let choices = [
            Command::Homes,
            Command::Build(Crossing::Ferry),
            Command::Build(Crossing::Lane),
            Command::Build(Crossing::Bridge),
            Command::Build(Crossing::Causeway),
        ];
        for i in 0..25 {
            let action = choices[((seed * 37 + i * 13) % 5) as usize];
            let preview = city.preview(action);
            let result = city.apply(action);
            assert_eq!(preview, result.map(|_| city.clone()));
            city.advance((seed * 137 + i * 41) % 937);
        }
        assert_eq!(
            City::replay(seed, city.tick(), city.commands()).unwrap(),
            city
        );
        assert_eq!(City::load(&city.save()).unwrap(), city);
    }
}

#[test]
fn long_sessions_stop_safely_at_the_documented_save_limits() {
    let mut city = City::new(1);
    city.advance(MAX_TICKS);
    city.step();
    assert_eq!(city.tick(), MAX_TICKS);
    for _ in 0..MAX_ORDERS / 2 {
        city.apply(Command::Build(Crossing::Causeway)).unwrap();
        city.apply(Command::Build(Crossing::Lane)).unwrap();
    }
    assert_eq!(city.apply(Command::Homes), Err(Error::Limit));
    assert!(city.save().len() <= 4 * 1024 * 1024);
    assert_eq!(City::load(&city.save()).unwrap(), city);
}

#[test]
fn an_insolvent_bakery_cannot_win_even_when_both_output_targets_are_met() {
    let mut city = City::new(14);
    city.apply(Command::Homes).unwrap();
    city.apply(Command::Build(Crossing::Ferry)).unwrap();
    city.advance(4800);
    // Four rebuilds spend 40 coins. The blocked channel leaves just five flour.
    for _ in 0..3 {
        city.apply(Command::Build(Crossing::Causeway)).unwrap();
        city.apply(Command::Build(Crossing::Lane)).unwrap();
    }
    city.apply(Command::Build(Crossing::Causeway)).unwrap();
    city.advance(1200);
    assert_eq!((city.loaves(), city.shifts(), city.money()), (122, 17, -2));
    assert_eq!(city.status(), Status::Lost);
}

#[test]
fn an_exact_budget_can_build_homes_and_reopen_a_lane_in_debt() {
    let mut city = City::new(42);
    assert!(!city.homes());
    for action in [Crossing::Causeway, Crossing::Lane, Crossing::Causeway] {
        city.apply(Command::Build(action)).unwrap();
    }
    assert_eq!(city.money(), 50);
    city.apply(Command::Homes).unwrap();
    city.advance(1800);
    assert!(city.money() < 0);
    city.apply(Command::Build(Crossing::Lane)).unwrap();
    assert_eq!(city.crossing(), Crossing::Lane);
}

#[test]
fn a_valid_document_may_fill_the_entire_four_mib_import_budget() {
    let city = City::new(42);
    let mut save = city.save();
    save.push_str(&" ".repeat(4_194_304 - save.len()));
    assert_eq!(City::load(&save).unwrap(), city);
}
