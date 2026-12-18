//! First-milestone desktop integration survey, independent of runtime timings.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
const EXPECTED: &str = "ticks=2 hash=33672fc7f241de1d";
const HOST: &str = env!("BUILD_TARGET");

const CLIENTS: [&str; 6] = ["raw", "no-ui", "egui", "gpui", "iced", "slint"];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Cargo metadata resolves platform clauses. Traverse only normal and build
// links reachable from the client, deduplicating renamed edges to the same ID.
type Edges<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

fn depth<'a>(
    id: &'a str,
    edges: &Edges<'a>,
    seen: &mut BTreeMap<&'a str, Option<usize>>,
) -> Result<usize> {
    if let Some(distance) = seen.get(id) {
        return distance.ok_or_else(|| "dependency cycle".into());
    }
    seen.insert(id, None);
    let mut longest = 0;
    for child in edges.get(id).ok_or("unknown package")? {
        longest = longest.max(depth(child, edges, seen)? + 1);
    }
    seen.insert(id, Some(longest));
    Ok(longest)
}

fn graph(meta: &Value) -> Result<Value> {
    let resolved = &meta["resolve"];
    let root = resolved["root"].as_str().ok_or("no client package")?;
    let mut edges = Edges::new();
    for node in resolved["nodes"].as_array().ok_or("no graph")? {
        let children = edges
            .entry(node["id"].as_str().ok_or("no package ID")?)
            .or_default();
        for edge in node["deps"].as_array().ok_or("no dependency list")? {
            if edge["dep_kinds"]
                .as_array()
                .ok_or("missing dependency kinds")?
                .iter()
                .any(|kind| kind["kind"] != "dev")
            {
                children.insert(edge["pkg"].as_str().ok_or("no dependency ID")?);
            }
        }
    }
    let mut seen = BTreeMap::new();
    let longest = depth(root, &edges, &mut seen)?;
    let links: usize = seen.keys().map(|id| edges[id].len()).sum();
    let mut versions: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for pkg in meta["packages"].as_array().ok_or("no packages")? {
        let id = pkg["id"].as_str().ok_or("no package ID")?;
        if id != root && seen.contains_key(id) {
            versions
                .entry(pkg["name"].as_str().ok_or("no name")?)
                .or_default()
                .insert(pkg["version"].as_str().ok_or("no version")?);
        }
    }
    versions.retain(|_, v| v.len() > 1);
    let direct = edges[root].len();
    Ok(json!({
        "dependencies":seen.len()-1,
        "direct":direct,
        "transitive_only":seen.len()-1-direct,
        "edges":links,
        "depth":longest,
        "duplicate_names":versions.len(),
        "duplicate_versions":versions
    }))
}

fn lines(dir: &Path) -> Result<Value> {
    let mut counts = BTreeMap::from([
        ("rust", 0),
        ("build_script", 0),
        ("tests", 0),
        ("wgsl", 0),
        ("slint", 0),
    ]);
    for base in ["src", "ui", "tests", "build.rs"] {
        let mut paths = vec![dir.join(base)];
        while let Some(path) = paths.pop() {
            if path.is_symlink() || !path.try_exists()? {
                continue;
            }
            if path.is_dir() {
                for file in fs::read_dir(path)? {
                    paths.push(file?.path());
                }
                continue;
            }
            let kind = match (base, path.extension().and_then(|x| x.to_str())) {
                ("tests", Some("rs")) => "tests",
                ("build.rs", _) => "build_script",
                (_, Some("rs")) => "rust",
                (_, Some("slint")) => "slint",
                (_, Some("wgsl")) => "wgsl",
                _ => continue,
            };
            *counts.get_mut(kind).unwrap() += fs::read_to_string(path)?.lines().count();
        }
    }
    Ok(json!(counts))
}

struct Options {
    replay: bool,
    target: Option<String>,
    profile: &'static str,
    output: Option<PathBuf>,
}

impl Options {
    fn parse() -> Result<Self> {
        let mut options = Self {
            replay: false,
            target: None,
            profile: "release",
            output: None,
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--target" => {
                    let target = args.next().ok_or("missing target triple")?;
                    if target.is_empty()
                        || !target
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
                    {
                        return Err("invalid target triple".into());
                    }
                    options.target = Some(target);
                }
                "--replay" => options.replay = true,
                "--debug" => options.profile = "debug",
                "--output" => {
                    options.output = Some(args.next().ok_or("missing report path")?.into())
                }
                _ => {
                    return Err(
                        "Usage: desktop [--replay] [--target TRIPLE] [--debug] [--output PATH]"
                            .into(),
                    );
                }
            }
        }
        if options.replay && options.triple() != HOST {
            return Err("replay requires host binaries".into());
        }
        Ok(options)
    }
    fn triple(&self) -> &str {
        self.target.as_deref().unwrap_or(HOST)
    }
}

fn check_replay(exe: &Path) -> Result<Value> {
    use std::{
        process::Stdio,
        time::{Duration, Instant},
    };
    let mut child = Command::new(exe)
        .args(["--replay", "2"])
        .stdout(Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    while child.try_wait()?.is_none() {
        if start.elapsed() >= Duration::from_secs(30) {
            let _ = child.kill();
            child.wait()?;
            return Ok(json!({"status":"timeout"}));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let out = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let status = if !out.status.success() {
        "failed"
    } else if text.trim() == EXPECTED {
        "match"
    } else {
        "mismatch"
    };
    Ok(json!({"status":status,"stdout":text.trim(),"exit_code":out.status.code()}))
}

fn inspect(name: &str, dir: &Path, opts: &Options) -> Result<Value> {
    dir.join("Cargo.toml").metadata()?;
    let out = Command::new(env!("CARGO"))
        .current_dir(dir)
        .args([
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--filter-platform",
            opts.triple(),
        ])
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr)
            .trim()
            .to_string()
            .into());
    }
    let meta: Value = serde_json::from_slice(&out.stdout)?;
    let suffix = if opts.triple().contains("windows") {
        ".exe"
    } else {
        ""
    };
    let exe = Path::new(
        meta["target_directory"]
            .as_str()
            .ok_or("no target directory")?,
    )
    .join(opts.target.as_deref().unwrap_or(""))
    .join(opts.profile)
    .join(format!("ebbstreet-{name}{suffix}"));
    let size = exe.metadata().ok().filter(|m| m.is_file()).map(|m| m.len());
    let replay = match (opts.replay, size) {
        (false, _) => Value::Null,
        (true, None) => json!({"status":"missing"}),
        (true, Some(_)) => {
            check_replay(&exe).unwrap_or_else(|e| json!({"status":"failed","error":e.to_string()}))
        }
    };
    Ok(json!({
        "graph":graph(&meta)?,
        "lines":lines(dir)?,
        "executable_bytes":size,
        "replay":replay,
    }))
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn main() -> Result<()> {
    let opts = Options::parse()?;
    let revision = git(&["rev-parse", "HEAD"]);
    let dirty = git(&["status", "--porcelain"]).map(|status| !status.is_empty());
    let mut clients = json!({});
    for name in CLIENTS {
        clients[name] = inspect(name, &Path::new("desktop").join(name), &opts).unwrap_or_else(
            |e| json!({"error":e.to_string(),"graph":null,"lines":null,"executable_bytes":null,"replay":null}),
        );
    }
    let failed = opts.replay
        && CLIENTS
            .iter()
            .any(|name| clients[name]["replay"]["status"] != "match");
    let report = serde_json::to_string_pretty(&json!({
        "clients":clients,
        "revision":revision,
        "dirty":dirty,
        "expected_replay":EXPECTED,
        "replay_requested":opts.replay,
        "target":opts.triple(),
        "profile":opts.profile,
        "study_compiler":env!("COMPILER")
    }))?;
    if let Some(path) = opts.output {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::File::create_new(&path)?.write_all(report.as_bytes())?;
    } else {
        println!("{report}");
    }
    if failed {
        return Err("some graphical replays are missing or failed".into());
    }
    Ok(())
}
