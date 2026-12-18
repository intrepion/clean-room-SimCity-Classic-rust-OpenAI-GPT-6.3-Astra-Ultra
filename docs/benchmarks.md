# Bellwether Cut benchmark protocol 1

The first research workspace measures three headless CPU workloads. It links the same Rust engine as the game. No renderer, UI, database or network is involved. Use the pinned Rust toolchain in the repository root. The only direct registry dependencies are [serde 1.0.230](https://docs.rs/serde/1.0.230/) and [serde_json 1.0.157](https://docs.rs/serde_json/1.0.157/) for JSON records, both MIT or Apache-2.0. Versions were verified against crates.io on 18 December 2026 UTC. See [the lockfile](../research/Cargo.lock) for exact resolutions.

## Run from the repository root

These commands work in a POSIX shell or PowerShell. Choose a new directory for each run. The tool will refuse to reuse one.

```sh
cargo test --locked --manifest-path research/Cargo.toml
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/run-a
```

Omit the last argument below to measure the full supported suite as above. Choose one name to isolate a workload.

```sh
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/cycles simulate
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/encode save
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/decode load
```

Open `results/run-a/report.html` directly in a browser. Select the workload to inspect timings or expand the table to read every sample without relying on color. The report works offline. Keep `results.json` for raw batch durations, run order and metadata. Keep `summary.json` for the computed statistics. Before sharing files, check the recorded compiler flags for local paths.

Run the same command after changing revisions on the same machine. Use paths accessible from both checkouts. The last argument to `compare` is optional and creates a new interactive comparison.

```sh
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/run-b
cargo run --release --locked --manifest-path research/Cargo.toml -- compare results/run-a results/run-b results/compare.html
```

The comparison recomputes medians from raw samples. Positive changes mean slower execution. Mismatched protocol, scenario, state hash, environment, classification, warm-up count, order, batch size or subset invalidates comparison. A difference alone does not establish a regression.

To remove only benchmark build products, keep results outside any Cargo target directory and run the following.

```sh
cargo clean --manifest-path research/Cargo.toml
```

## Inputs and timing

All workloads start from Bellwether Cut with seed 42 and a ferry built at tick zero. After 6,000 ticks the bakery has produced 100 loaves. The runner checks every batch output against a reference and verifies the worker's final hash against the parent process. A failed check stops collection.

| Workload | One operation | Outside the timer |
| --- | --- | --- |
| simulate | Advance an already initialized city by 6,000 ticks | Constructing and cloning the initial state, verifying results |
| save | Encode the completed city to an owned string, including its hash | Preparing the city and reference text, comparing bytes and dropping outputs |
| load | Decode the completed save in memory, including the engine's validation and replay | Preparing the input, comparing states and dropping outputs |

Each observation comes from a fresh process. It warms up with three complete batches and records the fourth using Rust's monotonic clock. Release batches contain 128 operations. Debug checks use eight. Each workload gets 21 independent process launches. During full runs each workload starts first, second and third seven times. Process startup and output file creation are outside the timed regions. No per-tick instrumentation is used.

Each plotted observation is the batch duration divided by its operation count. Reported variance uses 20 degrees of freedom. The median is the eleventh ordered observation. Following the [binomial method for median bounds](https://www.itl.nist.gov/div898/software/dataplot/refman1/auxillar/mediancl.htm), the sixth and sixteenth order statistics give 97.34% coverage under independent continuous sampling. Shared thermal conditions and scheduling can correlate observations. The nearest-rank p95 is the twentieth observation. Both p99 and p99.9 select the maximum with this sample size and provide little tail resolution. These are distributions of batch averages. They cannot estimate frame latency.

## Interpretation and limits

Use a clean revision, the same physical machine, a fixed power policy and an uninstrumented release build. Stop unrelated work. Alternate revisions across repeat sessions and retain all results. Never mix coverage, profiling or noisy hosted CI runs into primary comparisons. Debug builds, modified checkouts and unknown revisions receive a development label. A release label alone does not certify controlled hardware. The runner obtains the revision from the build checkout at invocation. Rebuild with the documented Cargo command after any checkout change.

Missing environment values are null. The runner captures the CPU model, available parallelism, kernel and Linux CPU 0 governor where available, plus compiler, target, profile, optimization level and Rust flags. Record additional hardware, power and thermal details with the retained run. GPU backend, display and driver settings do not apply to the headless workloads. Disk I/O, power, allocation, memory, UI, network and build costs remain unmeasured by this suite. No threshold has been calibrated on controlled hardware. CI exercises correctness only.

## Complete local study

Use Bash from the repository root. The following runs all three timed workloads and the six desktop graph inspections. It can run without a graphics session.

```bash
bash scripts/measure.sh results/first-run
```

On a graphical host, add `--replay` to build all six clients in their own release workspaces and check each graphical result. Use the native prerequisites in the README and allow substantial disk space for separate build directories. Use a fresh output directory every time.

```bash
bash scripts/measure.sh results/with-windows --replay
```

The timer covers only simulation and the two in-memory serialization jobs. After collecting these samples, the script gathers the desktop dependency and source information in `desktop.json` and produces [an interactive desktop report](desktop-report.md) in `desktop.html`. Without replay it reads any existing binary sizes, even if stale. Inspect per-client errors. With replay it exits unsuccessfully on a failed graphical verification, preserving the diagnostic report when one was produced. All reports open directly as local files. Run `bash scripts/tests/measure.sh` for the headless orchestration check. With a display, run `bash scripts/tests/graphical.sh` as well. These script checks use temporary directories and require jq.
