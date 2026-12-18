# Bellwether Cut in GPUI

From the root, with a working graphical session, use the following.

```sh
cargo run --locked --manifest-path desktop/gpui/Cargo.toml
cargo run --locked --manifest-path desktop/gpui/Cargo.toml -- --load fixtures/ferry-v1.json
cargo test --locked --manifest-path desktop/gpui/Cargo.toml
cargo test --locked --manifest-path desktop/gpui/Cargo.toml --test window -- --ignored
cargo run --release --locked --manifest-path desktop/gpui/Cargo.toml -- --replay 6000
```

The game starts paused. Click controls or press 1–5 to select lane, ferry, causeway, bridge or homes. Use Space to toggle play, period for a single step, N for the next tide, plus and minus for speed. S saves under `saves/<hash>.json` in the working directory. R twice discards the live city and starts again. Save before using Escape to close the window.

## Presentation

GPUI owns its platform loop, focus, accessibility labels and declarative element tree. A next-frame callback schedules replay steps and requests redraws during play. The normal clock accumulates elapsed time outside the engine. An unchanged city reuses the current chart image. The planner keeps a single image reference and asks GPUI to release the previous atlas image when replacing it.

The Linux dependency graph resolves a single wgpu version. Our portable integration does not share GPUI's presentation device. It uses the common [offscreen compatibility path](graphics.md), a synchronous 2,304,000-byte GPU readback for a changed chart, a CPU RGBA to BGRA conversion in place, and GPUI's image upload. No CPU world rasterization occurs. The actual GPU memory and upload bandwidth are unmeasured. The cost of this work belongs to the current adapter. A future platform-specific texture-sharing experiment needs its own results.

Local Linux ARM64 tests checked the two-tick hash and the rendered image at a narrow window size. Keyboard and button behavior are covered in part. Full controller access, screen reader validation, localization and the later planning tools remain outstanding.

The [GPUI](https://crates.io/crates/gpui/0.3.0) and [gpui_platform](https://crates.io/crates/gpui_platform/0.3.0) crates are version 0.3.0 under Apache-2.0. The [image crate](https://crates.io/crates/image/0.25.10) 0.25.10 is MIT or Apache-2.0. Versions were checked against the crates.io sparse index on 18 December 2026 UTC. GPUI uses the platform font. Apple targets enable runtime shader compilation to avoid a build dependency on a separately installed Metal shader toolchain.
