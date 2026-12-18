#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p target
swiftc -swift-version 6 -parse-as-library -warnings-as-errors Tests/Project.swift -o target/project
target/project
swiftc -frontend -parse Sources/*.swift
swiftc -swift-version 6 -parse-as-library -warnings-as-errors \
  Tests/Files.swift Sources/Checkpoints.swift -o target/files
target/files
cargo build --locked --manifest-path ../bridge/Cargo.toml --target-dir target/bridge
flags=()
if [[ "$(uname -s)" == Darwin ]]; then
  flags=(-framework Metal -framework QuartzCore -framework CoreGraphics -framework CoreFoundation \
    -framework Foundation -liconv -lobjc -target arm64-apple-macosx14.0)
else
  flags=(-ldl -lpthread -lm)
fi
swiftc -swift-version 6 -parse-as-library -warnings-as-errors \
  Tests/Game.swift Sources/Harbor.swift Sources/Checkpoints.swift \
  -import-objc-header ../bridge/ebbstreet.h target/bridge/debug/libebbstreet_mobile.a \
  "${flags[@]}" -o target/game
target/game
