mod environment;
mod report;
mod workload;
use environment::{Environment, git_revision};
use serde::{Deserialize, Serialize};
use std::{env, fs, io::ErrorKind, path::Path};

const PROTOCOL: u32 = 1;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn reserve(dir: &Path) -> Result<()> {
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent)?;
    }
    match fs::create_dir(dir) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(format!(
            "{} already exists, choose a fresh output directory",
            dir.display()
        )
        .into()),
        result => Ok(result?),
    }
}

#[derive(Serialize, Deserialize)]
struct Run {
    protocol: u32,
    unix_seconds: u64,
    #[serde(flatten)]
    samples: workload::Samples,
    warmup_batches: usize,
    revision: Option<String>,
    dirty: Option<bool>,
    classification: String,
    environment: Environment,
}

fn run(dir: &Path, names: &[&str]) -> Result<()> {
    let (revision, dirty) = git_revision();
    reserve(dir)?;
    let clean = revision.is_some() && dirty == Some(false);
    let classification = if clean && env!("BUILD_PROFILE") == "release" && !cfg!(debug_assertions) {
        "release"
    } else {
        "development"
    };
    let unix_seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let samples = workload::collect(names)?;
    let record = Run {
        protocol: PROTOCOL,
        unix_seconds,
        samples,
        warmup_batches: workload::WARMUPS,
        revision,
        dirty,
        classification: classification.into(),
        environment: Environment::record(),
    };
    fs::write(
        dir.join("results.json"),
        serde_json::to_vec_pretty(&record)?,
    )?;
    report(dir, &record)
}

fn report(dir: &Path, run: &Run) -> Result<()> {
    println!(
        "Bellwether Cut · {} · {} processes per workload",
        run.classification,
        ebbstreet_research::RUNS
    );
    println!("Workload    median ns/op    97.34% median interval (ns/op)");
    let mut summaries = std::collections::BTreeMap::new();
    for series in &run.samples.series {
        let stats = series.summary()?;
        let [lo, hi] = stats.median_interval_ns;
        println!(
            "{:<10} {:>13.2}    {lo:.2} – {hi:.2}",
            series.name, stats.median_ns
        );
        if series.name == "simulate" {
            println!(
                "           {:.0} ticks/s",
                workload::TICKS as f64 * 1e9 / stats.median_ns
            );
        }
        summaries.insert(&series.name, stats);
    }
    println!("Headless only · graphics, disk I/O, allocation and power unmeasured");
    fs::write(
        dir.join("summary.json"),
        serde_json::to_vec_pretty(&summaries)?,
    )?;
    report::chart(&dir.join("report.html"), &[run])
}

fn read(path: &Path) -> Result<Run> {
    let file = fs::File::open(path.join("results.json"))?;
    if file.metadata()?.len() > 256 * 1024 {
        return Err("results file too large".into());
    }
    let run: Run = serde_json::from_reader(file)?;
    if run.protocol != PROTOCOL
        || run.samples.series.is_empty()
        || run
            .samples
            .series
            .iter()
            .any(|s| !workload::NAMES.contains(&s.name.as_str()))
    {
        return Err("unsupported protocol or workload".into());
    }
    Ok(run)
}

fn compare(a: &Path, b: &Path, output: Option<&Path>) -> Result<()> {
    let (base, candidate) = (read(a)?, read(b)?);
    if base.samples.scenario != candidate.samples.scenario
        || base.samples.order != candidate.samples.order
        || base.warmup_batches != candidate.warmup_batches
    {
        return Err("incompatible scenario or warmup protocol".into());
    }
    if base.environment != candidate.environment || base.classification != candidate.classification
    {
        return Err("incompatible environment or build classification".into());
    }
    if base.samples.series.len() != candidate.samples.series.len()
        || base
            .samples
            .series
            .iter()
            .zip(&candidate.samples.series)
            .any(|(a, b)| a.name != b.name || a.operations != b.operations)
    {
        return Err("incompatible workloads or batch sizes".into());
    }
    println!("Workload   baseline ns/op   candidate ns/op   median time change");
    for (before, after) in base.samples.series.iter().zip(&candidate.samples.series) {
        let x = before.summary()?.median_ns;
        let y = after.summary()?.median_ns;
        let delta = 100. * (y / x - 1.);
        println!("{:<10} {x:>14.2} {y:>17.2} {delta:>+19.2}%", before.name);
    }
    if let Some(output) = output {
        report::chart(output, &[&base, &candidate])?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, dir] if cmd == "run" => run(Path::new(dir), workload::NAMES),
        [cmd, dir, name] if cmd == "run" && workload::NAMES.contains(&name.as_str()) => {
            run(Path::new(dir), &[name])
        }
        [cmd, name] if cmd == "worker" => workload::worker(name),
        [cmd, a, b, output @ ..] if cmd == "compare" && output.len() <= 1 => compare(Path::new(a), Path::new(b), output.first().map(Path::new)),
        _ => Err(
            "Usage: run DIRECTORY [simulate|save|load] | compare BASELINE_DIR CANDIDATE_DIR [CHART.html]".into(),
        ),
    }
}
