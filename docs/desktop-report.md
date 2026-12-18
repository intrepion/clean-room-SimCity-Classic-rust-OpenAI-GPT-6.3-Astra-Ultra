# Offline desktop report

Start with a JSON file from the [desktop study](desktop-study.md). From the repository root, use the pinned Rust toolchain and choose a new output path.

```sh
cargo run --locked --manifest-path research/Cargo.toml --bin desktop-report -- results/desktop-local.json results/report-desktop.html
```

Replace the example input with your own capture. If collecting for the first time, this command creates a footprint survey without launching any game client.

```sh
cargo run --locked --manifest-path research/Cargo.toml --bin desktop -- --output results/desktop-local.json
```

Both tools refuse to replace existing files. For disconnected use, prepare Cargo's dependencies in advance with `cargo fetch --locked --manifest-path research/Cargo.toml` and add `--offline` after `cargo run` when generating HTML. The report generator reads only the supplied study and never launches desktop applications. An identical input with the same generator produces identical HTML. Keep the original JSON for further analysis.

Open the HTML file directly in a browser. No server, scripts, web fonts, external resources or network connection are required. Tab to the chart controls and use the arrow keys to change metrics. Tab to a client's summary and press Enter or Space to inspect exact counts, replay output, collection errors and duplicate versions. Review those strings before sharing a report because diagnostics may contain local paths.

## Interpret the charts

- Bars start at zero and scale independently to the largest observed value in each chart. A missing observation is labeled unavailable. A recorded zero has a numeric label. Executables are rounded to whole MiB for the chart. Inspect exact bytes in the client details.
- The study counts resolved packages, links, dependency depth and names with multiple versions. Client source includes blanks, comments and inline tests. Separate line counts cover integration tests, shaders, build scripts and Slint markup. Shared crates and generated code are outside these counts.
- Existing executable sizes depend on the target, profile, symbols and local build history. The revision and checkout status describe collection time. The study does not verify executable freshness. A dirty capture cannot be reproduced from its revision alone.
- No UI is a graphical baseline. Headless simulation is a separate study. A replay match requires the recorded success status, zero exit code and stdout equal to the survey's expected output. This checks the reported two-tick outcome only. It cannot establish UI parity, graphical correctness or replay agreement beyond that point.
- Use these figures to investigate specific integrations. They do not establish intrinsic framework costs, implementation effort or speed. No timing or power samples are collected.

Run the report's public CLI tests with `cargo test --locked --manifest-path research/Cargo.toml --test desktop_report`.
