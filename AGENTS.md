# Ebbstreet contributors

Read GLOSSARY.md, docs/design.md, docs/testing.md and applicable ADRs first.

- Plan work in milestone issues. Branch from current main with `codex/<issue>-<topic>`. Make focused commits, open draft pull requests and require all applicable checks before merging.
- Start each behavior with one failing test at its public boundary. Keep tests green while refactoring. Include documentation, compatibility and reproducible commands with changes. Treat warnings and coverage drops as findings.
- Keep Rust simulation pure. Use fixed ticks, integer quantities, deterministic ordering and explicit seeds. No clocks, platform I/O, rendering, async timing or thread-dependent decisions in the engine. Version rules, saves and replays. Verify hashes across implementations.
- Keep the full local game account-free. Never overwrite divergent saves. External data needs bounds, validation and explicit failure handling.
- Use only original game code, artwork, audio, maps and names. Record provenance and dependency licenses. Never consult reference game source or import its assets.
- Keep independent desktop Cargo workspaces, lockfiles and executables. Share the raw wgpu world and application semantics. Each framework owns UI, input, layout and accessibility. Separate headless and graphical baselines.
- Verify current stable or LTS versions upstream, pin tools and lock dependencies. Document exceptions. Require measurements before introducing ECS, threads, SIMD or architectural optimizations.
- Preserve raw measurements and report unsupported metrics. Separate profiling, hardware and software rendering. Never run untrusted PRs on privileged or personal runners.
- Cleanup only known generated outputs. Preserve source, configuration, lockfiles, saves and retained results.
