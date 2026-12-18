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

## City sandbox

Exercise the [engine and replay cases](town-rules.md), [raw controls](raw-town.md) and [browser tests](web.md) separately. The browser cases use mouse, touch and keyboard input. They check continuous road construction, monthly development and decline, a bridge cut, taxes, camera movement, local backups and opening offline under the repository path. The shared starter at tick 150 and its next month at tick 200 provide cross-client checkpoints. These tests do not establish parity with other toolkits that still play the crossing.

## Root coverage gate

On Linux or macOS install jq and the coverage tools listed in the README and run `bash scripts/coverage.sh`. The gate checks every reported file independently and requires all three root packages to appear. It requires 100% of LLVM's measured lines and branches. An empty branch set is not a measured percentage. The pinned Linux ARM64 run reported 666 of 666 lines and 138 of 138 branches, including no countable branches in storage. Regions and generic instantiations are separate measures.

There are no manual source exclusions within the three root packages. Integration test harnesses exercise production code but do not contribute to the denominator. Other workspaces have separate build graphs and are outside this measurement. Their coverage must be disclosed separately. The dated nightly only supplies the currently unstable branch counters. Run ordinary builds and benchmarks on the stable toolchain.

Mutation tests run in disposable copies. The repository configuration honors gitignore so unrelated build artifacts, saves and measurement directories stay out of those copies. No mutants are filtered out by project policy.

## Research and service gates

The research tool and server have independent locked workspaces. Use the coverage tools from the README in a Git checkout. The check requires each tracked Rust source under the selected workspace's src directory to appear in the report. For these two workspaces, compare exact line and branch fractions against independently measured baselines.

| Workspace | Lines | Branches |
| --- | ---: | ---: |
| Research | 632 / 689 | 106 / 137 |
| Server | 297 / 327 | 53 / 62 |

These are Linux measurements on the pinned nightly. A new test runs the research CLI against an isolated clean checkout and the same checkout with a local change. This covers both classification paths regardless of the developer's working tree. A previous check varied by one branch with checkout status. The server's transport tests exercise the real router in-process. The executable's configuration and shutdown paths are partly uncovered.

Do not round down a coverage threshold to pass a change. Inspect missing files, toolchain differences and uncovered branches. Raise the recorded floor with verified improvements. Neither workspace filters handwritten source files. The standard llvm-cov report omits separate integration test harnesses, build scripts and generated Protobuf bindings. These are outside the application-source denominator. Check the generator by compiling the schema and testing both wire formats. Reports are written to each workspace's target/coverage.json. The other client workspaces and foreign-language UI code still need independent instrumentation.

A hosted Linux measurement exposed one fewer covered line than the initial local research baseline. A CPU frequency governor reading is optional, particularly on virtual machines. Normalization now has a direct fixture for present, blank and absent values. The research total includes the inline governor unit test because LLVM attributes those lines to the same application file. Do not compare that percentage with a production-only coverage figure.
