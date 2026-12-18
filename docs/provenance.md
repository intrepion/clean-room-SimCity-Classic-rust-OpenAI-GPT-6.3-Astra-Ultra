# Provenance and dependencies

The repository's MIT license covers original Ebbstreet source and artwork. The project began with a public description of a city-building game. [Research notes](inspiration.md) identify the public manuals and designer interview used to understand genre mechanics. No reference game assets, maps, rules tables or source code are included. Bellwether Cut, its tuning and the tidal street design were created for this project.

The sandbox's [terrain, streets and lots](../graphics/src/town/) use original flat shapes drawn in Rust. The building palette uses [original SVG drawings](../web/src/BuildIcon.astro) and the existing lighthouse, DM Sans and Fraunces assets. Its seed 42 town is an [authored series of ordinary construction commands](../crates/engine/src/sandbox/settlement.rs). No new runtime dependencies or external art were added.

The [Rust stable manifest](https://static.rust-lang.org/dist/channel-rust-stable.toml) specified 1.100.1 at selection on 18 December 2026 UTC. The pinned toolchain includes rustfmt, Clippy, LLVM tools and the Wasm standard library. Keep Cargo.lock files under version control. Use `cargo metadata --locked --format-version 1` within each workspace to inspect resolved packages, sources and license expressions.

The root workspace uses [Serde](https://index.crates.io/se/rd/serde) 1.0.230 with derive and [serde_json](https://index.crates.io/se/rd/serde_json) 1.0.157, both MIT or Apache-2.0. The engine uses the SplitMix64 finalizer on a seed and cycle counter for reproducible barge loads. It uses FNV-1a for regression fingerprints. Neither algorithm provides security. The JSON format is described in [saves.md](saves.md).

The Cargo sparse index supplied the stable releases of [cargo-llvm-cov](https://index.crates.io/ca/rg/cargo-llvm-cov) 0.9.4, [cargo-mutants](https://index.crates.io/ca/rg/cargo-mutants) 27.1.0 and [cargo-audit](https://index.crates.io/ca/rg/cargo-audit) 0.23.0 used for checks. [Branch instrumentation](https://doc.rust-lang.org/unstable-book/compiler-flags/coverage-options.html) requires a pinned nightly for coverage only. Game builds stay on stable Rust. GitHub Actions are pinned to release commits verified against their upstream repositories.

## Independent audits

From a checkout with Bash, Git, jq and cargo-audit 0.23.0, use `bash scripts/audit.sh`. The first scan refreshes RustSec. Each subsequent lockfile uses that same database. Vulnerability reports and scan errors fail the command. The warning comparison uses the exact [previously reviewed findings](reviewed-advisories.tsv) in lockfile, advisory, kind, package and version order. New and removed warnings both require review. Run `bash scripts/tests/audit.sh` to exercise this policy with local fixtures.

On 18 December 2026, the 12 Rust lockfiles produced 19 informational findings, including repeated transitive packages. The desktop and graphics lockfiles contain 18 unmaintained-package occurrences across eight packages. Some belong to platform-only or optional graphs. Check reachability with `cargo tree --locked --target all --manifest-path desktop/slint/Cargo.toml -i chrono` and substitute the appropriate manifest and crate for other findings.

The remaining warning is [RUSTSEC-2026-0253](https://rustsec.org/advisories/RUSTSEC-2026-0253.html) on lru 0.16.4. The Iced 0.14.0 integration pulls this through iced_wgpu and cryoglyph 0.1.0. The fix starts with lru 0.18.2, outside that dependency's compatible range. The inspected glyph atlas uses `pop_lru`. The advisory names `pop` with a panicking key destructor. This inspection cannot establish safety. Keep this desktop build experimental. Re-evaluate upstream versions and retest before distribution. [Issue 19](https://github.com/intrepion/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/issues/19) tracks all open warnings.

Use `npm audit` from web for the separate JavaScript graph. Native packaging, redistribution rights and third-party notices require separate review before a store or desktop release. The scheduled Rust audit provides no license or application security certification.
