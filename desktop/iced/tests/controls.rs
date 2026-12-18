use ebbstreet_engine::City;
use ebbstreet_iced::{Action, Planning};

#[test]
fn the_ferry_card_spends_sixteen_coins() {
    let mut plan = Planning::new(City::new(42));
    plan.update(Action::shortcut("2").unwrap());
    assert_eq!(plan.city().money(), 54);
}

#[test]
fn numbered_projects_report_insufficient_funds_without_building() {
    let mut plan = Planning::new(City::new(42));
    plan.update(Action::shortcut("4").unwrap());
    assert_eq!(plan.notice(), "Insufficient funds");
    assert_eq!(plan.city(), &City::new(42));
    plan.update(Action::shortcut("5").unwrap());
    assert!(plan.city().homes());
    assert_eq!(plan.notice(), "");
}

#[test]
fn paused_time_and_accelerated_play_reach_the_native_replay_hash() {
    use std::time::Duration;
    let mut plan = Planning::new(City::new(42));
    plan.update(Action::shortcut("2").unwrap());
    plan.elapse(Duration::from_secs(100));
    plan.update(Action::shortcut(" ").unwrap());
    plan.update(Action::shortcut("+").unwrap());
    plan.update(Action::shortcut("+").unwrap());
    plan.elapse(Duration::from_millis(37_499));
    assert_eq!(plan.city().tick(), 5999);
    plan.update(Action::shortcut(".").unwrap());
    assert!(!plan.playing());
    assert_eq!(plan.city().hash(), 0x76fa_8d44_ed99_6bd5);
}

#[test]
fn new_game_is_confirmed_twice_and_cancelled_by_other_controls() {
    let mut plan = Planning::new(City::new(42));
    for key in ["2", "r", "-", "r"] {
        plan.update(Action::shortcut(key).unwrap());
    }
    assert_eq!(plan.city().money(), 54);
    plan.update(Action::shortcut("r").unwrap());
    assert_eq!(plan.city(), &City::new(42));
}

#[test]
fn save_uses_a_fresh_file_and_preserves_an_existing_city() {
    let mut plan = Planning::new(City::new(42));
    let dir = std::env::temp_dir().join(format!("ebbstreet-iced-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    plan.update(Action::shortcut("5").unwrap());
    let path = plan.save(&dir).unwrap();
    assert_eq!(ebbstreet_storage::load(&path).unwrap(), *plan.city());
    assert_eq!(
        plan.save(&dir).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
#[ignore = "needs a headless Iced adapter"]
fn clicking_a_real_iced_button_updates_the_bakery_forecast() {
    let mut plan = Planning::new(City::new(42));
    let mut ui = iced_test::simulator(plan.view(None));
    ui.click("Ferry").unwrap();
    for action in ui.into_messages() {
        plan.update(action);
    }
    assert_eq!(plan.city().money(), 54);
    let mut ui = iced_test::simulator(plan.view(None));
    assert!(ui.find("4 at high tide").is_ok());
}

#[test]
#[ignore = "software or hardware GPU required for an Iced UI capture"]
fn the_chart_and_iced_widgets_are_visible_at_the_minimum_window_size() {
    let plan = Planning::new(City::new(42));
    let mut renderer = ebbstreet_graphics::Readback::new().unwrap();
    let rgba = renderer.rgba(plan.city(), 0.0).unwrap();
    let chart = iced::widget::image::Handle::from_rgba(960, 600, rgba);
    let mut ui = iced_test::Simulator::with_size(
        Default::default(),
        iced::Size::new(800., 500.),
        plan.view(Some(chart)),
    );
    ui.click("Step").unwrap();
    ui.click("Ferry").unwrap();
    if let Some(dir) = std::env::var_os("EBBSTREET_CAPTURE_DIR") {
        // Warm up the asynchronous Iced texture cache before capturing.
        let _ = ui.snapshot(&iced::Theme::Light).unwrap();
        let shot = ui.snapshot(&iced::Theme::Light).unwrap();
        assert!(
            shot.matches_image(std::path::Path::new(&dir).join("iced"))
                .unwrap()
        );
    }
}
