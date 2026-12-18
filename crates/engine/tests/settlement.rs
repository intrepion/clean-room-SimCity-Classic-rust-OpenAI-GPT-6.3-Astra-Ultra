use ebbstreet_engine::sandbox::{Kind, Town};

#[test]
fn the_riverside_starter_leaves_room_to_extend_a_powered_street() {
    let mut town = Town::settled();
    assert!(town.population() > 0);
    assert!(town.money() >= 3_000);
    assert_eq!(town.tile(65, 64).kind, Kind::Road);
    assert_eq!(town.tile(65, 63).kind, Kind::Empty);
    town.place(65, 63, Kind::Homes).unwrap();
    assert!(town.tile(65, 63).powered);
}
