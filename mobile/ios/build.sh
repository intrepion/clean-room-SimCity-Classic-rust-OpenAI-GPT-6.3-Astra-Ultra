#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sdk="${1:-iphonesimulator}"
case "$sdk" in
  iphonesimulator) triple=aarch64-apple-ios-sim ;;
  iphoneos) triple=aarch64-apple-ios ;;
  *) echo "Usage: bash mobile/ios/build.sh [iphonesimulator|iphoneos]" >&2; exit 2 ;;
esac
xcodebuild -version
xcodebuild -version | grep -qx 'Build version 27C47'
rustup target add "$triple"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
cargo build --release --locked --manifest-path ../bridge/Cargo.toml \
  --target-dir ../bridge/target --target "$triple"
xcodebuild -project Ebbstreet.xcodeproj -target Ebbstreet -configuration Release \
  -sdk "$sdk" -arch arm64 CODE_SIGNING_ALLOWED=NO \
  SYMROOT="$PWD/target/products" OBJROOT="$PWD/target/intermediates" build
test -x "target/products/Release-$sdk/Ebbstreet.app/Ebbstreet"
