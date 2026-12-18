#!/usr/bin/env bash
# Use a local fake to exercise the advisory policy independently of network state.
set -euo pipefail
cd "$(dirname "$0")/../.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cat > "$scratch/cargo" <<'FAKE'
#!/usr/bin/env bash
echo "$*" >>"$COLLECTED"
printf '%s\n' '{"vulnerabilities":{"count":0,"list":[]},"warnings":{}}'
FAKE
chmod +x "$scratch/cargo"
export PATH="$scratch:$PATH" COLLECTED="$scratch/scans"
: >"$scratch/none"
bash scripts/audit.sh "$scratch/none"
while read -r lock; do
  grep -qF -- "--file $lock " "$COLLECTED"
done < <(git ls-files '*Cargo.lock')
cat > "$scratch/cargo" <<'FAKE'
#!/usr/bin/env bash
printf '%s\n' '{"vulnerabilities":{"count":0,"list":[]},"warnings":{"unsound":[{"kind":"unsound","advisory":{"id":"RUSTSEC-test"},"package":{"name":"test","version":"1.0"}}]}}'
FAKE
if bash scripts/audit.sh "$scratch/none" > "$scratch/review"; then
  echo "An unreviewed warning passed" >&2
  exit 1
fi
grep -q RUSTSEC-test "$scratch/review"
cat > "$scratch/cargo" <<'FAKE'
#!/usr/bin/env bash
printf '%s\n' '{"vulnerabilities":{"count":1,"list":[{"advisory":{"id":"RUSTSEC-vulnerability"}}]},"warnings":{}}'
FAKE
if bash scripts/audit.sh "$scratch/none" > "$scratch/review" 2>&1; then
  echo "A vulnerability passed" >&2
  exit 1
fi
grep -q RUSTSEC-vulnerability "$scratch/review"
