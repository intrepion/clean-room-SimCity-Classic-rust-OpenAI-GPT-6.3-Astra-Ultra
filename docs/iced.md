# Iced desktop client

Run these commands from the repository root. This workspace has a separate lockfile and executable. Rustup reads the root toolchain pin. Use a desktop with a working graphics driver and system fonts. Linux uses winit on Wayland or X11. Install the XKB, Wayland, X11 and Mesa graphics packages for your distribution.

```sh
cargo run --locked --manifest-path desktop/iced/Cargo.toml
cargo run --locked --manifest-path desktop/iced/Cargo.toml -- --load saves/76fa8d44ed996bd5.json
cargo run --release --locked --manifest-path desktop/iced/Cargo.toml -- --replay 6000
```

For the second command, substitute an existing save. Use two ticks for a quick graphical replay. The city starts paused. **Harbor works** spends coins immediately. The numbered buttons and keyboard shortcuts follow the [desktop controls](graphics.md). **Play** or Space toggles the clock. Plus and minus change speed. **Step** or period pauses and advances one tick. **Save** or S creates a file in the working directory under `saves/<hash>.json`. Existing files are preserved. **New** or R requires a second activation to discard the current city. Press Escape to exit. The planner scrolls in small windows.

## Checks

```sh
cd desktop/iced
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --test controls -- --ignored --test-threads=1
cargo test --locked --test client -- --ignored
```

The controls tests without a GPU exercise public actions, elapsed time, the seed 42 fingerprint, restart confirmation and exclusive save creation. The ignored controls tests need an offscreen graphics adapter for Iced's own widget simulator. The ignored client test needs a display and runs a real two-tick window. If Iced's default headless adapter is unavailable, use a supported backend. For a Linux OpenGL test with an optional PNG capture, use the following command from `desktop/iced`.

```sh
WGPU_BACKEND=gl EBBSTREET_CAPTURE_DIR=target cargo test --locked --test controls -- --ignored --test-threads=1
```

The first invocation creates `target/iced-wgpu.png`. The next compares it pixel for pixel. Use identical fonts, driver and settings. The capture shows the 800 × 500 layout at twice logical resolution. The simulator uses a test font and performs a warm-up draw. Do not treat a first capture as independent visual regression evidence.

## Presentation costs and constraints

[iced 0.14.0](https://crates.io/crates/iced/0.14.0), [iced_runtime 0.14.0](https://crates.io/crates/iced_runtime/0.14.0) and [iced_test 0.14.0](https://crates.io/crates/iced_test/0.14.0) are MIT-licensed. Versions were checked against crates.io on 18 December 2026 UTC. The runtime provides explicit image allocation without adding image codecs. The test-only simulator is excluded from the normal release executable.

The application uses Iced messages, subscriptions and built-in widgets. It keeps user interaction separate from the shared engine. Two logical graphics devices are in use. The shared raw wgpu 31.0.1 pipeline renders the world to a 960 × 600 sRGB texture. The [Iced compositor](https://docs.rs/crate/iced_wgpu/0.14.0) depends on wgpu 27.0.1. Their device and texture types cannot be exchanged directly. This integration reads the shared texture into a staging buffer, waits for the GPU, copies the bytes into a CPU vector and requests an Iced GPU image allocation. It keeps the previous allocation visible while the next is pending. There is no CPU world rasterizer.

Each replay step draws the shared world once and submits an image with the same 2,304,000-byte payload. The next step waits for the allocation and a subsequent Iced redraw. While waiting, the compositor can redraw the previous image. Iced redraw notifications count presentation opportunities and do not guarantee scanout. An occluded or minimized window may stall a replay. Interactive ticks follow accumulated elapsed time. Render completion does not choose commands or simulation results.

Local Linux ARM64 checks used an Apple M1 Pro world adapter via Mesa OpenGL. The release command with `--replay 301` reported 301 readbacks, 693,504,000 bytes returned and state hash `5e09b2b0ca438fd9`. The two-tick window test reported 4,608,000 bytes returned and hash `33672fc7f241de1d`. These counts measure the actual CPU vectors received. Physical bus traffic, internal Iced allocation size, upload duration, device memory and frame tail latency remain unmeasured. This path measures a specific integration cost. Re-evaluate shared texture presentation when wgpu versions align.

This first client has fixed shortcuts and system fonts. Rebinding, controller focus, localization and screen-reader verification are outstanding. Test the other desktop operating systems independently.
