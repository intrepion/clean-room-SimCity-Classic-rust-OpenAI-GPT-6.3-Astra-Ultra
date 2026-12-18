# Local cooperative Bellwether Cut

Two clients can share one city through an optional process on `127.0.0.1:8787`. Both can inspect the current state and commission projects. The host controls time. Nothing advances until a command commits. Offline games need no process, credentials or synchronization. The first clients here are curl and the network tests. Desktop, web and mobile menus have no network connection yet.

## Play both roles

Use Bash from the repository root, on a trusted machine with rustup, a C toolchain, OpenSSL, curl and jq. The repository selects Rust 1.100.1. No SQLite service or external protoc is needed. The example runs the release executable in the background and makes a new private directory so previous progress stays intact. Run each block in the same shell with tracing disabled.

```bash
cargo build --locked --release --manifest-path server/Cargo.toml
umask 077
host_key="$(openssl rand -hex 32)"
planner_key="$(openssl rand -hex 32)"
session_dir="$(mktemp -d)"
printf 'Session folder %s\n' "$session_dir"
EBBSTREET_HOST_TOKEN="$host_key" EBBSTREET_PLANNER_TOKEN="$planner_key" \
  EBBSTREET_DB="$session_dir/coop.sqlite3" server/target/release/ebbstreet-server &
server_pid=$!
```

Wait for the listening message. If binding fails, stop here and check which application owns the port. Define a client that supplies the bearer header through standard input. These commands bypass curl's configuration file and proxies.

```bash
harbor_call() {
  printf 'Authorization: Bearer %s\n' "$1" |
    curl -q --noproxy '*' -sS -H @- -H 'Connect-Protocol-Version: 1' \
      -H 'Content-Type: application/json' --data "$3" \
      "http://127.0.0.1:8787/ebbstreet.v1.Harbor/$2" | jq .
}
harbor_call "$host_key" Read '{}'
harbor_call "$planner_key" Submit '{"expectedRevision":"1","requestId":"crossing","project":"ferry"}'
harbor_call "$host_key" Submit '{"expectedRevision":"1","requestId":"old-plan","ticks":6000}'
```

The final call deliberately targets the stale revision. Expect HTTP 409 and `aborted`. Read the new state. Check that revision 2 has the ferry and 54 coins before choosing to run the scenario.

```bash
harbor_call "$host_key" Read '{}'
harbor_call "$host_key" Submit '{"expectedRevision":"2","requestId":"play","ticks":6000}'
harbor_call "$planner_key" Read '{}'
```

Both roles should see revision 3 with 100 loaves, 20 shifts and hash `76fa8d44ed996bd5`. To retain a local copy, extract `saveJson` as an opaque string. Parsing and re-encoding the inner JSON with floating point numbers can change its 64-bit checksum. The following subshell refuses to overwrite an existing file.

```bash
( set -C
  harbor_call "$planner_key" Read '{}' | jq -er '.saveJson // empty' > "$session_dir/export.json"
)
kill -INT "$server_pid"
wait "$server_pid"
unset host_key planner_key
```

Temporary directories can disappear on reboot. Back up the stopped database or export somewhere private before then. For a persistent game, start from the root as below. The default is `saves/coop.sqlite3` relative to the working directory. Set `EBBSTREET_DB` to a dedicated path for another session. Restart with fresh keys to rotate credentials. The same file preserves revision and receipt history.

```bash
umask 077
host_key="$(openssl rand -hex 32)"
planner_key="$(openssl rand -hex 32)"
EBBSTREET_HOST_TOKEN="$host_key" EBBSTREET_PLANNER_TOKEN="$planner_key" \
  server/target/release/ebbstreet-server &
server_pid=$!
```

Use the same `harbor_call` function and stop commands above. Start with Read to check the current revision. Give a planner only their own token. Each token must contain exactly 64 lowercase hex digits and the pair must differ.

## Protocol and reconciliation

[The schema](../server/proto/harbor.proto) defines two [Connect unary RPCs](https://connectrpc.com/docs/protocol/). Use HTTP POST on `/ebbstreet.v1.Harbor/Read` or `/ebbstreet.v1.Harbor/Submit` with `Connect-Protocol-Version: 1`, `Authorization: Bearer <token>` and exactly `application/json` or `application/proto` as the content type. Use uncompressed requests. JSON represents 64-bit numbers as decimal strings and may omit zero values. Binary clients can use the generated messages in `ebbstreet_server::ebbstreet::v1`.

| Operation | Rules |
| --- | --- |
| Read | Send an empty message. The server returns the latest committed snapshot, including a versioned engine save and deterministic hash. |
| Submit | Include the observed `expectedRevision` and a fresh `requestId` with 1–64 ASCII letters, digits, underscores or hyphens. Supply one project or a tick count. |
| Projects | Both roles can choose `lane`, `ferry`, `causeway`, `bridge` or `homes`. The engine checks funds and existing buildings. |
| Time | Only the host can advance 1–6,000 ticks per request, within the engine's 100,000,000 tick limit. |

The server owns the simulation, seeded with 42 at revision 1. Clients send intentions and never upload saves. Each accepted action increments the revision once. The [SQLite migration](../server/migrations/001.sql) initializes an empty file and marks it with an application ID and schema version. A write begins an [immediate transaction](https://www.sqlite.org/lang_transaction.html) before reading the snapshot. The engine validates the save through replay, checks the proposed action and computes the next state. Snapshot and receipt commit together. Conflicting requests at the same revision have a single winner. The simulation depends on the committed actions in revision order. Network timing never determines ticks.

- After a lost response, resend the **same** role, ID, revision and action. A matching committed receipt returns the original `appliedRevision` and the current snapshot. A different payload under that ID returns `already_exists`.
- On `aborted`, issue Read, compare the changes, then explicitly discard or revise the plan. Use a new ID and the newly observed revision only after review. Keep divergent offline saves separate. Reconnecting never replaces them.
- A forbidden time request returns `permission_denied`. An invalid input returns `invalid_argument`. An unaffordable or redundant project returns `failed_precondition`. These leave the city unchanged. On HTTP 429, stop polling and wait up to a minute before retrying.
- Without a response the commit is uncertain. A disconnect can occur while the blocking transaction finishes. Keep pending commands until reconciled. After restoring an older backup, treat it as a separate session and retire any pending requests from the previous history.

## Boundaries and costs

This is a local experiment on a trusted host. It has no TLS, Internet deployment, accounts, per-user revocation, encrypted storage, browser CORS policy for external origins, cloud synchronization or voice channel. Do not proxy or forward this port. [OWASP's transport and credential guidance](https://cheatsheetseries.owasp.org/cheatsheets/REST_Security_Cheat_Sheet.html) applies before any remote deployment. Local users with access to server memory, process environment or database files are inside the trust boundary. State hashes detect divergence and provide no authentication.

The Axum gate checks both tokens using constant-time equality for equal-length inputs. Each fixed 60-second window allows 60 requests separately for host, planner and all unknown credentials combined. Only three counters are allocated. Each body is limited to 4,096 bytes and three seconds. These are application limits and do not defend against connection floods. The server keeps no tokens in SQLite. It retains submitted action IDs and actions, so avoid private data in IDs.

A single SQLite connection and blocking work queue favor transactional simplicity. Replay on each request, full-state responses and persistent receipts grow in cost with play. No concurrency capacity, latency, bandwidth or coverage percentage has been measured. Validate these before increasing scope. The test suite exercises failure and retry over real loopback TCP. It does not test production deployment or simulated packet loss.

## Reproduce and audit

```bash
cd server
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo tree --locked
cargo metadata --locked --format-version 1 | jq -r '.packages[] | [.name, .version, .license] | @tsv'
```

The independent [manifest](../server/Cargo.toml) and [lockfile](../server/Cargo.lock) pin the build. Direct dependency versions checked against the [crates.io index](https://index.crates.io/) on 2026-12-18 are below. License identifiers come from Cargo metadata. The [Rust Connect implementation](https://connectrpc.com/docs/rust/getting-started/) is pre-1.0. Upgrade its runtime and generator together, verify generated trait compatibility and rerun both wire formats. The build compiles the project schema with [protox](https://docs.rs/protox/latest/protox/) into Cargo's output directory. Generated Rust stays out of source counts.

| Packages | License |
| --- | --- |
| Axum 0.8.9, Tokio 1.54.2, rusqlite 0.44.0, libsqlite3-sys 0.41.0 | MIT |
| connectrpc and connectrpc-build 0.10.0, buffa 0.9.2 | Apache-2.0 |
| serde 1.0.230, serde_json 1.0.157, protox 0.10.0, reqwest 0.13.5 and tempfile 3.27.0 for tests | MIT OR Apache-2.0 |
| subtle 2.6.1 | BSD-3-Clause |
| Bundled [SQLite 3.55.0](https://sqlite.org/changes.html) | [Public domain](https://sqlite.org/copyright.html) |

The hosted Linux workflow builds and checks this workspace independently. The example and network tests were exercised on Linux ARM64. Other server hosts remain unverified.
