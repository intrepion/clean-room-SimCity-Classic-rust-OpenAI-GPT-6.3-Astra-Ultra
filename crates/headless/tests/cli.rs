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
        vec!["town"],
        vec!["starter", "42"],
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

#[test]
fn starter_has_the_same_fingerprint_as_the_playable_town() {
    let out = cli().arg("starter").output().unwrap();
    assert!(
        out.status.success(),
        "{:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.stdout,
        b"tick=150 residents=240 jobs=120 coins=3931 hash=3ecd6df0444a5b86\n"
    );
}

#[test]
fn starter_export_writes_a_valid_town_once() {
    let file = std::env::temp_dir().join(format!("ebb-{}-starter.json", std::process::id()));
    let export = || {
        cli()
            .args(["starter", "--save"])
            .arg(&file)
            .output()
            .unwrap()
    };
    assert!(export().status.success());
    assert!(file.is_file());
    assert!(!export().status.success());
    assert_eq!(
        ebbstreet_storage::load_town(&file).unwrap(),
        ebbstreet_engine::sandbox::Town::settled()
    );
    std::fs::remove_file(file).unwrap();
}

#[test]
fn town_validates_a_portable_save_before_reexporting_it() {
    let file = std::env::temp_dir().join(format!("ebb-{}-grown.json", std::process::id()));
    let copy = file.with_extension("copy.json");
    let mut city = ebbstreet_engine::sandbox::Town::settled();
    city.advance(50);
    ebbstreet_storage::save_town_new(&city, &file).unwrap();
    let result = cli()
        .arg("town")
        .arg(&file)
        .arg("--save")
        .arg(&copy)
        .output()
        .unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(
        result.status.success(),
        "{:?}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        result.stdout,
        b"tick=200 residents=360 jobs=210 coins=3973 hash=944edcbbf16605ba\n"
    );
    assert_eq!(ebbstreet_storage::load_town(&copy).unwrap(), city);
    assert_eq!(
        cli().arg("town").arg(&copy).output().unwrap().stdout,
        result.stdout
    );
    std::fs::remove_file(&copy).unwrap();
    let bad = cli()
        .args(["town", "../../fixtures/ferry-v1.json", "--save"])
        .arg(&copy)
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(!copy.exists());
}
