# Growing a city

Try a new map with seed 42. Put a power station at (55, 59), draw a road east from (55, 60) through (65, 60), then zone homes at (55, 61). After one month the first 20 residents move in. Add shops and industry along the street. Inspect the plots to see what they need. Cut the road in the middle and watch the far end lose power. Reconnect it to bring people back.

The starter is also seed 42. Its [building plan](../crates/engine/src/sandbox/settlement.rs) spends the regular starting budget, then runs three months. Try extending the street at (65, 64) across the river with three bridge tiles and a road on the east bank. Continue as long as you like within the save limits. The bakery challenge keeps its own rules and saves.

## Building

Each seed creates a 128 × 128 map with a river that widens downstream. Coordinates run from 0 to 127, east and south from the top left. Start with 5,000 coins and an 8% tax. Construction charges immediately. Clear an occupied site before replacing it. Clearing is free, pays no refund and restores water under bridges.

| Tool | Coins per tile | Effect |
| --- | ---: | --- |
| Road | 5 | Connects land by street |
| Bridge | 40 | Extends the street across one water tile |
| Power | 250 | Feeds all streets connected to an adjacent road or bridge |
| Homes | 20 | 20 residents per developed level |
| Shops | 25 | 10 jobs per developed level |
| Industry | 30 | 20 jobs per developed level |
| Park | 15 | Shields adjacent homes from industrial noise |

A connection requires a shared edge. Power flows along connected streets. Zones need direct frontage on a powered street. Housing next to industry tops out at one level unless it also borders a park. Construction requires sufficient funds. If the city goes into debt, clearing and tax adjustments remain available. A town without productive land can run out of recovery options.

## Monthly decisions

Ten fixed ticks make one second at normal speed. Every 50 ticks, demand and existing development determine the next month.

1. Housing demand compares 60 plus twice the number of jobs with residents. Shop demand compares residents with three times shop jobs. Industrial demand compares residents with twice industrial jobs. Each gauge shows the first quantity minus the second, multiplied by 100 and divided by the larger quantity or one if both are zero. Round toward zero. Each tax point above 8 subtracts ten demand points, with a floor of −100.
2. A disconnected zone or one taxed at 18% or more loses one developed level. Homes exposed to industry without a park lose a level down to one. Other eligible zones with positive demand may grow one level, up to three.
3. Each month can add six housing levels, three shop levels and three industrial levels. Each full thousand residents at the beginning of the month adds two, one and one respectively. Lower levels get priority. The seed and site index break ties deterministically.
4. Collect the tax percentage of residents plus twice the number of jobs, rounded down. Pay four coins per station, one per park and one per four road or bridge tiles rounded up across the map. The displayed balance is the last month's income minus this upkeep.

Demand uses citywide totals. This first sandbox does not model individual commutes, traffic, grid capacity, tidal closures or public service districts. The [planning engine](../crates/engine/src/sandbox.rs) accepts explicit ticks only.

## Saves and verification

The [sandbox v1 JSON log](../crates/engine/src/sandbox/replay.rs) contains `sandbox` and `rules` (both 1), `seed` (unsigned 32-bit), `tick`, ordered `orders` and `hash` (unsigned 64-bit). Keep the original JSON bytes intact when passing through JavaScript. Ordinary JavaScript numbers can lose hash precision. An order has the form `[tick, {"Place":[x,y,"Homes"]}]` or `[tick, {"Tax":8}]`. Clearing uses `"Empty"`. Replay advances to each tick before executing the order. Same-tick edits retain their original sequence. Rejected actions never enter the log.

The loader accepts up to 4 MiB, 65,536 successful orders and 100,000,000 ticks. It checks versions and order bounds, reapplies commands and verifies the final state. The FNV-1a fingerprint covers rules, seed, tick, money, balance and tax as little-endian 64-bit integers followed by each row-major tile's kind byte and level byte. Access and power are derived. The fingerprint detects divergence and does not establish authenticity. The starter produces `3ecd6df0444a5b86` at tick 150 and `944edcbbf16605ba` one month later.

Run the public behavior checks and a large import diagnostic from the repository root.

```sh
cargo test --locked -p ebbstreet-engine --test sandbox --test settlement
cargo test --locked --release -p ebbstreet-engine --test sandbox a_full_history -- --nocapture
```

**Import diagnostic, 18 December 2026.** The full-history case alternates park construction and clearing at tick 500,000, then finishes at 500,050. It loads 2,129,807 bytes and checks fingerprint `1d936642b323acd4`. On Linux 7.3.0-11-1-ARCH aarch64, Apple M1 Pro, Rust 1.100.1 release, a local timing probe recorded these in-memory load durations.

| Development version | Three successive loads in one process, ns |
| --- | --- |
| Recompute connectivity after each edit | 1,147,483,901 · 1,126,366,085 · 1,107,560,325 |
| Recompute before settlement and final observation | 6,069,769 · 5,957,736 · 5,924,101 |

These exploratory observations motivated batching repeated edits during replay. Live edits still refresh connectivity immediately. The test command runs the current loader only. Without intervening commands, once levels stop changing, later months repeat the same balance exactly. Large logs spread across many months may still be expensive. Browser timings, file I/O, tail latency and worst-case costs remain unmeasured.
