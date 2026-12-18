#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
output="$scratch/test session"
bash scripts/measure.sh "$output"
for file in results.json summary.json report.html desktop.json desktop.html; do
  test -s "$output/$file"
done
jq -e '.scenario.state_hash == "76fa8d44ed996bd5" and (.series | length) == 3' "$output/results.json"
jq -e '(.clients | length) == 6 and all(.clients[]; .graph.dependencies > 0)' "$output/desktop.json"
if bash scripts/measure.sh "$output"; then
  echo "Retained session was reused" >&2
  exit 1
fi
test -s "$output/desktop.html"
