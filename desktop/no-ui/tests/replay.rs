use std::process::Command;

#[test]
fn rejects_an_empty_visual_workload_before_opening_a_window() {
    let result = Command::new(env!("CARGO_BIN_EXE_ebbstreet-no-ui"))
        .args(["--replay", "0"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("ticks"));
}

#[test]
#[ignore = "requires a display and a graphics adapter"]
fn opens_a_surface_draws_the_crossing_and_reports_the_tick() {
    let result = Command::new(env!("CARGO_BIN_EXE_ebbstreet-no-ui"))
        .args(["--replay", "2"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("ticks=2 hash="));
}
