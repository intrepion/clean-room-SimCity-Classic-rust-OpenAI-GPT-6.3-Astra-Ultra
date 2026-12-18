use std::process::Command;
#[test]
fn cli_rejects_a_missing_file_and_a_zero_length_replay_without_opening_a_window() {
    for args in [["--load", "absent.json"], ["--replay", "0"]] {
        assert!(
            !Command::new(env!("CARGO_BIN_EXE_ebbstreet-slint"))
                .args(args)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
}

#[test]
#[ignore = "requires a display, an OpenGL context and a wgpu adapter"]
fn two_rendered_ferry_ticks_produce_the_reference_fingerprint() {
    let out = Command::new(env!("CARGO_BIN_EXE_ebbstreet-slint"))
        .args(["--replay", "2"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "ticks=2 hash=33672fc7f241de1d"
    );
}

#[cfg(feature = "diagnostics")]
#[test]
#[ignore = "requires a display and graphics adapters"]
fn diagnostics_report_one_chart_transfer_per_replay_frame() {
    let out = Command::new(env!("CARGO_BIN_EXE_ebbstreet-slint"))
        .args(["--replay", "3"])
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        log.lines()
            .filter(|line| line.starts_with("chart,") && line.ends_with(",2304000"))
            .count(),
        3
    );
}
