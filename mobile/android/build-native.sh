#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
ndk="${ANDROID_NDK_HOME:-${ANDROID_HOME:?Set ANDROID_HOME}/ndk/30.0.16248370}"
case "$(uname -sm)" in
    "Linux x86_64") host=linux-x86_64 ;;
    "Darwin "*) host=darwin-x86_64 ;;
    *) echo 'Use x86-64 Linux or macOS for the Android NDK build.' >&2; exit 1 ;;
esac
grep -qE '^Pkg.Revision *= *30\.0\.16248370$' "$ndk/source.properties" ||
    { echo 'Install Android NDK 30.0.16248370.' >&2; exit 1; }
bin="$ndk/toolchains/llvm/prebuilt/$host/bin"
rustup target add aarch64-linux-android x86_64-linux-android
for target in aarch64-linux-android x86_64-linux-android; do
    arch=${target//-/_}
    upper=$(printf %s "$arch" | tr '[:lower:]' '[:upper:]')
    cc="$bin/${target}29-clang"
    env "CARGO_TARGET_${upper}_LINKER=$cc" "CC_$arch=$cc" "AR_$arch=$bin/llvm-ar" \
        cargo build --release --locked --manifest-path ../bridge/Cargo.toml \
            --target "$target" --target-dir ../bridge/target
    abi=x86_64
    if [[ "$target" == aarch64-linux-android ]]; then abi=arm64-v8a; fi
    mkdir -p "src/main/jniLibs/$abi"
    cp "../bridge/target/$target/release/libebbstreet_mobile.so" "src/main/jniLibs/$abi/"
done
