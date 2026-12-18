# Bellwether Cut in Slint

The independent Slint client uses Slint's declarative layout, focus scopes, keyboard callbacks, accessibility roles, menu and native event loop. It starts paused. Run these commands from the repository root with a display, installed system fonts, OpenGL and a wgpu adapter.

```sh
cargo run --locked --manifest-path desktop/slint/Cargo.toml
cargo run --locked --manifest-path desktop/slint/Cargo.toml -- --load fixtures/ferry-v1.json
cargo run --release --locked --manifest-path desktop/slint/Cargo.toml -- --replay 6000
```

Use the project cards or press 1 for the tidal lane, 2 for the ferry, 3 for a causeway, 4 for the high bridge or 5 for east-bank housing. The lower strip reports staffing at both tides, flour deliveries and upkeep. Space toggles play, period pauses and steps, and plus and minus choose 1×, 4× or 16×. Tab focuses actions and Enter activates a focused action. Losing focus pauses live play. Use New twice or press R twice to reset. Save or S exports to `saves/<hash>.json` under the current working directory without replacing a previous copy. Supply the path to `--load` to import a saved city. Save before closing the window.

## Integration and limits

The [Slint 1.19.1 Cargo features](https://docs.rs/slint/1.19.1/slint/docs/cargo_features/index.html) expose wgpu 29 and 30. Ebbstreet uses wgpu 31, so the current client takes the shared offscreen [raw wgpu path](../graphics/src/readback.rs). Slint owns a separate FemtoVG OpenGL presentation context. On each chart update, the world is rasterized by wgpu into one 960 × 600 sRGB texture. One GPU copy into a staging buffer, synchronous map and CPU copy produce an RGBA byte vector. Slint's shared pixel buffer receives another CPU copy. FemtoVG then consumes the image for presentation. The renderer uses no CPU world rasterizer. Actual driver upload counts, GPU bandwidth and memory residency have not been measured.

This arrangement keeps world rendering consistent across clients but stalls the UI thread for a readback and adds an image upload path. Treat these costs as properties of this integration. Revisit direct texture sharing when the shared wgpu version and Slint's supported versions align. The `unstable-winit-030` feature is used for native focus loss. Slint's generated vtable macros use internal unsafe allowances, so the workspace sets the unsafe code lint to deny. Handwritten code has no unsafe blocks.

Live play uses monotonic time outside the engine. A 16 ms UI timer advances as many fixed steps as needed and skips unchanged paused frames. The replay schedules one update per [Slint AfterRendering notification](https://docs.rs/slint/latest/slint/enum.RenderingState.html) and polls that notification every millisecond. The notification confirms drawing before buffer swap. It does not measure scanout. Automatic replay ignores game actions. A closed window before completion reports an interrupted replay.

## Verification

```sh
cargo fmt --manifest-path desktop/slint/Cargo.toml --check
cargo clippy --locked --manifest-path desktop/slint/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --locked --manifest-path desktop/slint/Cargo.toml
cargo test --locked --manifest-path desktop/slint/Cargo.toml --features diagnostics --test cli -- --ignored
```

The first tests include Slint's headless testing backend and send keyboard input through a real component. The last command opens windows and requires a graphics adapter. It checks a two-tick replay against the ferry fingerprint and a three-tick trace against the expected image count. Run the diagnostic executable separately to retain raw traces. The lines beginning with `chart,` contain the tick, world rendering plus readback time in nanoseconds, shared buffer creation and property assignment time in nanoseconds, and RGBA byte count. These timings exclude the later FemtoVG presentation pass.

```sh
cargo run --locked --manifest-path desktop/slint/Cargo.toml --features diagnostics -- --replay 65 2>slint-trace.log
```

Set `EBBSTREET_SLINT_CAPTURE` to a new PPM file path in a diagnostic replay to capture the final window. This additional snapshot is excluded from normal builds. Keep instrumentation separate from uninstrumented release comparisons.

## Diagnostic observation

A 65-frame diagnostic replay on Linux ARM64, Apple M1 Pro integrated graphics, Mesa GL 26.3.0-devel, Rust 1.100.1, debug profile, showed 65 chart transfers of 2,304,000 bytes each. The measured payload total was 149,760,000 bytes. The trace counted the application-visible readbacks only. It cannot establish UI frame times, hardware transfer bandwidth or relative framework speed. No release timing, controller navigation, translated layout, screen reader or other desktop platform was verified in this run.

```json
{"ticks":65,"hash":"77222d4fc7251a5e","transfers":65,"chart_bytes":149760000,"driver_upload_bytes":null,"gpu_time_ns":null}
```

## Provenance

[Slint](https://crates.io/crates/slint/1.19.1), [slint-build](https://crates.io/crates/slint-build/1.19.1) and the [testing backend](https://crates.io/crates/i-slint-backend-testing/1.19.1) were verified against crates.io on 18 December 2026 UTC. All use version 1.19.1 and offer GPL-3.0-only, LicenseRef-Slint-Royalty-free-2.0 or LicenseRef-Slint-Software-3.0. The desktop client includes the [AboutSlint attribution widget](https://docs.slint.dev/latest/docs/slint/reference/std-widgets/misc/aboutslint/) under Ebbstreet → About Ebbstreet for the royalty-free desktop option. Preserve it in distributions. The authored layout is in [harbor.slint](../desktop/slint/ui/harbor.slint). Generated Rust is confined to Cargo build output. Artwork and shared dependencies are described in [graphics.md](graphics.md).
