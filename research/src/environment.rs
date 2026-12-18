use serde::{Deserialize, Serialize};
use std::{env, fs, process::Command};

fn read(command: &str, args: &[&str]) -> Option<String> {
    let result = Command::new(command).args(args).output().ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).trim().to_owned())
}

pub fn git_revision() -> (Option<String>, Option<bool>) {
    let root = env!("CARGO_MANIFEST_DIR");
    let revision = read("git", &["-C", root, "rev-parse", "HEAD"]);
    let dirty = read("git", &["-C", root, "status", "--porcelain"]).map(|s| !s.is_empty());
    (revision, dirty)
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct Environment {
    os: String,
    kernel: Option<String>,
    cpu: Option<String>,
    parallelism: Option<usize>,
    governor: Option<String>,
    rustc: String,
    target: String,
    profile: String,
    optimization: String,
    rustflags: String,
}

fn governor(reading: Option<String>) -> Option<String> {
    reading
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

impl Environment {
    pub fn record() -> Self {
        let cpu = match env::consts::OS {
            "macos" => read("sysctl", &["-n", "machdep.cpu.brand_string"]),
            "windows" => env::var("PROCESSOR_IDENTIFIER").ok(),
            _ => fs::read_to_string("/proc/cpuinfo").ok().and_then(|info| {
                info.lines().find_map(|line| {
                    let (field, value) = line.split_once(':')?;
                    (field.trim() == "model name").then(|| value.trim().to_owned())
                })
            }),
        };
        Self {
            os: env::consts::OS.into(),
            kernel: read("uname", &["-srm"]),
            cpu,
            parallelism: std::thread::available_parallelism().ok().map(usize::from),
            governor: governor(
                fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor").ok(),
            ),
            rustc: env!("COMPILER").into(),
            target: env!("BUILD_TARGET").into(),
            profile: env!("BUILD_PROFILE").into(),
            optimization: env!("BUILD_OPT_LEVEL").into(),
            rustflags: env!("BUILD_CARGO_ENCODED_RUSTFLAGS").into(),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_blank_governor_reading_is_unavailable() {
        assert_eq!(super::governor(None), None);
        assert_eq!(
            super::governor(Some("performance\n".into())).as_deref(),
            Some("performance")
        );
        assert_eq!(super::governor(Some(" \n".into())), None);
    }
}
