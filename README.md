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
