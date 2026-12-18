# Ebbstreet

Lay streets by the river, zone neighborhoods and watch a small town grow.

An original city builder and a reproducible study of simulation and UI trade-offs. [Design](docs/design.md) · [Glossary](GLOSSARY.md) · [Testing](docs/testing.md) · [Provenance](docs/provenance.md)

Start with the [browser game](#play-in-the-browser) or the [desktop game](#play-on-desktop). The browser and raw wgpu desktop client open the [city sandbox](docs/town-rules.md). The other desktop toolkits, native mobile clients, network play and benchmark replays still use the Bellwether Cut challenge. See [first measurements](docs/first-study.md) and [run the complete study](#run-the-complete-supported-study).

![A street across the river connects a new neighborhood of homes and shops to the starter town.](docs/images/river-town.png)

Install [Rust through rustup](https://rustup.rs/), a system linker and Git. Windows needs the MSVC C++ build tools, macOS needs Xcode command line tools and Debian/Ubuntu needs build-essential.

```sh
git clone https://github.com/intrepion/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra.git
cd clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra
cargo test --workspace --locked
cargo check --workspace --locked --target wasm32-unknown-unknown
```

Rustup reads rust-toolchain.toml on the first Cargo command. Follow the [implementation milestones](https://github.com/intrepion/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/milestones).

## Check a city without a display

Create the same starter city as the graphical clients, then verify its saved command history. Supply a new file name for each export. Replace `starter.json` in the second command with a sandbox file from the browser or desktop to inspect another city.

```sh
cargo run --release --locked -p ebbstreet-headless -- starter --save starter.json
cargo run --release --locked -p ebbstreet-headless -- town starter.json
```

Both starter commands report 240 residents, 120 jobs, 3,931 coins and hash `3ecd6df0444a5b86` at tick 150. The sandbox has its own [rules and replay format](docs/town-rules.md). Bellwether Cut saves still use the original `replay` command.

## Play Bellwether Cut headlessly

Keep your bakery supplied for ten cycles. Earn at least 100 loaves and 16 staffed shifts with a nonnegative treasury by tick 6000. Continue afterward to explore a different plan. The city starts with 70 coins, six flour and one tidal lane.

Each 300-tick shift ends with high-water delivery when available, then each present worker turns one flour into one loaf and earns one coin. Pay upkeep after production. At normal speed a shift is 30 seconds. The headless command advances directly without sleeping.

| Action | Construction | Upkeep per shift | Low / high workers | High-water delivery |
| --- | ---: | ---: | ---: | --- |
| lane | 0 | 2 | 6 / 0 | 12–16 flour |
| ferry | 16 | 5 | 6 / 4 | 12–16 flour |
| causeway | 10 | 2 | 6 / 6 | blocked |
| bridge | 100 | 3 | 6 / 6 | 12–16 flour |
| homes | 50 | unchanged | +3 / +3 | unchanged |

Only one crossing can be active. Rebuilding does not refund construction. Homes can be built once on the bakery bank. The bridge generally requires saving beyond the challenge. Try different timings with `run SEED TICKS [TICK:ACTION ...]`. Same-tick actions follow argument order.

```sh
cargo run --locked --release -p ebbstreet-headless -- run 42 6000 0:ferry
cargo run --locked --release -p ebbstreet-headless -- run 42 6000 300:homes --save bakery.json
cargo run --locked --release -p ebbstreet-headless -- replay bakery.json
cargo run --locked --release -p ebbstreet-headless -- replay fixtures/ferry-v1.json
```

The first and last commands must report `hash=76fa8d44ed996bd5`. Choose a new filename if a save already exists. [Save format and limits](docs/saves.md)

## Verify the root workspace

From the repository root, the following commands work in Bash, zsh and PowerShell with rustup on PATH.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo install --locked cargo-audit --version 0.23.0
cargo audit --deny warnings
cargo install --locked cargo-llvm-cov --version 0.9.4
rustup toolchain install nightly-2026-12-18 --profile minimal --component llvm-tools-preview
cargo +nightly-2026-12-18 llvm-cov --branch --workspace --locked --summary-only
# For the regression gates, run these four lines in Bash with jq installed.
bash scripts/tests/coverage.sh
bash scripts/coverage.sh
bash scripts/coverage.sh research
bash scripts/coverage.sh server
cargo install --locked cargo-mutants --version 27.1.0
cargo mutants --workspace -j 2
```

Use `cargo clean` in the root workspace to remove its generated build directory. Keep saves and measurements outside build directories. If the pinned Rust target is missing, run `rustup target add --toolchain 1.100.1 wasm32-unknown-unknown`.

## Reproduce the headless measurements

Run these commands from the repository root. Each output directory must be new. The first `run` command executes all supported headless workloads. The next three isolate each workload.

```sh
cargo test --locked --manifest-path research/Cargo.toml
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/run-a
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/simulation simulate
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/encode save
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/decode load
```

Repeat the full run on the second revision with the same hardware, compiler, power settings and flags. From the same checkout after switching revisions, or with absolute paths to both result directories, run the following.

```sh
cargo run --release --locked --manifest-path research/Cargo.toml -- run results/run-b
cargo run --release --locked --manifest-path research/Cargo.toml -- compare results/run-a results/run-b results/compare.html
cargo clean --manifest-path research/Cargo.toml
```

Open `results/run-a/report.html` or `results/compare.html` directly in a browser. Raw samples and environment fields are in `results.json`. Cleaning the benchmark build leaves those results intact. See [methodology and limits](docs/benchmarks.md). Graphics, network, device power and build-time comparisons remain unmeasured. The scheduled hosted run is a smoke test. It cannot set performance regression limits.

## Play on desktop

Windows requires the Visual Studio C++ desktop workload and a DirectX 12 or Vulkan driver. macOS requires `xcode-select --install` and Metal. On Debian or Ubuntu, install the native window libraries and a Vulkan or OpenGL driver.

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libwayland-dev mesa-vulkan-drivers
```

Use these commands on any of the three desktop systems, from the repository root.

```sh
cargo run --release --locked --manifest-path desktop/raw/Cargo.toml
cargo run --release --locked --manifest-path desktop/no-ui/Cargo.toml
```

The first opens a starter city paused. Press Space or click Play to watch the vacant zones fill. Try dragging Bridge across the three water squares at the east end of the main street, extending it with Road, then placing Homes beside it. Inspect a building to see what it needs. Press S to make a new local save. See [raw desktop controls](docs/raw-town.md) for shortcuts and advice on starting from scratch.

The second command shows Bellwether Cut without controls and exits after the ferry replay. The graphical baseline needs a display. Use the headless executable on a machine without one.

```sh
# Start on empty land, resume a sandbox save, or open the original challenge.
cargo run --release --locked --manifest-path desktop/raw/Cargo.toml -- --seed 42
cargo run --release --locked --manifest-path desktop/raw/Cargo.toml -- --town starter.json
cargo run --release --locked --manifest-path desktop/raw/Cargo.toml -- --challenge
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --load fixtures/ferry-v1.json
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --replay 6000
cargo run --locked --manifest-path desktop/no-ui/Cargo.toml -- --replay 6000
cargo test --locked --manifest-path graphics/Cargo.toml --all-features
cargo test --locked --manifest-path desktop/raw/Cargo.toml
cargo test --locked --manifest-path desktop/no-ui/Cargo.toml
```

See [graphics and smoke tests](docs/graphics.md) for adapter requirements and diagnostic readbacks. If automatic GPU selection fails on Linux, try setting `WGPU_BACKEND=gl` before launching. Use `cargo clean --manifest-path desktop/raw/Cargo.toml`, `cargo clean --manifest-path desktop/no-ui/Cargo.toml` and `cargo clean --manifest-path graphics/Cargo.toml` independently.

## Play in the browser

Install [Node.js 26.15.1 LTS](https://nodejs.org/dist/v26.15.1/) with npm 11.21.3 and the Rust prerequisites above. Use the following from the repository root in Bash, zsh or PowerShell.

```sh
cd web
cargo install wasm-bindgen-cli --locked --version 0.2.130
npm ci
npm run build
npm run preview -- --host 127.0.0.1
```

Open the printed localhost address. Choose **New city → Start empty** to build from scratch. Drag out a road, place a power station beside it and zone Homes along the street. Press **Play**. Add shops and industry for jobs. Try the book button for controls and **Inspect** to explain growth. The **Bellwether Cut** link opens the separate bakery challenge. The game begins paused. Use **Saves** to save a copy, load, export or import. No server account is needed. For offline use, visit the production build once and let its service worker finish installing. Keep the same URL. Export before clearing browser data.

For development use `npm run dev`. Rebuild the Wasm bundle with `npm run wasm` after editing Rust. To test from `web/` after the production build, use the following.

```sh
npm audit
npx playwright install chromium
npm test
cd ..
```

On Linux, use `npx playwright install --with-deps chromium` to install missing browser libraries. GitHub Actions builds and tests under the repository name. Only a push to main can deploy to Pages. [Web instructions](docs/web.md) cover path overrides, storage, browser fallbacks and offline troubleshooting.

## Independent desktop toolkits

Each of the following is an independently buildable Rust application with its own dependency graph and lockfile. Use the desktop prerequisites above. Linux also needs system fonts and the font, XCB, OpenGL and Vulkan development libraries. On Ubuntu use `sudo apt-get install libxcb1-dev libfontconfig1-dev libssl-dev libgl1-mesa-dev libvulkan-dev fonts-dejavu-core`. Use a short checkout path on Windows to avoid linker path limits.

```sh
cargo run --locked --release --manifest-path desktop/gpui/Cargo.toml
cargo run --locked --release --manifest-path desktop/egui/Cargo.toml
cargo run --locked --release --manifest-path desktop/slint/Cargo.toml
cargo run --locked --release --manifest-path desktop/iced/Cargo.toml
```

All accept `-- --load fixtures/ferry-v1.json` or `-- --replay 6000`. For a fast presentation smoke test use `-- --replay 2`. Run the tests separately.

```sh
cargo test --locked --manifest-path desktop/gpui/Cargo.toml
cargo test --locked --manifest-path desktop/egui/Cargo.toml
cargo test --locked --manifest-path desktop/slint/Cargo.toml
cargo test --locked --manifest-path desktop/iced/Cargo.toml
```

The [GPUI](docs/gpui.md), [egui](docs/egui.md), [Slint](docs/slint.md) and [Iced](docs/iced.md) guides describe controls, integration costs, diagnostic tests and limitations. Inspect all six graphs, then verify their built release executables in a graphical session.

```sh
cargo run --locked --manifest-path research/Cargo.toml --bin desktop -- --output results/graphs.json
cargo run --locked --manifest-path research/Cargo.toml --bin desktop -- --replay --output results/desktop.json
```

Use `--debug` after the final `--` to inspect debug builds. See [desktop study](docs/desktop-study.md). To clean all six desktop build directories from Bash or zsh, use the following.

```sh
for ui in raw no-ui gpui egui slint iced; do cargo clean --manifest-path "desktop/$ui/Cargo.toml"; done
```

In PowerShell use the following.

```powershell
foreach ($ui in 'raw','no-ui','gpui','egui','slint','iced') { cargo clean --manifest-path "desktop/$ui/Cargo.toml" }
```

## Play on Android

On x86-64 Linux or macOS install Rustup, Temurin 27.0.1.1+4 and the [Android command-line tools](https://developer.android.com/studio#command-tools). Set `JAVA_HOME` and `ANDROID_HOME` to the JDK and SDK. Connect an ARM64 or x86-64 device with USB debugging enabled or launch an emulator with API 29 or newer. Use Bash from the repository root.

```bash
cd mobile/android
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
sdkmanager 'platform-tools' 'platforms;android-37.2' 'build-tools;37.0.0' 'ndk;30.0.16248370'
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/30.0.16248370"
./build-native.sh
./gradlew --no-daemon testDebugUnitTest assembleDebug
adb devices
adb install -r build/outputs/apk/debug/*.apk
adb shell am start -n org.ebbstreet.game/.MainActivity
cd ../..
```

Rebuild the shared library after Rust changes. [Android](docs/android.md) covers additional device checks and host limitations. The [native interface](docs/native.md) describes the command and image formats, ownership, host tests and copy costs.

## Play on iOS

Use Apple silicon, Python 3, Rustup, Xcode 27.3 (27C47) and an iOS 17 or newer iPhone Simulator runtime. Install the runtime under Xcode Settings → Components. Adjust the Xcode path if necessary.

```bash
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
xcodebuild -version
bash mobile/ios/test.sh
bash mobile/ios/build.sh
bash mobile/ios/run.sh
```

For a device build use `bash mobile/ios/build.sh iphoneos`. The output is unsigned. Installation on a device requires signing with an Apple development team. See [iOS](docs/ios.md) for troubleshooting and device tests.

## Host a local cooperative session

The graphical clients are fully local. Two players can test the optional authoritative service via ConnectRPC on a trusted computer. The host and planner share one city. Only the host can run time forward. Use Linux, Bash, Rustup, a C compiler, curl, jq and OpenSSL. Run the following from the repository root in one shell. The session uses a new database to keep existing progress intact.

```bash
cargo test --locked --manifest-path server/Cargo.toml
cargo build --locked --release --manifest-path server/Cargo.toml
umask 077
host_key="$(openssl rand -hex 32)"
planner_key="$(openssl rand -hex 32)"
session_dir="$(mktemp -d)"
EBBSTREET_HOST_TOKEN="$host_key" EBBSTREET_PLANNER_TOKEN="$planner_key" \
  EBBSTREET_DB="$session_dir/coop.sqlite3" server/target/release/ebbstreet-server &
server_pid=$!
```

After the server reports that it is listening, use both credentials in the same shell.

```bash
harbor_call() {
  printf 'Authorization: Bearer %s\n' "$1" |
    curl -q --noproxy '*' -sS -H @- -H 'Connect-Protocol-Version: 1' \
      -H 'Content-Type: application/json' --data "$3" \
      "http://127.0.0.1:8787/ebbstreet.v1.Harbor/$2" | jq .
}
harbor_call "$host_key" Read '{}'
harbor_call "$planner_key" Submit '{"expectedRevision":"1","requestId":"crossing","project":"ferry"}'
harbor_call "$host_key" Submit '{"expectedRevision":"2","requestId":"play","ticks":6000}'
harbor_call "$planner_key" Read '{}'
kill -INT "$server_pid"
wait "$server_pid"
unset host_key planner_key
printf 'Session folder %s\n' "$session_dir"
```

Expect revision 3 and the ferry hash. If a revision conflicts, read the current state and decide whether to resubmit. Never forward the local port. Temporary files may disappear on reboot. [Server guide](docs/server.md) explains persistent play, export, authentication, retries and conflict handling. Use `cargo clean --manifest-path server/Cargo.toml` for server builds only.

## Run the complete supported study

Use Bash on Linux, macOS or Windows with Git Bash. The first command runs the timing suite and the six desktop dependency surveys without opening any windows. The second also builds and verifies all six graphical executables. Each session needs its own new directory.

```bash
bash scripts/measure.sh results/first-session
bash scripts/measure.sh results/graphical-session --replay
```

Open `report.html` and `desktop.html` inside the session directory. These files also work offline. Keep `results.json`, `summary.json` and `desktop.json` to reproduce the comparison. See the [desktop report guide](docs/desktop-report.md) to render a new report from a saved capture. Only the headless workloads are timed. The graphical check exercises two ticks and collects source counts, dependency information and executable sizes.

## Test all components

From the root on a Linux desktop with the packages above, install jq and the web, Rust, JVM and Kotlin prerequisites first. Install Swift 6 on Linux to exercise the Swift host controls. Use the dedicated Android and iOS instructions above for the SDK builds. GitHub-hosted jobs cover the other operating systems.

```bash
set -e
for ws in . graphics research mobile/bridge server desktop/{raw,no-ui,egui,gpui,iced,slint}; do
  (cd "$ws" && cargo fmt --all --check && \
    cargo clippy --locked --all-targets --all-features -- -D warnings && \
    cargo test --locked --workspace --all-features)
done
(cd web && cargo fmt --check && cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings && \
  npm ci && npm audit && npm run build && npx playwright install chromium && npm test)
bash scripts/tests/audit.sh
bash scripts/audit.sh
bash scripts/tests/measure.sh
bash scripts/tests/graphical.sh
bash mobile/android/test-controls.sh
bash mobile/ios/test.sh
(cd mobile/bridge && cargo test --locked -- --include-ignored && cargo build --locked && \
  javac -d target/jvm tests/Native.java && \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path=target/debug -cp target/jvm org.ebbstreet.game.Native --render)
```

For GPU and window-specific tests see the [graphics guide](docs/graphics.md) and the individual toolkit guides. Some tests require a display or a particular adapter. Generated ConnectRPC documentation examples remain outside the server integration tests. See the [testing strategy](docs/testing.md) for coverage boundaries and the [audit notes](docs/provenance.md) for open warnings.

## Clean just the build products

Keep saves and research output in `saves/` and `results/`, outside generated directories. Stop builds, running clients and the preview first. With default build paths, run the following from the repository root in Bash.

```bash
for ws in . graphics research server web mobile/bridge desktop/{raw,no-ui,egui,gpui,iced,slint}; do
  cargo clean --manifest-path "$ws/Cargo.toml" --target-dir "$ws/target"
done
rm -rf -- web/dist web/.astro web/src/generated web/test-results mobile/ios/target mobile/android/build
rm -f -- mobile/android/src/main/jniLibs/{arm64-v8a,x86_64}/libebbstreet_mobile.so
```

This also removes any locally installed Wasm CLI under `web/target`. Reinstall the CLI on PATH if necessary. The commands leave lockfiles, source, packaged dependency notices, local cities, third-party package caches and retained results alone. If you have customized output paths, clean only the directories dedicated to this checkout.
