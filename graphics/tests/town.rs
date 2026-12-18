use ebbstreet_engine::sandbox::{Kind, Town};
use ebbstreet_graphics::{Mesh, paint_town};

fn view(town: &Town, left: u32, top: u32, cols: u32, seconds: f32) -> Mesh {
    let mut mesh = Mesh::new(960, 600);
    paint_town(&mut mesh, town, left, top, cols, seconds);
    mesh
}

#[test]
fn natural_ground_and_water_stay_fixed_to_the_seed_and_camera() {
    let terrain = Town::new(42);
    for cols in [8, 16, 24, 32, 40, 48] {
        let start = view(&terrain, 52, 57, cols, 0.);
        assert!(start.vertex_count() > 0);
        assert!(start == view(&terrain, 52, 57, cols, 0.));
        assert!(start != view(&terrain, 53, 57, cols, 0.));
        assert!(start != view(&Town::new(103), 52, 57, cols, 0.));
    }
}

#[test]
fn river_ripples_move_even_before_any_roads_are_laid() {
    let town = Town::new(42);
    assert!(view(&town, 64, 62, 8, 0.) != view(&town, 64, 62, 8, 1.));
}

#[test]
fn landmark_shapes_break_up_the_west_bank_before_development() {
    let town = Town::new(42);
    let crowded = view(&town, 52, 57, 8, 0.);
    let open = view(&town, 57, 66, 8, 0.);
    // Vegetation, outcrops and clearings change geometry, not only tint.
    assert_ne!(crowded.vertex_count(), open.vertex_count());
}

#[test]
fn a_road_reaches_the_next_street_even_at_the_camera_edge() {
    let mut town = Town::new(42);
    town.place(59, 59, Kind::Road).unwrap();
    let before = view(&town, 52, 57, 8, 0.);
    town.place(60, 59, Kind::Road).unwrap();
    assert!(before != view(&town, 52, 57, 8, 0.));
}

#[test]
fn each_buildable_lot_has_its_own_silhouette_before_growth() {
    let town = Town::new(42);
    let mut prior = vec![view(&town, 52, 57, 8, 0.)];
    for k in [
        Kind::Road,
        Kind::Homes,
        Kind::Shops,
        Kind::Industry,
        Kind::Park,
        Kind::Power,
    ] {
        let mut altered = Town::new(42);
        altered.place(55, 59, k).unwrap();
        let mesh = view(&altered, 52, 57, 8, 0.);
        assert!(!prior.contains(&mesh), "{k:?} has no distinct appearance");
        prior.push(mesh);
    }
}
