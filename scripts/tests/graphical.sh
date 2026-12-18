#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
bash scripts/measure.sh "$scratch/results" --replay
jq -e 'all(.clients[]; .replay.status == "match")' "$scratch/results/desktop.json"
test -s "$scratch/results/desktop.html"
