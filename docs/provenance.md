# Provenance and dependencies

The repository's MIT license covers original Ebbstreet source and artwork. The project began with a public description of a city-building game. [Research notes](inspiration.md) identify the public manuals and designer interview used to understand genre mechanics. No reference game assets, maps, rules tables or source code are included. Bellwether Cut, its tuning and the tidal street design were created for this project.

The [Rust stable manifest](https://static.rust-lang.org/dist/channel-rust-stable.toml) specified 1.100.1 at selection on 18 December 2026 UTC. The pinned toolchain includes rustfmt, Clippy, LLVM tools and the Wasm standard library. Keep Cargo.lock files under version control. Use `cargo metadata --locked --format-version 1` within each workspace to inspect resolved packages, sources and license expressions.
