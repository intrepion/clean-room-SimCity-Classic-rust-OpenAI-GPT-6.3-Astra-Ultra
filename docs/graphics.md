# Town and challenge graphics

The [sandbox renderer](../graphics/src/town.rs) builds only the visible lots into the shared world mesh. Its 960 × 600 chart uses square lots and an 8 to 5 viewport. Roads join across shared edges. Vacant zones display a land-use symbol, then change to buildings as they grow. A yellow bolt marks a disconnected zone. Trees, boats, smoke and traffic are decorative. Their positions do not feed the simulation. The raw client opens [the city sandbox](raw-town.md) by default.

For offscreen tests and optional original PNG captures on a Linux OpenGL machine, run the following from the root.

```sh
mkdir -p graphics/target/art
(cd graphics && WGPU_BACKEND=gl EBBSTREET_CAPTURE_DIR=target/art cargo test --locked --all-features --test render -- --ignored)
```

## Bellwether Cut graphics and desktop controls

The raw desktop client and graphical baseline are independent Cargo workspaces. Run these commands from the repository root in a graphical session with a compatible GPU driver.

```sh
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --challenge
cargo run --locked --manifest-path desktop/no-ui/Cargo.toml
```

The raw client starts paused. Staff at least 16 shifts, produce at least 100 loaves and stay solvent through cycle 10. Additional homes on the bakery bank make three workers available at both tides. The crossing cards show the cost to build. The forecast strip reports upkeep per shift and the next high-water delivery with the current crossing. The ferry remains moored during low water. A causeway blocks flour barges until replaced.

| Action | Input |
| --- | --- |
| Select a project immediately | Click a card or press 1 for lane, 2 for ferry, 3 for causeway, 4 for bridge, 5 for east-bank homes |
| Play or pause | Space or Play/Pause. Losing window focus pauses play. |
| Pause and advance one tick | Period or Step |
| Change speed | Plus or minus for 1×, 4× and 16× |
| Export a snapshot | S or Save. Creates a new file in the working directory under `saves/<hash>.json`. A name collision is reported and leaves the existing copy intact. |
| Restart | Press R twice or click New twice. Another action cancels the confirmation. |
| Exit | Escape or close the window. Save before leaving. |

To import, supply a path to a previously exported file. Replace the example filename with the path printed by Save.

```sh
cargo run --locked --manifest-path desktop/raw/Cargo.toml -- --load saves/76fa8d44ed996bd5.json
```

## Shared renderer

The map uses a centered 960 × 600 coordinate system. The `Harbor` projection reads a snapshot of the engine. The actor and water animations are illustrative and never feed decisions into gameplay. Both browser and desktop clients use the same wgpu pipeline. Browser initialization uses [wgpu's WebGPU detection](https://docs.rs/wgpu/latest/wgpu/util/fn.new_instance_with_webgpu_detection.html) with WebGL2 enabled. On desktop we provide the native display handle when creating the instance so that OpenGL can present to the same display as the window.

The raw client batches the HUD and world into a single colored triangle mesh. The CPU builds vertices, and the GPU rasterizes them. Each presentation uses one device, one vertex buffer upload, one render pass, one draw and one direct surface presentation. The application creates no intermediate color textures, texture uploads or readbacks in these two clients. The driver and compositor may have additional costs. Other frameworks can draw into the same attachment after the chart with `Display::frame_with_overlay` or use `Painter` with their own presentation integration.

The graphical baseline runs the ferry replay with no control widgets. Both clients can play the identical fixed workload and exit. Playback advances one step for each acquired display frame, independent of wall time. The headless executable uses no GPU. For a short smoke run substitute 2 for 6000. Expected final fingerprints are `33672fc7f241de1d` after two ticks and `76fa8d44ed996bd5` after 6000 ticks.

```sh
cargo run --release --locked --manifest-path desktop/raw/Cargo.toml -- --replay 6000
cargo run --release --locked --manifest-path desktop/no-ui/Cargo.toml -- --replay 6000
```

The current replay uses the surface's default presentation mode. It checks correctness and supplies a shared scene. It does not yet control VSync, record distributions or support a framework ranking.

## Verification

```sh
cargo test --locked --manifest-path graphics/Cargo.toml --features window
cargo check --locked --manifest-path graphics/Cargo.toml --target wasm32-unknown-unknown --features web --test web
cargo test --locked --manifest-path desktop/raw/Cargo.toml
cargo test --locked --manifest-path desktop/no-ui/Cargo.toml
```

The following smoke tests require a GPU adapter. The desktop tests also open a window. They are excluded from the default test run because CI hosts can lack a display or GPU. The offscreen test performs a GPU readback to check the crossing color at both tides. Set `EBBSTREET_CAPTURE_DIR` to an existing output directory to write `low.png` and `high.png` there. These diagnostic tests are separate from release measurements.

```sh
cargo test --locked --manifest-path graphics/Cargo.toml --features readback --test render -- --ignored
cargo test --locked --manifest-path desktop/raw/Cargo.toml --test client -- --ignored
cargo test --locked --manifest-path desktop/no-ui/Cargo.toml --test replay -- --ignored
```

The first release slice uses ASCII chart lettering, fixed shortcuts and a landscape composition. Full localization, screen reader bindings, controller support, responsive planning panels and graphics device recreation after loss are outstanding. A lost device currently reports an error. Reopen the client with a saved city.

## Artwork and dependencies

The chart geometry, terrain contours, buildings, vessels, walkers, lettering and WGSL were authored for Ebbstreet and use the repository MIT license. No external images, fonts or audio are embedded in the chart or raw HUD. Component versions were checked against the crates.io stable releases on 18 December 2026 UTC. The optional browser and native dependencies only enter the relevant builds.

| Component | Purpose | License |
| --- | --- | --- |
| [wgpu 31.0.1](https://crates.io/crates/wgpu/31.0.1) | World rendering | MIT or Apache-2.0 |
| [winit 0.30.13](https://crates.io/crates/winit/0.30.13) | Native windowing and input | Apache-2.0 |
| [pollster 1.0.3](https://crates.io/crates/pollster/1.0.3) | Native adapter initialization | MIT or Apache-2.0 |
| [bytemuck 1.25.2](https://crates.io/crates/bytemuck/1.25.2) | Typed vertex uploads | Zlib, Apache-2.0 or MIT |
| [web-sys 0.3.107](https://crates.io/crates/web-sys/0.3.107) | Browser canvas handle | MIT or Apache-2.0 |
| [png 0.18.1](https://crates.io/crates/png/0.18.1) | Diagnostic captures in tests | MIT or Apache-2.0 |

## Offscreen compatibility adapter

The optional `readback` feature lets a toolkit consume frames without matching the version of its own rendering API. It retains a 960 × 600 RGBA8 sRGB texture and a staging buffer. Each successful call renders one world, copies the texture into the buffer, waits for GPU completion, maps the buffer and returns an owned CPU copy. This transfers exactly 2,304,000 bytes per captured frame before any conversion or upload by the receiving framework. The fixed width makes the stride 3,840 bytes, meeting wgpu's 256-byte alignment. These byte counts follow from the image format. Actual transfer latency remains unmeasured.

If MSVC reports LNK1104 for a long dependency DLL output path, choose a shorter checkout or set a short local target directory in PowerShell with `$env:CARGO_TARGET_DIR = "$env:TEMP\\ebb"` before building. Clear this override before measuring independent builds.
