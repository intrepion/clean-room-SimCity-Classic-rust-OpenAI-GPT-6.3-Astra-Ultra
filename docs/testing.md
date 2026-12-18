# Testing Ebbstreet

Use each approved public boundary for one failing behavior at a time. Run that test, make the smallest change that passes, then refactor with the suite green.

| Boundary | What it detects | Separate checks still needed |
| --- | --- | --- |
| Engine commands and queries | Tide, transport, budgets, progress and forecast correctness | Platform input and drawing |
| Save, load and replay | Invalid files, compatibility, divergence and ordering | Filesystem errors and browser persistence |
| Headless process | Command line, errors, exit status and reproducible output | Graphics and real input |
| Harbor scene and rendered frame | Geometry, device integration and presentation | Human readability and assistive technology |
| Web and desktop controls | Actions, speed, resize, keyboard and persistence | Real device accessibility and touch |
| Benchmark executable | Workload identity, statistical summaries and raw output | Power, thermal drift and driver behavior |

Target 100% line and branch coverage where practical. Report per component. Never substitute host coverage for a browser or GPU run. Count generated bindings separately. Keep source exclusions and tool limitations explicit. CI runners are suitable for correctness checks. Benchmark gates require matched, characterized machines and repeated observations.

## Root coverage gate

On Linux or macOS install jq and the coverage tools listed in the README and run `bash scripts/coverage.sh`. The gate checks every reported file independently and requires all three root packages to appear. It requires 100% of LLVM's measured lines and branches. An empty branch set is not a measured percentage. The pinned Linux ARM64 run reported 253 of 253 lines and 56 of 56 branches, including no countable branches in storage. Regions and generic instantiations are separate measures.

There are no manual source exclusions within the three root packages. Integration test harnesses exercise production code but do not contribute to the denominator. Other workspaces have separate build graphs and are outside this measurement. Their coverage must be disclosed separately. The dated nightly only supplies the currently unstable branch counters. Run ordinary builds and benchmarks on the stable toolchain.

Mutation tests run in disposable copies. The repository configuration honors gitignore so unrelated build artifacts, saves and measurement directories stay out of those copies. No mutants are filtered out by project policy.
