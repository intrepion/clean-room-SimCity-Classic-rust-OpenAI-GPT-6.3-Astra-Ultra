use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn tool() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ebbstreet-research"))
}

fn measure(dir: &Path, subset: &[&str]) -> (Value, String) {
    let output = tool().arg("run").arg(dir).args(subset).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let data = serde_json::from_slice(&fs::read(dir.join("results.json")).unwrap()).unwrap();
    (data, String::from_utf8(output.stdout).unwrap())
}

fn output_dir(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!("ebbstreet-research-{label}-{}", std::process::id()))
}

#[test]
fn preserves_existing_results() {
    let dir = output_dir("retained");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("results.json"), "retained").unwrap();
    let run = tool().arg("run").arg(&dir).output().unwrap();
    assert!(!run.status.success());
    assert!(String::from_utf8_lossy(&run.stderr).contains("already exists"));
    assert_eq!(
        fs::read_to_string(dir.join("results.json")).unwrap(),
        "retained"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn identifies_the_benchmark_environment_and_revision() {
    let dir = output_dir("environment");
    let (data, _) = measure(&dir, &["save"]);
    assert!(
        data["environment"]["rustc"]
            .as_str()
            .unwrap()
            .starts_with("rustc ")
    );
    assert_eq!(data["environment"]["os"], std::env::consts::OS);
    assert!(data["revision"].is_string() || data["revision"].is_null());
    if cfg!(debug_assertions) {
        assert_eq!(data["classification"], "development");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn simulate_alone_runs_an_equivalent_ten_cycles_in_each_process() {
    let dir = output_dir("simulate");
    let (data, _) = measure(&dir, &["simulate"]);
    assert_eq!(data["scenario"]["seed"], 42);
    assert_eq!(data["scenario"]["ticks"], 6000);
    assert_eq!(data["scenario"]["loaves"], 100);
    let series = data["series"].as_array().unwrap();
    assert_eq!(series.len(), 1);
    assert_eq!(series[0]["name"], "simulate");
    assert_eq!(series[0]["batch_ns"].as_array().unwrap().len(), 21);
    assert!(
        series[0]["batch_ns"]
            .as_array()
            .unwrap()
            .iter()
            .all(|ns| ns.as_u64().unwrap() > 0)
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compares_revisions_using_the_recorded_batches() {
    let dir = output_dir("compare");
    let other = dir.join("candidate");
    let (mut candidate, _) = measure(&dir, &["simulate"]);
    candidate["revision"] = "candidate".into();
    for sample in candidate["series"][0]["batch_ns"].as_array_mut().unwrap() {
        *sample = (sample.as_u64().unwrap() * 2).into();
    }
    fs::create_dir(&other).unwrap();
    fs::write(other.join("results.json"), candidate.to_string()).unwrap();
    let comparison = tool()
        .arg("compare")
        .arg(&dir)
        .arg(&other)
        .output()
        .unwrap();
    assert!(comparison.status.success(), "{comparison:?}");
    assert!(String::from_utf8_lossy(&comparison.stdout).contains("+100.00%"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_inconsistent_scenarios_environments_and_batch_sizes() {
    let dir = output_dir("reject");
    let other = dir.join("candidate");
    let (base, _) = measure(&dir, &["simulate"]);
    fs::create_dir(&other).unwrap();
    for field in [
        "/scenario/seed",
        "/environment/cpu",
        "/series/0/operations",
        "/warmup_batches",
    ] {
        let mut candidate = base.clone();
        let value = candidate.pointer_mut(field).unwrap();
        *value = if let Some(n) = value.as_u64() {
            (n + 1).into()
        } else {
            "changed".into()
        };
        fs::write(other.join("results.json"), candidate.to_string()).unwrap();
        let comparison = tool()
            .arg("compare")
            .arg(&dir)
            .arg(&other)
            .output()
            .unwrap();
        assert!(!comparison.status.success(), "{field}");
        assert!(String::from_utf8_lossy(&comparison.stderr).contains("incompatible"));
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn prints_a_summary_with_uncertainty_and_throughput() {
    let dir = output_dir("summary");
    let (_, report) = measure(&dir, &["simulate"]);
    for expected in [
        "21 processes",
        "median ns/op",
        "97.34%",
        "ticks/s",
        "unmeasured",
    ] {
        assert!(report.contains(expected), "{expected} missing in {report}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reports_the_same_fingerprint_as_the_headless_ferry_replay() {
    let dir = output_dir("hash");
    let (data, _) = measure(&dir, &["load"]);
    use ebbstreet_engine::{City, Command, Crossing};
    let mut ferry = City::new(42);
    ferry.apply(Command::Build(Crossing::Ferry)).unwrap();
    for _ in 0..6000 {
        ferry.step();
    }
    assert_eq!(
        data["scenario"]["state_hash"],
        format!("{:016x}", ferry.hash())
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn default_suite_rotates_simulation_save_and_load_evenly() {
    let dir = output_dir("all");
    let (data, _) = measure(&dir, &[]);
    let all = data["series"].as_array().unwrap();
    let names: Vec<_> = all.iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["simulate", "save", "load"]);
    for name in names {
        for position in 0..3 {
            let count = data["order"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|round| round[position] == name)
                .count();
            assert_eq!(count, 7);
        }
    }
    assert!(data["scenario"]["save_bytes"].as_u64().unwrap() > 0);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn refuses_unknown_protocols_and_empty_reports() {
    let dir = output_dir("unsupported");
    let (data, _) = measure(&dir, &["save"]);
    for (field, value) in [
        ("protocol", Value::from(999)),
        ("series", Value::Array(Vec::new())),
    ] {
        let mut invalid = data.clone();
        invalid[field] = value;
        fs::write(dir.join("results.json"), invalid.to_string()).unwrap();
        let result = tool().arg("compare").arg(&dir).arg(&dir).output().unwrap();
        assert!(!result.status.success(), "{field}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn writes_self_contained_comparison_and_preserves_previous_charts() {
    let dir = output_dir("charts");
    let (mut candidate, _) = measure(&dir, &["load"]);
    let original = fs::read_to_string(dir.join("report.html")).unwrap();
    assert!(original.contains("Bellwether Cut"));
    let other = dir.join("candidate");
    fs::create_dir(&other).unwrap();
    candidate["revision"] = "</script><i>untrusted</i>".into();
    fs::write(other.join("results.json"), candidate.to_string()).unwrap();
    let mut command = tool();
    let chart = dir.join("compare.html");
    command.arg("compare").arg(&dir).arg(&other).arg(&chart);
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let html = fs::read_to_string(&chart).unwrap();
    assert!(html.contains("untrusted"));
    assert!(!html.contains("</script><i>untrusted</i>"));
    assert!(!command.output().unwrap().status.success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_report_distinguishes_clean_and_modified_revisions() {
    let root = output_dir("revision");
    fs::create_dir(&root).unwrap();
    let checkout = root.join("checkout");
    fs::create_dir(&checkout).unwrap();
    for args in [
        &["init", "--quiet"][..],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            "fixture",
        ],
    ] {
        assert!(
            Command::new("git")
                .current_dir(&checkout)
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .arg("-c")
                .arg("core.hooksPath=disabled-hooks")
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    for dirty in [false, true] {
        if dirty {
            fs::write(checkout.join("change.rs"), "fn main() {}").unwrap();
        }
        let dir = root.join(dirty.to_string());
        let output = tool()
            .env("GIT_DIR", checkout.join(".git"))
            .env("GIT_WORK_TREE", &checkout)
            .env_remove("GIT_INDEX_FILE")
            .arg("run")
            .arg(&dir)
            .arg("save")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let data: Value =
            serde_json::from_slice(&fs::read(dir.join("results.json")).unwrap()).unwrap();
        assert!(data["revision"].is_string());
        assert_eq!(data["dirty"], dirty);
        if dirty {
            assert_eq!(data["classification"], "development");
        }
    }
    fs::remove_dir_all(root).unwrap();
}
