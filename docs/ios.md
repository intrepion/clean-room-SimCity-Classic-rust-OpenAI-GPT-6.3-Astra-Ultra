# Ebbstreet on iPhone and iPad

Bellwether Cut runs locally in SwiftUI. The [Rust mobile bridge](../mobile/bridge/ebbstreet.h) owns one city, its rules, previews, saves and rendered harbor. No sign-in, service or network connection is needed to play.

## Build and run

Use Apple Silicon with macOS Tahoe 26.6 or newer. Install the complete [Xcode 27.3](https://developer.apple.com/news/releases/) release (27C47), open it once, accept the license and install an iPhone simulator in Settings → Components. Install [rustup](https://rustup.rs/) and Python 3. The launcher uses the standard Python library to choose a simulator. Run these commands from the repository root.

```bash
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
xcodebuild -version
rustup toolchain install 1.100.1 --profile minimal
bash mobile/ios/test.sh
bash mobile/ios/build.sh
bash mobile/ios/run.sh
```

Set `DEVELOPER_DIR` to the selected Xcode installation if you keep several. The build checks its exact build number, installs the Rust simulator target, builds the locked release library and links the unsigned app into `mobile/ios/target/products/Release-iphonesimulator/Ebbstreet.app`. The launch script prefers a booted iPhone. To choose a particular iPhone or iPad, list the devices with `xcrun simctl list devices available` and pass a device UUID to `bash mobile/ios/run.sh`.

The Xcode project also supports an unsigned compile for an arm64 device.

```bash
bash mobile/ios/build.sh iphoneos
open mobile/ios/Ebbstreet.xcodeproj
```

Installation on a physical device requires your development team, a unique bundle identifier and signing in Xcode. The simulator needs no team. Rebuild the Rust library when its sources or target change. If Xcode reports a missing archive, run the build script for the selected SDK again. The Xcode target consumes the archive directly and runs no project shell build phases.

[Apple's compatibility matrix](https://developer.apple.com/xcode/system-requirements/) lists Swift 6.4 and the iOS 27.3 SDK for this Xcode. The app uses Swift 6 language mode and targets iOS/iPadOS 17 and newer for Observation and SwiftUI. Intel simulators, Mac Catalyst, store distribution and earlier OS versions are outside this target. The [hosted Xcode 27 runner](https://github.blog/changelog/2026-10-15-xcode-27-runner-image-generally-available/) provides the pinned build through [the 27.3 alias](https://github.com/actions/runner-images/blob/main/images/macos/xcode-27-arm64-Readme.md). CI checks the build identifier even if the alias moves.

The Swift sources and project are original work under the repository license. They use Apple's SDK frameworks and built-in system symbols, subject to Apple's SDK terms. There are no Swift package dependencies or downloaded game assets. Rust crates and the shared procedural chart come through [the mobile lockfile](../mobile/bridge/Cargo.lock) and [graphics workspace](graphics.md).

## Playing and saving

- The game opens paused. Select Play, Pause, Step, Next tide or 1×, 4× and 16×. Each active pulse asks Rust for 1, 4 or 16 ordered ticks. A busy device can run slowly. No wall time determines game outcomes or advances a city while inactive.
- Tap a plan to pause and inspect both tides, costs and expected deliveries. Confirm to build or dismiss to keep your current layout. After ten cycles the client pauses on the result. Play resumes the same city after the deadline.
- Open the folder menu to save, load a dated checkpoint, export JSON through Files, import a compatible save or start over. The app pauses when it becomes inactive and attempts a new checkpoint on background entry if progress has changed. A cold launch starts a fresh city. Use Load checkpoint to resume.
- Local checkpoints live in the sandbox's Application Support/Checkpoints directory. Each uses a new timestamp and UUID and fails if the path already exists. Before a load, import or restart the current city must be saved successfully. This preserves each branch, including when Rust declines an invalid import. The picker may point to a third-party file provider. Use On My iPhone or On My iPad for offline files. Keep exports before uninstalling or resetting Simulator. No server sync runs.
- Imports require a regular UTF-8 file of at most 4 MiB without NUL bytes. The app bounds reads, releases security-scoped access, and lets the engine validate the version and replay. A hash identifies state for regression checks and provides no authentication.

The map is decorative for VoiceOver. Native controls and text supply route, staffing, delivery and budget information without relying on color. Enable Reduce Motion to stop periodic chart refreshes. Dynamic Type, scrolling, adaptive controls and system document pickers support different screen sizes. This first interface is English with a light palette. Verify VoiceOver, large text, touch targets and landscape layouts on real devices before release.

## Integration costs and verification

All C calls run on the main actor. The adapter borrows UTF-8 for each command and frees each nonnull result exactly once. Swift decodes ABI 1 snapshots and never settles a shift locally. The shared raw wgpu renderer currently transfers a 960 × 600 × 4-byte RGBA image through the Rust readback buffer into Swift Data and Core Graphics. Each successful transfer contains 2,304,000 bytes. At a nominal two periodic refreshes per second that is 4,608,000 bytes per second of pixel payload before overhead. Tides and construction can trigger additional refreshes. These are calculated sizes. GPU time, UI compositing copies, power use and input latency remain unmeasured. Readback is synchronous and may stall interaction. If drawing fails, the chart is removed and every decision remains available through text controls.

```bash
bash mobile/ios/test.sh
EBBSTREET_TEST_MAP=1 bash mobile/ios/test.sh
swift format lint --strict mobile/ios/Sources/*.swift mobile/ios/Tests/*.swift
```

The standard suite checks project references, parses Swift sources and runs a Foundation host executable against the actual Rust library. It checks fixed-step controls, provisional and rejected orders, a 6,000-tick ferry victory with hash `76fa8d44ed996bd5`, import validation and preservation of both histories. The second command requires a working graphics adapter. On Linux with Mesa, try `WGPU_BACKEND=gl EBBSTREET_TEST_MAP=1 bash mobile/ios/test.sh`. Host tests and a rendered readback passed on Linux arm64 with Swift 6.4.4. Both Apple arm64 static library targets cross-compiled there. That host cannot type-check SwiftUI, sign a device build or run Simulator.

The [iOS workflow](../.github/workflows/ios.yml) tests the host adapter, builds the simulator application and checks that its process survives launch. Touch interaction, background termination, assistive technology, device rendering quality, coverage and energy use remain separate checks. To verify a session manually, preview a ferry, cancel it and check the treasury is unchanged. Build the ferry, select 16× and play to the automatic pause. Verify the result and hash, export it, start over, import the export and inspect the checkpoint list.

For cleanup from the repository root, remove only generated builds. These commands leave Simulator data, exports and benchmark results in place.

```bash
rm -rf -- mobile/ios/target
cargo clean --manifest-path mobile/bridge/Cargo.toml --target-dir mobile/bridge/target
```
