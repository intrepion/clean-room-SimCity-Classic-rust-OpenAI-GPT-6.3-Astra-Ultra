use std::process::Command;

#[test]
fn a_missing_snapshot_returns_an_error_before_opening_a_window() {
    let result = Command::new(env!("CARGO_BIN_EXE_ebbstreet-raw"))
        .args(["--load", "missing.json"])
        .output()
        .unwrap();
    assert!(!result.status.success());
}

#[test]
#[ignore = "requires a display and a graphics adapter"]
fn presents_the_replay_and_reports_the_ferry_hash() {
    let result = Command::new(env!("CARGO_BIN_EXE_ebbstreet-raw"))
        .args(["--replay", "2"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "ticks=2 hash=33672fc7f241de1d"
    );
}
