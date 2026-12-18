use std::process::Command;

#[test]
fn invalid_replay_is_rejected_before_opening_a_window() {
    let output = Command::new(env!("CARGO_BIN_EXE_ebbstreet-iced"))
        .args(["--replay", "0"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Expected ticks"));
}

#[test]
#[ignore = "requires a working display and GPU"]
fn two_presented_iced_frames_reach_the_shared_ferry_hash() {
    let output = Command::new(env!("CARGO_BIN_EXE_ebbstreet-iced"))
        .args(["--replay", "2"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "ticks=2 hash=33672fc7f241de1d"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("readbacks=2 bytes=4608000"));
}
