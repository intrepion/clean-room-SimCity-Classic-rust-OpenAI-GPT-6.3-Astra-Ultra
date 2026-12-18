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
