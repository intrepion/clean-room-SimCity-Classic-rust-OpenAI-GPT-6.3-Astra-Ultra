# Shared mobile interface

Both mobile apps operate one local Bellwether Cut per process. Rust owns the city. The UI serializes edits and reads in user order on one executor and requests a fixed number of ticks. Pause, lifecycle, input, save destinations and pacing belong to the host. A suspended app accrues no ticks. The mutex protects memory, it does not define an ordering protocol for concurrent callers.

## Calls

- [C header](../mobile/bridge/ebbstreet.h) for Swift. Provide a borrowed NUL-terminated UTF-8 string to `ebb_command`. Copy the result before calling `ebb_free` exactly once. Treat null as an internal failure. Inputs and buffers must remain valid until the function returns.
- Kotlin calls instance methods `command(String): String` and `rgba(): ByteArray?` on `org.ebbstreet.game.Native`. The VM owns the return values. The Linux host test uses the same signatures. [jni 0.22.5](https://index.crates.io/3/j/jni) is MIT or Apache-2.0. JNI exceptions represent adapter failures.
- The C static library and Android shared library use the same Rust engine, [graphics](graphics.md) and [locked dependencies](../mobile/bridge/Cargo.lock). Rebuild the native library whenever a signature or a reply changes. The interface is internal and versioned with each app.

| Input | Effect |
| --- | --- |
| `new` or `state` | Reset to seed 42 or query without changing the city |
| `advance 300` | Run the given nonnegative integer number of ticks within the save limit |
| `lane`, `ferry`, `causeway`, `bridge`, `homes` | Apply the project at this tick |
| `preview ferry` | Return the projected state for the named project without applying it |
| `save` | Include the portable JSON text in the reply's save field |
| `load <json>` | Validate and replay a [v1 save](saves.md) before replacing the city |

Every reply carries `abi` set to 1 and a `costs` object keyed by lowercase project names, including unaffordable projects. A JSON reply contains tick, money, flour, loaves, shifts, homes, crossing, tide, status and a hexadecimal hash. Low and high attendance use the keys `low` and `high`. Delivery and upkeep use `delivery` and `upkeep`. A rejected order returns the current state with an additional error string. Enforce the 4 MiB file limit before reading imported files into host memory.

## Drawing costs

Use `ebb_rgba` with capacity of at least 2,304,000 bytes. A return of 1 means a complete, tightly packed 960 × 600 RGBA8 image. A return of 0 leaves the destination unchanged. Kotlin receives an array of that size or null. The host can continue to use the numeric forecasts when the adapter is unavailable. Reuse the same rendering thread for the thread-local wgpu device.

This first integration makes a synchronous GPU readback and a copy into native storage on every requested image. Displaying the result can require another upload. The chart is a visual snapshot and does not advance time. A direct native surface is a future experiment. No device latency, battery or thermal claims are supported yet.

## Linux checks

Use the pinned Rust toolchain, a JDK with javac and a Mesa driver. Set `WGPU_BACKEND=gl` for OpenGL or `WGPU_BACKEND=vulkan` for Vulkan. Run from the repository root.

```sh
cd mobile/bridge
cargo test --locked -- --include-ignored
cargo build --locked
javac -d target/jvm tests/Native.java
java --enable-native-access=ALL-UNNAMED -Djava.library.path=target/debug -cp target/jvm org.ebbstreet.game.Native --render
cd ../..
```

The Java smoke test checks the ferry hash and the image size. Rust tests also check chart colors and the short-buffer path. Without a graphics adapter, omit `-- --include-ignored` and `--render`. Cross-target checks and host tests leave physical-device accessibility, lifecycle and rendering to device validation.
