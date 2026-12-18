#!/usr/bin/env bash
# Branch counters currently require an instrumented nightly test build.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo +nightly-2026-12-18 llvm-cov --workspace --locked --branch --json --summary-only --output-path target/coverage.json
jq '.data[0].files[] | {filename, lines: .summary.lines, branches: .summary.branches}' target/coverage.json
jq -e '
  .data[0].files as $files |
  (["engine","storage","headless"] | all(. as $component |
    any($files[]; .filename | contains("/crates/" + $component + "/src/")))) and
  all($files[]; .summary as $s |
    $s.lines.count > 0 and $s.lines.covered == $s.lines.count and
    $s.branches.covered == $s.branches.count)
' target/coverage.json
