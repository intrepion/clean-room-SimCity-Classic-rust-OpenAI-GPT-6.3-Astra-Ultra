#!/usr/bin/env bash
# Run from the repository root with a new results directory.
set -euo pipefail
if [[ $# -lt 1 || $# -gt 2 || -z $1 || (${2:-} != "" && $2 != "--replay") ]]; then
  echo 'Usage: bash scripts/measure.sh results/new-session [--replay]' >&2
  exit 2
fi
output=$1
shift
research=(cargo run --release --locked --manifest-path research/Cargo.toml)
"${research[@]}" -- run "$output"
# Rendering is a separate behavioral check, outside the primary timed runs.
if [[ ${1:-} == --replay ]]; then
  for client in raw no-ui egui gpui slint iced; do
    cargo build --locked --release --manifest-path "desktop/$client/Cargo.toml"
  done
fi
status=0
"${research[@]}" --bin desktop -- "$@" --output "$output/desktop.json" || status=$?
"${research[@]}" --bin desktop-report -- "$output/desktop.json" "$output/desktop.html"
exit "$status"
