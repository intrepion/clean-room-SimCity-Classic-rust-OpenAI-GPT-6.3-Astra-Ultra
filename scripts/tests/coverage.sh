#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
approve() {
  jq -ne --argjson lines "$2" --argjson branches "$3" \
    '{data:[{totals:{lines:$lines,branches:$branches}}]}' |
    jq -e --arg workspace "$1" -f scripts/coverage.jq >/dev/null
}
approve research '{"count":675,"covered":618}' '{"count":137,"covered":106}'
reject() {
  if approve "$@"; then
    echo "Accepted a regression for $1" >&2
    exit 1
  fi
}
reject research '{"count":675,"covered":618}' '{"count":137,"covered":105}'
approve server '{"count":327,"covered":297}' '{"count":62,"covered":53}'
reject unknown '{"count":10,"covered":10}' '{"count":10,"covered":10}'
reject server '{"count":327,"covered":296}' '{"count":62,"covered":62}'
reject server '{"count":327,"covered":327}' '{"count":62,"covered":52}'
reject research '{"count":675,"covered":617}' '{"count":137,"covered":137}'
reject research '{"count":675,"covered":675}' '{"count":0,"covered":0}'
approve research '{"count":1000,"covered":916}' '{"count":1000,"covered":774}'
# Missing files must not inflate a workspace's percentage.
test_report='{"data":[{"files":[{"filename":"/job/server/src/lib.rs"}]}]}'
if jq -e --arg source 'server/src/store.rs' -f scripts/coverage-files.jq \
  <<< "$test_report" >/dev/null; then
  echo 'Missing source was accepted' >&2
  exit 1
fi
jq -e --arg source 'server/src/lib.rs' -f scripts/coverage-files.jq \
  <<< "$test_report" >/dev/null
