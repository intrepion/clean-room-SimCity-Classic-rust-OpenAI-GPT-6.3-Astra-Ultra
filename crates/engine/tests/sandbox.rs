use ebbstreet_engine::sandbox::{Kind, Town};

#[test]
fn only_streets_connected_to_a_station_support_growth() {
    let mut town = Town::new(42);
    town.place(55, 59, Kind::Power).unwrap();
    for x in [55, 56, 58] {
        town.place(x, 60, Kind::Road).unwrap();
    }
    for x in [56, 58, 60] {
        town.place(x, 61, Kind::Homes).unwrap();
    }
    town.advance(49);
    assert_eq!(town.population(), 0);
    town.advance(1);
    assert_eq!(town.tile(56, 61).level, 1);
    let far = town.tile(58, 61);
    assert!(far.access);
    assert!(!far.powered);
    assert_eq!(far.level, 0);
    assert!(!town.tile(60, 61).access);
    assert_eq!(town.population(), 20);
    town.place(57, 60, Kind::Road).unwrap();
    assert!(town.tile(58, 61).powered);
    town.advance(50);
    assert_eq!(town.tile(58, 61).level, 1);
}

#[test]
fn river_is_seeded_winding_and_does_not_cover_the_starting_site() {
    let town = Town::new(42);
    assert_eq!(town.seed(), 42);
    assert_ne!(town.tile(68, 64), Town::new(2).tile(68, 64));
    assert_eq!(town.tile(68, 64).kind, Kind::Water);
    assert_ne!(town.tile(68, 64), town.tile(68, 16));
    for y in 54..=72 {
        for x in 52..=65 {
            assert_eq!(town.tile(x, y).kind, Kind::Empty);
        }
    }
}

#[test]
fn placement_charges_once_and_rejects_impossible_sites() {
    let mut t = Town::new(42);
    assert_eq!(t.money(), 5000);
    for (i, kind) in [
        Kind::Road,
        Kind::Power,
        Kind::Homes,
        Kind::Industry,
        Kind::Shops,
        Kind::Park,
    ]
    .into_iter()
    .enumerate()
    {
        t.place(i as u32, 0, kind).unwrap();
    }
    t.place(66, 64, Kind::Bridge).unwrap();
    assert_eq!(t.money(), 4615);
    let before = t.clone();
    for (x, y, k) in [
        (0, 0, Kind::Road),
        (0, 0, Kind::Shops),
        (66, 64, Kind::Road),
        (68, 64, Kind::Power),
        (67, 64, Kind::Empty),
        (6, 0, Kind::Empty),
        (6, 0, Kind::Water),
        (6, 0, Kind::Bridge),
        (128, 0, Kind::Road),
        (0, u32::MAX, Kind::Road),
    ] {
        assert!(t.place(x, y, k).is_err());
        assert_eq!(t, before);
    }
    assert_eq!(t.tile(u32::MAX, 0), Default::default());
    assert_eq!(t.tile(0, 128), Default::default());
    t.place(66, 64, Kind::Empty).unwrap();
    assert_eq!(t.tile(66, 64).kind, Kind::Water);
    t.place(2, 0, Kind::Empty).unwrap();
    assert_eq!(t.tile(2, 0).kind, Kind::Empty);
    assert_eq!(Kind::Empty.cost(), 0);
    for col in 0..18 {
        t.place(col, 1, Kind::Power).unwrap();
    }
    assert!(t.place(18, 1, Kind::Power).is_err());
}

#[test]
fn local_jobs_relieve_demand_and_the_treasury_settles_monthly() {
    let mut t = Town::new(0);
    assert_eq!((t.tick(), t.tax(), t.balance()), (0, 8, 0));
    assert!(t.demand()[0] > 0);
    t.place(1, 1, Kind::Power).unwrap();
    for x in 1..=9 {
        t.place(x, 2, Kind::Road).unwrap();
    }
    for x in 1..=4 {
        t.place(x, 3, Kind::Homes).unwrap();
    }
    t.place(8, 3, Kind::Shops).unwrap();
    t.place(9, 3, Kind::Industry).unwrap();
    t.advance(50);
    assert_eq!((t.population(), t.jobs()), (80, 0));
    assert!(t.demand()[1] > 0);
    assert!(t.demand()[2] > 0);
    let funds = t.money();
    t.advance(50);
    assert_eq!(t.tick(), 100);
    assert_eq!(t.jobs(), 30);
    assert_eq!(t.balance(), 4);
    assert_eq!(t.money(), funds + 4);
    assert!(t.set_tax(21).is_err());
    assert_eq!(t.tax(), 8);
    t.set_tax(20).unwrap();
    assert!(t.demand()[0] < 0);
    t.advance(100);
    assert_eq!((t.population(), t.jobs()), (0, 0));
    assert!(t.balance() < 0);
    t.set_tax(0).unwrap();
    t.advance(50);
    assert_eq!(t.population(), 80);
}

#[test]
fn inspectors_explain_frontage_supply_and_land_value() {
    let mut t = Town::new(42);
    assert!(t.inspect(66, 64).contains("Water"));
    assert!(t.inspect(2, 3).contains("land"));
    t.place(2, 3, Kind::Homes).unwrap();
    assert!(t.inspect(2, 3).contains("road"));
    for x in 1..=4 {
        t.place(x, 2, Kind::Road).unwrap();
    }
    assert!(t.inspect(2, 3).contains("power"));
    assert!(t.inspect(2, 2).contains("power"));
    t.place(1, 1, Kind::Power).unwrap();
    assert!(t.inspect(2, 2).contains("Powered"));
    assert!(t.inspect(1, 1).contains("Power"));
    t.place(3, 3, Kind::Industry).unwrap();
    t.place(4, 3, Kind::Shops).unwrap();
    assert!(t.inspect(4, 3).contains("demand"));
    t.advance(200);
    assert!(t.jobs() > 0);
    assert_eq!(t.tile(2, 3).level, 1);
    assert!(t.inspect(2, 3).contains("park"));
    t.place(1, 3, Kind::Park).unwrap();
    assert!(t.inspect(1, 3).contains("Park"));
    assert!(t.inspect(2, 3).contains("grow"));
    t.advance(100);
    assert_eq!(t.tile(2, 3).level, 3);
    assert!(t.inspect(2, 3).contains("capacity"));
    t.set_tax(19).unwrap();
    assert!(t.inspect(2, 3).contains("tax"));
    t.set_tax(8).unwrap();
    t.place(1, 3, Kind::Empty).unwrap();
    t.advance(50);
    assert_eq!(t.tile(2, 3).level, 2);
    t.place(1, 1, Kind::Empty).unwrap();
    t.advance(150);
    assert_eq!((t.population(), t.jobs()), (0, 0));
}

#[test]
fn a_sandbox_save_replays_the_recorded_commands_including_removal_and_rate_changes() {
    let mut t = Town::new(42);
    t.place(66, 64, Kind::Bridge).unwrap();
    t.place(66, 64, Kind::Empty).unwrap();
    t.place(10, 5, Kind::Road).unwrap();
    t.place(10, 4, Kind::Power).unwrap();
    t.place(10, 6, Kind::Homes).unwrap();
    t.advance(58);
    t.set_tax(11).unwrap();
    t.advance(23);
    let text = t.save();
    let mut loaded = Town::load(&text).unwrap();
    assert_eq!(loaded, t);
    assert_eq!(loaded.hash(), t.hash());
    loaded.advance(20);
    assert_ne!(loaded.hash(), t.hash());
    t.advance(20);
    assert_eq!(loaded, t);
    assert_eq!(t.commands().len(), 6);
    assert_eq!(Town::replay(42, t.tick(), t.commands()).unwrap(), t);
}

#[test]
fn a_malformed_save_or_order_cannot_mutate_the_original_or_skip_validation() {
    use ebbstreet_engine::{MAX_ORDERS, MAX_SAVE_BYTES, MAX_TICKS, sandbox::Action};
    let text = Town::new(42).save();
    for bad in [
        String::new(),
        " ".repeat(MAX_SAVE_BYTES + 1),
        text.replace("\"sandbox\":1", "\"sandbox\":2"),
        text.replace("\"rules\":1", "\"rules\":0"),
        text.replace("\"seed\":42", "\"seed\":43"),
        text.replace("\"tick\":0", "\"tick\":100000001"),
        text.replace("\"orders\":[]", "\"orders\":[[0,{\"Tax\":25}]]"),
        text.replace(
            "\"orders\":[]",
            "\"orders\":[[0,{\"Place\":[129,0,\"Power\"]}]]",
        ),
    ] {
        assert!(Town::load(&bad).is_err());
    }
    let action = Action::Tax(8);
    assert!(Town::replay(42, 0, &[(1, action)]).is_err());
    assert!(Town::replay(42, 3, &[(2, action), (1, action)]).is_err());
    assert!(Town::replay(42, MAX_TICKS + 1, &[]).is_err());
    assert!(Town::replay(42, 1, &vec![(0, action); MAX_ORDERS + 1]).is_err());
    let mut full = Town::replay(42, 1, &vec![(0, action); MAX_ORDERS]).unwrap();
    assert!(full.save().len() < MAX_SAVE_BYTES);
    assert!(full.set_tax(10).is_err());
    assert!(full.place(0, 0, Kind::Homes).is_err());
}

#[test]
fn very_long_replays_remain_loadable_at_the_shared_tick_limit() {
    use ebbstreet_engine::MAX_TICKS;
    let mut town = Town::settled();
    let mut incremental = town.clone();
    for _ in 0..50 {
        incremental.advance(50);
    }
    town.advance(2500);
    assert_eq!(town, incremental);
    let money = town.money();
    let balance = town.balance();
    let month = town.tick() / 50;
    town.advance(u32::MAX);
    assert_eq!(town.tick(), MAX_TICKS);
    assert_eq!(
        town.money(),
        money + balance * ((MAX_TICKS / 50 - month) as i64)
    );
    assert_eq!(town, Town::load(&town.save()).unwrap());
}

#[test]
fn public_queries_at_the_city_boundary_cannot_wrap_frontage_around_rows() {
    let mut t = Town::new(u32::MAX);
    assert_eq!(t.inspect(128, 0), "Outside the map");
    assert_eq!(t.inspect(0, u32::MAX), "Outside the map");
    t.place(126, 126, Kind::Power).unwrap();
    t.place(127, 126, Kind::Road).unwrap();
    t.place(127, 127, Kind::Homes).unwrap();
    t.place(0, 127, Kind::Homes).unwrap();
    t.advance(50);
    assert_eq!(t.tile(127, 127).level, 1);
    assert_eq!(t.tile(0, 127).level, 0);
}

#[test]
fn every_seed_maps_a_new_river_and_it_broadens_downstream() {
    let t = Town::new(42);
    let other = Town::new(63);
    let channel = |town: &Town, y: u32| {
        (0..128)
            .filter(|&x| town.tile(x, y).kind == Kind::Water)
            .collect::<Vec<_>>()
    };
    assert_ne!(channel(&t, 64), channel(&other, 64));
    assert!(channel(&t, 127).len() > channel(&t, 64).len());
    for y in 1..128 {
        let current = channel(&t, y);
        let previous = channel(&t, y - 1);
        assert!(current.iter().any(|x| previous.contains(x)));
    }
}

#[test]
fn a_new_district_builds_gradually_and_vacant_lots_fill_before_the_towers_rise() {
    let district = |seed| {
        let mut t = Town::new(seed);
        t.place(0, 0, Kind::Power).unwrap();
        for x in 0..10 {
            t.place(x, 1, Kind::Road).unwrap();
            t.place(x, 2, Kind::Homes).unwrap();
            if x > 0 {
                t.place(x, 0, Kind::Industry).unwrap();
            }
        }
        t.advance(50);
        t
    };
    let mut town = district(42);
    assert_eq!(town.population(), 120);
    let first = |city: &Town| {
        (0..10)
            .filter(|&x| city.tile(x, 2).level > 0)
            .collect::<Vec<_>>()
    };
    assert_eq!(first(&town), first(&district(42)));
    assert_ne!(first(&town), first(&district(2)));
    town.advance(50);
    assert_eq!(town.jobs(), 60);
    town.advance(50);
    assert_eq!(first(&town).len(), 10);
}

#[test]
fn citywide_demand_shows_relative_shortages_even_in_large_towns() {
    let mut town = Town::settled();
    town.advance(1_000);
    let [homes, shops, industry] = town.demand();
    assert!(homes > 0 && homes < industry);
    assert!(industry < shops && shops < 100);
    town.set_tax(12).unwrap();
    assert!(town.demand()[0] < 0);
}

#[test]
fn bridges_carry_workers_and_power_until_the_crossing_is_broken() {
    let mut town = Town::settled();
    assert_eq!(town.hash(), 0x3ecd_6df0_444a_5b86);
    for x in 66..=68 {
        town.place(x, 64, Kind::Bridge).unwrap();
    }
    town.place(69, 64, Kind::Road).unwrap();
    town.place(69, 63, Kind::Homes).unwrap();
    town.advance(50);
    assert_eq!(town.tile(69, 63).level, 1);
    town.place(67, 64, Kind::Empty).unwrap();
    town.advance(50);
    assert_eq!(town.tile(69, 63).level, 0);
    town.place(67, 64, Kind::Bridge).unwrap();
    town.advance(3);
    town.set_tax(7).unwrap();
    town.advance(47);
    assert_eq!(town.tile(69, 63).level, 1);
    assert_eq!(Town::load(&town.save()).unwrap(), town);
    assert_eq!(town.hash(), 0xf1e4_ecb9_cac5_4e3f);
}

#[test]
fn a_full_history_of_edits_replays_to_the_expected_state() {
    use ebbstreet_engine::{MAX_ORDERS, sandbox::Action};
    let mut log = Town::settled().commands().to_vec();
    // Let the city earn a surplus, then alternate building and clearing a park.
    for kind in [Kind::Park, Kind::Empty]
        .into_iter()
        .cycle()
        .take(MAX_ORDERS - log.len())
    {
        log.push((500_000, Action::Place(0, 0, kind)));
    }
    let town = Town::replay(42, 500_050, &log).unwrap();
    assert_eq!(town.hash(), 0x1d93_6642_b323_acd4);
    let text = town.save();
    for _ in 0..3 {
        let start = std::time::Instant::now();
        let loaded = Town::load(&text).unwrap();
        let elapsed = start.elapsed();
        assert_eq!(loaded, town);
        println!("{} bytes, {} ns", text.len(), elapsed.as_nanos());
    }
}
