use ebbstreet_graphics::Chart;

#[test]
fn at_widescreen_the_crossing_stays_at_the_window_center() {
    let chart = Chart::new(1920, 1080);
    assert_eq!(chart.point(480.0, 300.0), [960.0, 540.0]);
}

#[test]
fn high_water_inundates_the_unbuilt_crossing() {
    use ebbstreet_graphics::{Harbor, Mesh};
    let mut mesh = Mesh::new(960, 600);
    let low = Harbor::default();
    low.paint(&mut mesh, 0.);
    let ebb = mesh.vertex_count();
    assert!(ebb > 0);
    mesh.clear();
    Harbor { high: true, ..low }.paint(&mut mesh, 0.);
    assert_ne!(ebb, mesh.vertex_count());
}

#[test]
fn the_engine_supplies_the_current_water_level() {
    use ebbstreet_graphics::Harbor;
    let mut city = ebbstreet_engine::City::new(42);
    city.advance(300);
    assert!(Harbor::from(&city).high);
}

#[test]
fn the_map_shows_builds_and_animates_without_advancing_the_city() {
    use ebbstreet_engine::{City, Command, Crossing};
    use ebbstreet_graphics::{Harbor, Mesh};
    let mut city = City::new(42);
    let draw = |city: &City, t| {
        let mut mesh = Mesh::new(960, 600);
        Harbor::from(city).paint(&mut mesh, t);
        mesh
    };
    let lane = draw(&city, 0.);
    city.apply(Command::Build(Crossing::Ferry)).unwrap();
    let ferry = draw(&city, 0.);
    assert!(lane != ferry);
    city.apply(Command::Homes).unwrap();
    assert!(ferry != draw(&city, 0.));
    assert!(draw(&city, 0.) != draw(&city, 1.));
    assert_eq!(city.tick(), 0);
}

#[cfg(feature = "window")]
#[test]
fn the_shared_graphical_replay_matches_the_headless_ferry_run() {
    let mut city = ebbstreet_graphics::window::ferry();
    city.advance(6000);
    assert_eq!(city.hash(), 0x76fa_8d44_ed99_6bd5);
}

#[test]
fn drawing_a_map_in_a_panel_leaves_the_hud_at_window_scale() {
    use ebbstreet_graphics::Mesh;
    let mut expected = Mesh::new(960, 600);
    expected.rect(0., 60., 768., 480., 0);
    expected.rect(768., 0., 192., 600., 1);
    let mut actual = Mesh::new(960, 600);
    actual.panel(0., 60., 0.8, |map| map.rect(0., 0., 960., 600., 0));
    actual.rect(768., 0., 192., 600., 1);
    assert!(actual == expected);
}
