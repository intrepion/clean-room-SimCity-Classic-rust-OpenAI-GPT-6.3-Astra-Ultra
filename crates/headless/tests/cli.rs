use std::process::Command;
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ebbstreet-headless"))
}

#[test]
fn reference_city_matches_the_graphical_ferry_run() {
    let output = cli()
        .args(["run", "42", "6000", "0:ferry"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "tick=6000 tide=Low crossing=Ferry homes=false coins=54 flour=44 loaves=100 shifts=20 status=Won hash=76fa8d44ed996bd5\n"
    );
}

#[test]
fn verifies_a_published_v1_replay() {
    let output = cli()
        .args(["replay", "../../fixtures/ferry-v1.json"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("hash=76fa8d44ed996bd5"));
}

#[test]
fn save_refuses_to_overwrite_existing_progress() {
    let file = std::env::temp_dir().join(format!("ebb-{}-new.json", std::process::id()));
    let output = cli()
        .args(["run", "200", "721", "0:homes", "--save"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(output.status.success());
    let retry = cli()
        .args(["run", "123", "0", "--save"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(!retry.status.success());
    assert_eq!(
        cli().arg("replay").arg(&file).output().unwrap().stdout,
        output.stdout
    );
    std::fs::remove_file(file).unwrap();
}

#[test]
fn crossing_plans_must_name_real_actions() {
    for bad_args in [
        vec!["new", "0", "120"],
        vec!["load", "../../fixtures/ferry-v1.json"],
    ] {
        assert!(!cli().args(bad_args).output().unwrap().status.success());
    }
    let output = cli()
        .args(["run", "0", "18000", "0:causeway", "1:lane", "18000:bridge"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("crossing=Bridge"));
    assert!(
        !cli()
            .args(["run", "42", "60", "0:barge"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(!cli().output().unwrap().status.success());
}
