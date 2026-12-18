#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
reviewed=${1:-docs/reviewed-advisories.tsv}
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
git ls-files '*Cargo.lock' >"$scratch/locks"
test -s "$scratch/locks"
: >"$scratch/warnings"
options=(--json)
while read -r lock; do
  echo "Scanning $lock"
  cargo audit --file "$lock" "${options[@]}" >"$scratch/audit.json" || {
    cat "$scratch/audit.json" >&2
    exit 1
  }
  if ! jq -e '.vulnerabilities.count == 0 and .vulnerabilities.list == []' "$scratch/audit.json" >/dev/null; then
    cat "$scratch/audit.json" >&2
    exit 1
  fi
  jq -r --arg lock "$lock" '.warnings | .[][] | [$lock,.advisory.id,.kind,.package.name,.package.version] | @tsv' \
    "$scratch/audit.json" >>"$scratch/warnings"
  options=(--json --no-fetch)
done <"$scratch/locks"
LC_ALL=C sort "$scratch/warnings" | tee "$scratch/actual"
diff -u "$reviewed" "$scratch/actual"
