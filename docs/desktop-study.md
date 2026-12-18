# Desktop study · First controls

This milestone checks six independent executable integrations. It surveys the packages and source required by each implementation and can check one deterministic action sequence. It does not estimate startup time, frame time, energy, build time or relative framework performance.

The raw client now also includes a city sandbox. Default interactive launches therefore exercise different games. For the six-way replay, `--replay` still selects the same ferry command and challenge in all clients. New raw source and binary measurements include the additional mode. Use the [earlier study](first-study.md) for measurements before the sandbox was added.

## Collect a report

Use the pinned Rust toolchain from the repository root. Each command creates a new file and refuses to replace an existing report. Omit `--output` for JSON on stdout.

```sh
cargo run --locked --manifest-path research/Cargo.toml --bin desktop -- --output results/desktop.json
cargo run --locked --manifest-path research/Cargo.toml --bin desktop -- --target x86_64-pc-windows-msvc --output results/windows.json
```

The study uses locked [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) for the chosen target, fetching dependencies if needed. The first command defaults to the target of the study executable. The second command filters the resolved graph without claiming a successful cross-build.

## Check the same two frames

Build each client first on a host with the [desktop prerequisites](../README.md) and a graphics session. Run only binaries built from trusted source. The examples use release builds. Add `--debug` to the study command if the client builds omitted `--release`.

```sh
cargo build --locked --release --manifest-path desktop/raw/Cargo.toml
cargo build --locked --release --manifest-path desktop/no-ui/Cargo.toml
cargo build --locked --release --manifest-path desktop/egui/Cargo.toml
cargo build --locked --release --manifest-path desktop/gpui/Cargo.toml
cargo build --locked --release --manifest-path desktop/iced/Cargo.toml
cargo build --locked --release --manifest-path desktop/slint/Cargo.toml
cargo run --locked --manifest-path research/Cargo.toml --bin desktop -- --replay --output results/desktop-replay.json
```

The optional replay check runs each available native binary with `--replay 2`. Bellwether Cut starts with seed 42. The player builds the ferry at tick zero. A successful process must print `ticks=2 hash=33672fc7f241de1d` to stdout. The report distinguishes a match, mismatch, missing binary, failed process or timeout after 30 seconds. A requested replay returns a nonzero status after reporting any failures or missing clients. No replay is attempted for a foreign target. Hash agreement establishes this short simulation outcome only. Inspect the rendered game and run each client's behavioral tests separately.

## Read the evidence

- **Graph** counts reachable package IDs excluding the application root. Distinct normal and build dependency links count once per source and destination, including links from the root. Development-only links are excluded. Direct and transitive-only counts partition the dependency total. Depth counts the longest path in edges. Duplicate names have multiple reachable versions. Feature resolution can include features from other target kinds. The graph is an estimate of the package footprint, independent of compiler build units.
- **Source** counts physical lines including blank lines and comments in each client's `src`, `ui`, `tests` and `build.rs`. Rust integration tests, build scripts, Slint markup and WGSL have separate counts. Inline tests count with their containing files. Shared crates, generated build outputs and symlinks are excluded.
- **Executable bytes** measures the existing binary in Cargo's target directory under the requested profile. Explicit `--target` uses the extra triple directory from a corresponding Cargo build. The report does not verify freshness, stripping, debug symbols or package contents. Rebuild on the recorded revision before comparing.
- **Missing values** are null. Metadata or file errors are recorded per client. The revision and dirty flag describe the checkout during collection. The compiler is the one that built the study tool.

## Development observation

A Linux ARM64 metadata check during development on 18 December 2026 UTC resolved all six default-feature graphs. Values may change with the lockfiles and enabled features. No frame measurements were collected by this check.

| Client | Dependencies | Links | Depth | Names with multiple versions |
| --- | ---: | ---: | ---: | ---: |
| Raw wgpu | 137 | 337 | 14 | 6 |
| Graphical baseline | 136 | 334 | 14 | 6 |
| egui | 203 | 507 | 15 | 8 |
| GPUI | 487 | 1,350 | 22 | 21 |
| Iced | 240 | 702 | 17 | 24 |
| Slint | 445 | 1,375 | 21 | 25 |

The separate [headless suite](benchmarks.md) remains the default research executable.
