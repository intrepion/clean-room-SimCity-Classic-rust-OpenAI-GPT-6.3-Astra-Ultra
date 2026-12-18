use std::process::Command;

#[test]
#[ignore = "requires a native desktop and GPU"]
fn present_two_gpui_frames() {
    let output = Command::new(env!("CARGO_BIN_EXE_ebbstreet-gpui"))
        .args(["--replay", "2"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("ticks=2 hash=33672fc7f241de1d"));
}
