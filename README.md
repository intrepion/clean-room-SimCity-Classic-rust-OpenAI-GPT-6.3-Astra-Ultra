# Ebbstreet

At low tide, walk to the bakery. At high tide, bring the flour by boat.

An original city builder and a reproducible study of simulation and UI trade-offs. [Design](docs/design.md) · [Glossary](GLOSSARY.md) · [Testing](docs/testing.md) · [Provenance](docs/provenance.md)

Install [Rust through rustup](https://rustup.rs/), a system linker and Git. Windows needs the MSVC C++ build tools, macOS needs Xcode command line tools and Debian/Ubuntu needs build-essential.

```sh
git clone https://github.com/intrepion/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra.git
cd clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra
cargo test --workspace --locked
cargo check --workspace --locked --target wasm32-unknown-unknown
```

Rustup reads rust-toolchain.toml on the first Cargo command. This foundation is the start of the [implementation milestones](https://github.com/intrepion/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/milestones).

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
cargo install --locked cargo-mutants --version 27.1.0
cargo mutants --workspace -j 2
```

Use `cargo clean` in the root workspace to remove its generated build directory. Keep saves and measurements outside build directories. If the pinned Rust target is missing, run `rustup target add --toolchain 1.100.1 wasm32-unknown-unknown`.
