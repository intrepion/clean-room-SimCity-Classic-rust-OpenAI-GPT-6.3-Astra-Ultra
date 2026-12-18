# Ebbstreet

Approved direction · December 2026

*At low tide, you can walk to the bakery. At high tide, the flour arrives by boat.*

This brief accompanies the [research on the original city builder](inspiration.md). This records the approved direction. Timing, tuning and performance assumptions need playtesting. See the README for implementation status.

## 1 · What do players get to design?

**Should players plan a growing estuary city that works at both tides?** I recommend this as the central promise. The tide changes the value of land and the routes people can take. Players can anticipate it, use it and eventually make whole neighborhoods prosper because of it.

Designate land for homes, workshops and markets. Builders choose when and where to move in based on access, jobs, demand, power, nuisance and local services. Connect streets, landing stages and utilities. Set taxes and decide which public services and crossings the city can keep funding. Each cycle, inspect what changed and try another plan.

### A first session on Bellwether Cut

Bakers live across a tidal lane from their ovens. At low tide they walk across. At high tide barges bring flour up the lane, but the next shift cannot get to work. Touching the bakery traces the missing trip back to the crossing. Previewing a change shows both tide states side by side, with the likely effects on access and the operating budget.

| Player's plan | Workers | Flour deliveries | Lasting cost |
| --- | --- | --- | --- |
| Keep the lane and time shifts to low water | One working shift | Channel open | Lower output and fewer jobs |
| Fill in a permanent road | Both shifts can cross | Barges need a detour or another landing | Low initial expense, competition for shore space |
| Add a passenger ferry at high water | Both shifts, up to ferry capacity | Channel open | Recurring wages and possible queues |
| Build a high bridge | Both shifts can cross | Channel open | Expensive approaches consume valuable frontage |

Other solutions should work too, including allowing homes near the ovens. A player who solves the crossing should see market stalls reopen, hear the morning bell and see the new bottleneck as the district grows. This is a design example, not a scripted solution or measured outcome.

A predictable cycle gives players time to plan. It adds a second map state to every important decision. Forecasts and clear explanations of stalled growth have to ship with the first playable scenario.

**First playtest.** Ask players to keep the bakery open without suggesting a crossing. Can they identify the missing trip before the shift starts? Can they predict what filling the channel will do? Test two starting budgets and record which plans survive ten cycles. If the same crossing wins on cost, access and output in both settings, rebalance the choices before adding more industries.

## 2 · How much pressure should the game apply?

**Should the main mode be an open-ended sandbox with optional, timed civic projects?** Yes. Offer seeded maps, an introductory scenario and three authored challenges for the first full release. Aim for 15–30 minutes per challenge, with continued play afterward. Sandbox players can set their own goals and recover from debt. Make storm events forecastable and optional in free play. Never advance a local city while the player is away.

- **Bellwether Cut** teaches the two tides. Keep a bakery supplied and staffed through successive cycles.
- **The Last Landing** asks the player to grow a port while maintaining access to a clinic on every inhabited island.
- **Lantern Fair** tests peak traffic. Move visitors through a crowded waterfront on a fixed operating budget.
- **The Reed Reserve** tests profitable growth around protected wetlands without reclaiming them.

A campaign offers a stronger narrative arc but limits experimentation. The sandbox plus short scenarios costs more balancing work than a single mode. In return, every challenge can also provide a versioned replay for regression testing. Keep separate stress maps so benchmark tuning never dictates the difficulty of play.

## 3 · How should the city feel?

**Should the presentation resemble an animated harbor chart?** Yes. Use a top-down square grid, gently offset roof shapes, ink outlines, blue-green channels, pale sandbars and saffron awnings. At street scale, shutters open, ferry wakes cross the channel and dock lamps light up. Zooming out reveals neighborhood silhouettes, routes and changing shorelines. Compose original ferry calls and a sparse musical theme whose instrumentation changes with the tide. Provide text and visual equivalents for sound cues.

A flat view trades away a rotating skyline for precise placement and a legible shoreline on phones. The long-term art challenge is giving neighborhoods their own silhouettes at multiple scales. Use patterns and symbols alongside color, scalable type, high contrast, reduced motion, remappable controls, keyboard and controller navigation, and an accessible list of places with the same actions as the map.

Keep play focused on a build palette, forecast, budget and a selectable explanation of each problem. Put advanced docking, large tables, trees and profiling in an optional planning workspace and scenario editor. Build original assets and record author, tools, source materials and license for each. Keep the reference research confined to public descriptions of play.

## 4 · What does the simulation need to know?

**Should the engine track groups of people and goods moving between places?** Yes. Start with a finite 128 × 128 map, a 256 × 256 stress case and a single-threaded Rust simulation. Track buildings, household and job counts, shipments, route capacity and queues. Visual walkers and boats illustrate actual flows. Players can inspect the reason a trip failed, but individual residents have no permanent biography. Tracking every resident would support richer personal stories at the cost of more state, pathfinding and replay work.

| Decision | Benefit | Cost and long-term consequence |
| --- | --- | --- |
| Two tide states determined by terrain class and crossings | Forecasts can be exact for a given layout. Both travel networks are testable. | Water will not behave like a fluid. New land types need explicit rules for both states. |
| Start with 10 fixed steps per second at normal speed and 60 seconds per tide cycle | Pause, single step, 1×, 4× and 16× share the same rules. Animation can interpolate independently. | Fast play must process every step. Slow the displayed speed under load. Treat the cadence as a playtest hypothesis and version changes to timing. |
| Integer quantities, explicit rounding and overflow rules, seeded random streams, stable identifiers and tie breaks | A given initial state and ordered command log should agree on native, browser and mobile targets. | More decisions become compatibility commitments. No unordered iteration, wall clock, frame rate or job completion order may decide an outcome. |
| Versioned snapshots plus ordered command records and state hashes | Checkpoint, replay, export, recover and locate the first divergent step. | Maintain save migration fixtures. Record ruleset, seed and content versions. Reject incompatible replays explicitly. Preserve originals on conversion. |
| Undo and redo pending plans, branch from checkpoints for changes to played history | Risk-free planning without erasing progress. | Committed time has consequences. Keep both branches and indicate which is active. |

Keep canonical state hashing separate from storage and RPC serialization. [Protobuf explains why serialized bytes can vary](https://protobuf.dev/programming-guides/serialization-not-canonical/). Exclude camera, UI, wall time, animation and derived caches from authoritative state. Benchmark simple arrays and deterministic graph traversal first. Adopt ECS, parallelism or SIMD only after a measured improvement with identical replay results.

## 5 · Who can share a city?

**Should optional online play focus on two to four planners cooperating in one city?** Yes. Keep the whole single-player game account-free, including save creation, load, import and export. Offer opt-in cloud backups and invitation-only cooperation. Defer public leaderboards and voice chat. This avoids moderation and anti-cheat work during the gameplay study but leaves competitive and voice workloads outside the first release.

- The Rust server validates commands and assigns an authoritative tick and order. Resolve competing purchases visibly in that order and explain rejected actions. Record accepted commands so a replay never depends on network timing. The host controls the simulation speed. Each player can preview plans privately.
- Use Axum, ConnectRPC, Protobuf and SQLite migrations. Start with individual command requests and a resumable server stream. This entails more requests but works with [Connect's browser Fetch transport](https://connectrpc.com/docs/web/streaming/). Isolate generated bindings because [Connect for Rust documents a pre-1.0 API](https://connectrpc.com/docs/rust/getting-started/). The [Rust runtime documents Axum integration](https://docs.rs/connectrpc/latest/connectrpc/). Verify interoperability before relying on it.
- Require authenticated online sessions, role checks, validation, limits and rate controls. Reconnect from a confirmed sequence number or a fresh snapshot. Support explicit local copies when disconnected. If save histories diverge, display both and preserve both until the player chooses. Never merge edits silently.

One shared treasury encourages coordination and creates contention. Test simultaneous edits, duplicate requests, dropped responses, reconnection, interrupted saves and incompatible versions. Use separate tests to find SQLite's concurrency limits.

## 6 · How will the research stay comparable?

**Should all six desktop clients enter the study before the first UI milestone?** Yes. This delays the polished default client, but captures the real cost of the first button, the first form and each later feature. No framework receives a head start with a finished UI to port.

Each independent Cargo workspace owns its lockfile, dependency graph, binary, input, accessibility, visual design and interaction. Share the Rust engine, world renderer, assets, save and network logic, commands, queries, scenarios and behavioral tests. Keep the graphical no-UI client and headless simulation distinct. The graphical baseline renders the same world and accepts replay inputs without pretending to implement widgets.

### The first compatibility test

Render the same animated harbor, present it, resize the window and select the same parcel on all supported desktop platforms. Use a replay for the graphical baseline. Use winit where compatible. Prefer one device and a direct render pass. Try shared textures next, then an explicitly measured copy path if necessary. Account for devices, intermediate textures, CPU rasterization, readbacks and uploads. The world always uses raw wgpu. Never silently replace a framework or hide an unsupported platform.

The published manifests for [iced_wgpu 0.14.0](https://docs.rs/crate/iced_wgpu/0.14.0) and [egui-wgpu 0.38.1](https://docs.rs/crate/egui-wgpu/latest) require different wgpu majors, 27 and 30. [Cargo describes the type boundary](https://doc.rust-lang.org/cargo/reference/resolver.html#version-incompatibility-hazards). [Slint marks its version-specific wgpu features unstable](https://docs.rs/slint/latest/slint/docs/cargo_features/index.html). [GPUI documents macOS-only support for its NativeView API](https://docs.rs/gpui/latest/gpui/struct.NativeView.html). These are reasons to test integration, not evidence of relative performance or an inability to ship a client.

### Implementation sequence

1. **Foundation.** Establish GitHub milestones, linked issues, repository conventions, the glossary, design records and checks. Verify stable or LTS versions against upstream releases before pinning. Record exceptions and commit independent lockfiles. Begin with one failing public behavioral test for the crossing, then implement and refactor before the next behavior.
2. **Playable crossing.** Prove the headless replay, saves and the six desktop presentation paths. Establish the first UI measurements and a playable offline scenario. Test an Astro and Rust/Wasm build and mobile surface integration early. Use WebGPU with a tested [wgpu WebGL2 fallback](https://wgpu.rs/). Swift and Kotlin own lifecycle and accessibility through a documented Rust interface. Test real devices before claiming support.
3. **City and clients.** Expand the economy, sandbox, challenges, editor and accessibility. Advance each UI through the same ten milestones. Verify responsive, offline, repository-relative web deployment, native saves and cross-platform replays. Add cloud saves and cooperative play with failure tests and a local server workload.
4. **Release evidence.** Keep checks and documentation current in each draft PR. Run expensive tests and controlled benchmarks separately from ordinary PR checks. Gate merges on successful checks. Automate Pages deployment from main, retain raw results and publish comparison charts. Supply one local command for the complete supported suite and a separate safe cleanup command.

### What would change the design?

**Simulation.** At 10 steps per second, sustaining 16× needs 160 steps per second, or an average of 6.25 ms per step if a core did nothing else. This is arithmetic, not a benchmark. Test peak traffic and changes of tide on each hardware class. If the engine falls behind, isolate routing, growth and other costs before choosing an optimization. Verify identical replay hashes afterward.

**Desktop.** Does a toolkit reduce the work of adding and maintaining an accessible, editable table enough to justify its build and frame costs? Compare each implementation with its own preceding milestone and with raw wgpu. Record development order and prior learning. Rotate the order in which features are implemented. Report the first workload that shows a repeatable advantage and the costs paid for it, including cases where no clear advantage emerges.

Measure isolated UI work and end-to-end play separately. At each milestone record the revision, scripted interactions, state hashes, visual and accessibility checks, measured effort, build and dependency changes, and runtime distributions. Keep 100, 1,000 and 100,000 record workloads. Balance run order, warm up, use independent repetitions, record hardware and power conditions, and estimate uncertainty from runs. Separate primary release runs, profiling runs and software rendering. Calibrate regression thresholds from repeated baselines. Report missing values as unavailable.
