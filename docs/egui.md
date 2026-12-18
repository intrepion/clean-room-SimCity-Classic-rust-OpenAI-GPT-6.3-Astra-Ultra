# Bellwether Cut in egui

This first egui milestone is an independent desktop executable and Cargo workspace. It uses the [native display prerequisites and shared world renderer](graphics.md). Build from the repository root.

```sh
cargo run --locked --manifest-path desktop/egui/Cargo.toml
cargo run --locked --manifest-path desktop/egui/Cargo.toml -- --load fixtures/ferry-v1.json
cargo run --release --locked --manifest-path desktop/egui/Cargo.toml -- --replay 6000
```

The city starts paused. Complete 16 staffed shifts and produce 100 loaves without ending cycle 10 in debt. The top panel shows progress and the next tide. The bottom panel shows the current forecast and build costs. Point at a project to read its effects. Costs are charged immediately. A causeway stops deliveries.

| Action | Input |
| --- | --- |
| Select a project | Click or press 1 for lane, 2 for ferry, 3 for causeway, 4 for bridge or 5 for homes |
| Play or pause | Space or the Play/Pause button. Losing window focus pauses live play. |
| Change speed | Click 1×, 4× or 16×, or use plus and minus |
| Pause and advance one tick | Period or Step |
| Save | S or Save creates a new file in the working directory under `saves/<hash>.json`. File collisions are reported. Pass that file to `--load` to resume. |
| Reset | R or Reset opens a confirmation dialog. Enter restarts and Escape cancels. |
| Exit | Save before closing the window |

## Integration decision

[egui-wgpu 0.38.1](https://docs.rs/crate/egui-wgpu/0.38.1) requires wgpu 30. The shared renderer uses wgpu 31. The [Cargo type boundary](https://doc.rust-lang.org/cargo/reference/resolver.html#version-incompatibility-hazards) would prevent passing the shared render target directly into that adapter.

This client runs its own egui panels, widgets, modal, tooltips, focus and input through [egui-winit](https://docs.rs/egui-winit/0.38.1/egui_winit/struct.State.html). Its local [painter](../desktop/egui/src/overlay.rs) uses egui's tessellated triangles. It draws a second pass on the shared wgpu device, queue, command encoder and surface attachment. No second device, intermediate world texture, CPU world rasterization or GPU readback is required. The cost is CPU vertex expansion and transformation, a vertex upload per frame, CPU glyph rasterization and font atlas updates. Only the built-in font atlas and clipped meshes are supported. Custom paint callbacks and user textures would require additional work. Reevaluate the adapter when the official crate supports the same wgpu major.

An instrumented check on Linux ARM64, Apple M1 Pro, Mesa GL 26.3.0-devel, observed a paused 1474 × 912 frame with four UI draw calls and 114,720 bytes of UI vertices. At the switch to 2× scale, the atlas upload was 524,288 bytes. These counts depend on the text, geometry and scale. The trace does not measure frame times. Enable the trace in a separate run and keep its output out of primary benchmarks.

```sh
EBBSTREET_EGUI_TRACE=1 cargo run --release --locked --manifest-path desktop/egui/Cargo.toml -- --replay 20
```

On PowerShell, set `$env:EBBSTREET_EGUI_TRACE = "1"`, run the Cargo command and then use `Remove-Item Env:EBBSTREET_EGUI_TRACE`.

Measured at this milestone with physical line counts including blanks and comments, the egui controls took 311 Rust lines. Window integration took 200, the painter took 214 plus 26 WGSL lines and the tests took 169 Rust lines. No generated code is checked into this client. Labor time was not measured. Debugging uncovered missing glyphs with egui's empty default feature set and repeated idle redraws when forwarding a repaint request from an existing redraw event. The client now enables packaged fonts and lets egui's next frame deadline govern idle updates.

## Verification and provenance

```sh
cargo fmt --manifest-path desktop/egui/Cargo.toml --check
cargo clippy --locked --manifest-path desktop/egui/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path desktop/egui/Cargo.toml
cargo test --locked --manifest-path desktop/egui/Cargo.toml --test controls -- --ignored
```

The last command requires a live graphics adapter and desktop session. It presents two frames and checks the same hash as the headless ferry workload. A 6,000-frame graphical release replay returned `76fa8d44ed996bd5` on the Linux host. The replay advances one tick per acquired frame and does not accept game commands. Windows and macOS runtime parity, screen-reader integration, controllers and translated text remain unverified. This is an implementation baseline for subsequent UI milestones.

Stable releases were checked against the crates.io index on 18 December 2026 UTC. [egui](https://crates.io/crates/egui/0.38.1) and [egui-winit](https://crates.io/crates/egui-winit/0.38.1) 0.38.1 use MIT or Apache-2.0. [epaint_default_fonts](https://crates.io/crates/epaint_default_fonts/0.38.1) 0.38.1 supplies unmodified Hack, Ubuntu Light and egui icons. Its license expression includes OFL-1.1 and Ubuntu-font-1.0. Retain the upstream font licenses and notices when packaging binaries. The shared versions of winit, wgpu and bytemuck are recorded in [graphics](graphics.md). The painter, shader and application code are original to Ebbstreet.
