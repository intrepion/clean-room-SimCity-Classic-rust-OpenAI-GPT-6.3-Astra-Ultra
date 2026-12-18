use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

fn dir(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ebbstreet-study-{tag}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    root
}
fn study() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_desktop"));
    command.env_remove("CARGO_TARGET_DIR");
    command
}

#[test]
fn incomplete_checkout_still_reports_all_six_clients() {
    let root = dir("empty");
    let out = study().current_dir(&root).output().unwrap();
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    let clients = data["clients"].as_object().unwrap();
    assert_eq!(clients.len(), 6);
    for name in ["raw", "no-ui", "egui", "slint", "iced", "gpui"] {
        assert!(clients[name]["graph"].is_null());
        assert!(clients[name]["executable_bytes"].is_null());
        assert!(clients[name]["error"].is_string());
    }
    fs::remove_dir_all(root).unwrap();
}

fn fixture(tag: &str) -> PathBuf {
    let root = dir(tag);
    let packages = [
        ("older", "paint", "0.1.0", ""),
        ("newer", "paint", "0.2.0", ""),
        ("dev", "only-tests", "0.1.0", ""),
        (
            "port",
            "port",
            "0.1.0",
            r#"[dependencies]
paint={path="../older"}"#,
        ),
        (
            "desktop/egui",
            "ebbstreet-egui",
            "0.1.0",
            r#"[dependencies]
paint={path="../../newer"}
[build-dependencies]
port={path="../../port"}
[dev-dependencies]
only-tests={path="../../dev"}"#,
        ),
    ];
    for (folder, name, version, edges) in packages {
        let path = root.join(folder);
        fs::create_dir_all(path.join("src")).unwrap();
        let manifest = format!(
            "[workspace]\n[package]\nname='{name}'\nversion='{version}'\nedition='2024'\n{edges}"
        );
        fs::write(path.join("Cargo.toml"), manifest).unwrap();
        fs::write(path.join("src/lib.rs"), "// A fixture.\n\n").unwrap();
    }
    assert!(
        Command::new(env!("CARGO"))
            .args(["generate-lockfile", "--offline"])
            .current_dir(root.join("desktop/egui"))
            .status()
            .unwrap()
            .success()
    );
    root
}

#[test]
fn package_graph_follows_build_and_normal_edges_once_and_excludes_dev() {
    let root = fixture("graph");
    let out = study().current_dir(&root).output().unwrap();
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    let graph = &data["clients"]["egui"]["graph"];
    assert_eq!(graph["dependencies"], 3, "{data}");
    assert_eq!(graph["direct"], 2);
    assert_eq!(graph["transitive_only"], 1);
    assert_eq!(graph["duplicate_names"], 1);
    assert_eq!(graph["edges"], 3);
    assert_eq!(graph["depth"], 2);
    assert_eq!(
        graph["duplicate_versions"]["paint"],
        serde_json::json!(["0.1.0", "0.2.0"])
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn counts_source_markup_and_tests_but_ignores_generated_output() {
    let root = fixture("sources");
    let app = root.join("desktop/egui");
    for (path, content) in [
        ("ui/game.slint", "x\n"),
        ("build.rs", "fn main() {}"),
        ("tests/test.rs", "a\nb\nc\n"),
        ("target/generated.rs", "ignored"),
        ("target/release/ebbstreet-egui", "artifact"),
    ] {
        fs::create_dir_all(app.join(path).parent().unwrap()).unwrap();
        fs::write(app.join(path), content).unwrap();
    }
    let out = study().current_dir(&root).output().unwrap();
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    let client = &data["clients"]["egui"];
    assert_eq!(client["lines"]["rust"], 2);
    assert_eq!(client["lines"]["slint"], 1);
    assert_eq!(client["lines"]["tests"], 3);
    assert_eq!(client["lines"]["build_script"], 1);
    if !cfg!(windows) {
        assert_eq!(client["executable_bytes"], 8);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn target_profile_and_fresh_output_are_explicit() {
    let root = fixture("options");
    let mut command = study();
    command.current_dir(&root).args([
        "--target",
        "x86_64-pc-windows-msvc",
        "--debug",
        "--output",
        "results/run.json",
    ]);
    let target = root.join("desktop/egui/target/x86_64-pc-windows-msvc/debug");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("ebbstreet-egui.exe"), "target").unwrap();
    let out = command.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let path = root.join("results/run.json");
    let bytes = fs::read(&path).unwrap();
    let data: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(data["target"], "x86_64-pc-windows-msvc");
    assert_eq!(data["profile"], "debug");
    assert_eq!(data["clients"]["egui"]["executable_bytes"], 6);
    assert!(!command.output().unwrap().status.success());
    assert_eq!(bytes, fs::read(path).unwrap());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn replay_request_keeps_missing_client_evidence_and_returns_failure() {
    let root = fixture("missing");
    let out = study().current_dir(&root).arg("--replay").output().unwrap();
    assert!(!out.status.success());
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data["clients"]["egui"]["replay"]["status"], "missing");
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn only_accepts_the_two_tick_fingerprint_from_a_successful_process() {
    use std::os::unix::fs::PermissionsExt;
    let root = fixture("fingerprint");
    let exe = root.join("desktop/egui/target/release/ebbstreet-egui");
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    for (line, code, state) in [
        ("ticks=2 hash=33672fc7f241de1d", 0, "match"),
        ("ticks=2 hash=33672fc7f241de1d", 1, "failed"),
        ("ticks=2 hash=33672fc7f241de1e", 0, "mismatch"),
        ("ticks=3 hash=33672fc7f241de1d", 0, "mismatch"),
    ] {
        fs::write(
            &exe,
            format!("#!/bin/sh\n[ \"$*\" = '--replay 2' ] || exit 2\necho '{line}'\nexit {code}"),
        )
        .unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
        let out = study().current_dir(&root).arg("--replay").output().unwrap();
        let data: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(data["clients"]["egui"]["replay"]["status"], state);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn records_a_revision_only_when_git_can_identify_the_checkout() {
    let root = dir("revision");
    let out = study().current_dir(&root).output().unwrap();
    let data: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(data.get("revision"), Some(&Value::Null));
    assert_eq!(data.get("dirty"), Some(&Value::Null));
    fs::remove_dir_all(root).unwrap();
}
