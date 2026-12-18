# Bellwether Cut · First release-build observations

[Raw headless samples](../web/public/research/98052cb/results.json) · [Statistics](../web/public/research/98052cb/summary.json) · [Desktop survey](../web/public/research/98052cb/desktop.json)

On 18 December 2026 a clean [revision 98052cb](https://github.com/intrepion/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/commit/98052cb83d4b589d758cd505efbf3994745c7a14fd0b0a68d1ad6d9ccbc48a02) produced this sample on an Apple M1 Pro with Linux ARM64, performance governor and Rust 1.100.1. Hardware was shared with normal desktop activity. Core affinity and temperature were uncontrolled. GPU diagnostics identified the integrated adapter and Mesa OpenGL 4.6, driver 26.3.0-devel at 2ca4e495d9. The experiment uses uninstrumented Cargo release builds with no custom Rust flags.

```bash
WGPU_BACKEND=gl bash scripts/measure.sh results/first-release-98052cb --replay
```

## What was timed

Each sample is one batch average. Each workload used 21 process launches, three warm-up batches per process and 128 operations per batch. The intervals estimate the median of those averages under independent sampling. A shared machine can violate this assumption. See the [protocol](benchmarks.md).

| Operation | Median | 97.34% interval |
| --- | ---: | ---: |
| Advance 6,000 ticks | 13.470 µs | 13.382–13.530 µs |
| Encode one completed city | 0.292 µs | 0.291–0.294 µs |
| Decode, validate and replay | 4.783 µs | 4.736–4.858 µs |

The scenario has a single crossing, aggregate workers and 20 shift settlements. The 211-byte save fits in memory. Do not extrapolate these timings to a street network, a filesystem, a GPU or a player-visible response. The independent processes check the full ferry hash `76fa8d44ed996bd5`. The sample does not establish a performance regression threshold.

## What was counted

Each graphical release executable opened the harbor, built a ferry and reached `33672fc7f241de1d` after two ticks. These observations cover only the first set of controls. The [desktop methodology](desktop-study.md) explains which source files and dependencies count. Executable sizes are the observed release files without a separate strip pass.

| Client | Dependencies | Executable bytes | Client Rust lines |
| --- | ---: | ---: | ---: |
| Raw wgpu | 137 | 12,041,104 | 556 |
| GPUI | 487 | 41,776,912 | 406 |
| egui | 203 | 17,715,680 | 725 |
| Slint | 445 | 34,488,144 | 384 |
| Iced | 240 | 25,552,688 | 535 |
| No UI | 136 | 11,784,672 | 10 |

The raw client and graphical baseline differ by only one reachable dependency. They share window and renderer support. The egui client includes a custom drawing adapter. Some Slint UI code is markup. These counts describe those implementation choices. They cannot establish relative productivity or runtime speed. Further evaluation needs equivalent forms, tables, accessibility, editing, build measurements and frame distributions.

Open the [desktop](../web/public/research/98052cb/desktop.html) and [headless](../web/public/research/98052cb/report.html) HTML files locally or through the game's field guide. The original JSON and the generated HTML are retained together. The web build includes these reviewed files in its offline cache. Varying the benchmark inputs requires a new capture directory.
