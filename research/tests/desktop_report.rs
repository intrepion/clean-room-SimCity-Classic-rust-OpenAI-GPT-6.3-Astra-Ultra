use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Command};

fn fixture(tag: &str, value: Value) -> (PathBuf, Command) {
    let dir = std::env::temp_dir().join(format!("ebbstreet-report-{tag}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("sample.json"), value.to_string()).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_desktop-report"));
    cmd.current_dir(&dir).args(["sample.json", "report.html"]);
    (dir, cmd)
}
fn render(tag: &str, value: Value) -> String {
    let (dir, mut cmd) = fixture(tag, value);
    assert!(cmd.status().unwrap().success());
    let html = fs::read_to_string(dir.join("report.html")).unwrap();
    fs::remove_dir_all(dir).unwrap();
    html
}
fn sample() -> Value {
    json!({"target":"test-platform","profile":"debug","dirty":true,"revision":"revision_id",
    "study_compiler":"compiler_version","expected_replay":"ticks=2 hash=sample","replay_requested":true,
    "clients":{"raw":{"graph":{"dependencies":117},"lines":{"rust":789},"executable_bytes":43210,
    "replay":{"status":"match","stdout":"ticks=2 hash=sample","exit_code":0}}}})
}
#[test]
fn reports_study_context_and_footprint() {
    let html = render("context", sample());
    for label in [
        "test-platform",
        "debug",
        "Uncommitted changes",
        "revision_id",
        "compiler_version",
        "117",
        "789",
        "43210",
    ] {
        assert!(html.contains(label), "missing {label}");
    }
}
#[test]
fn never_overwrites_an_existing_report() {
    let (dir, mut cmd) = fixture("existing", sample());
    let path = dir.join("report.html");
    fs::write(&path, "keep").unwrap();
    let failed = !cmd.output().unwrap().status.success();
    let contents = fs::read_to_string(path).unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(failed);
    assert_eq!(contents, "keep");
}
#[test]
fn rejects_an_unrelated_json_file_before_writing_anything() {
    let (dir, mut cmd) = fixture("invalid", json!({"workloads":[]}));
    let failed = !cmd.output().unwrap().status.success();
    let written = dir.join("report.html").exists();
    fs::remove_dir_all(dir).unwrap();
    assert!(failed && !written);
}
#[test]
fn diagnostic_replay_and_collector_errors_are_plain_text() {
    let mut d = sample();
    d["clients"]["iced"] =
        json!({"replay":{"status":"mismatch","exit_code":0,"stdout":"<script>alert(0)</script>"}});
    d["clients"]["egui"] = json!({"error":"file missing & unavailable"});
    d["clients"]["gpui"] = json!({"replay":{"status":"match","stdout":"wrong","exit_code":0}});
    let html = render("replay", d);
    for label in [
        "1 of 6 matched",
        "Mismatch",
        "Unavailable",
        "&lt;script&gt;alert(0)&lt;/script&gt;",
        "file missing &amp; unavailable",
        "ticks=2 hash=sample",
    ] {
        assert!(html.contains(label), "missing {label}");
    }
    assert!(!html.contains("<script>"));
}

#[test]
fn charts_scale_to_observed_values_and_preserve_zeroes() {
    let mut d = sample();
    d["replay_requested"] = false.into();
    d["clients"]["slint"] = json!({"graph":{"dependencies":234,"duplicate_versions":{"example":["0.1","0.2"]}},"lines":{"rust":0}});
    let html = render("chart", d);
    for part in [
        "type=radio",
        "width:50%",
        "width:100%",
        "width:0%",
        "Not requested",
        "example",
        "0.1, 0.2",
    ] {
        assert!(html.contains(part), "missing {part}");
    }
    assert!(!html.contains("0 of 6 matched"));
}
#[test]
fn standalone_page_has_keyboard_controls_and_limits_interpretation() {
    let html = render("access", sample());
    for part in [
        "<fieldset>",
        "<legend>",
        ":checked + label + figure",
        ":focus-visible",
        "<summary>",
        "No frame times",
        "Graphical baseline",
        "default-src 'none'",
    ] {
        assert!(html.contains(part), "missing {part}");
    }
}
