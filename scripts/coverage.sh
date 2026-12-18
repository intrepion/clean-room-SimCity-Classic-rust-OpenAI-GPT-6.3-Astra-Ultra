#!/usr/bin/env bash
# Branch counters currently require an instrumented nightly test build.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# -gt 0 ]]; then
  case "$1" in
    research|server) workspace=$1 ;;
    *) echo 'Usage: bash scripts/coverage.sh [research|server]' >&2; exit 2 ;;
  esac
  report="$workspace/target/coverage.json"
  (cd "$workspace" && cargo +nightly-2026-12-18 llvm-cov --workspace --locked --branch \
    --json --summary-only --output-path target/coverage.json)
  git ls-files "$workspace/src/*.rs" >"$workspace/target/measured-files"
  test -s "$workspace/target/measured-files"
  while IFS= read -r source; do
    jq -e --arg source "$source" -f scripts/coverage-files.jq "$report" >/dev/null || {
      echo "Missing coverage for $source" >&2
      exit 1
    }
  done <"$workspace/target/measured-files"
  jq '.data[0].totals | {lines, branches}' "$report"
  jq -e --arg workspace "$workspace" -f scripts/coverage.jq "$report"
  exit
fi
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
