#!/usr/bin/env bash
set -euo pipefail
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to an installed Android NDK}"
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
ndk_bin="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk_bin/aarch64-linux-android26-clang"
rustup target add aarch64-linux-android
cargo build --manifest-path "$root/Cargo.toml" -p surface-input --target aarch64-linux-android --release
mkdir -p "$root/android/app/src/main/jniLibs/arm64-v8a"
cp "$root/target/aarch64-linux-android/release/libsurface_input.so" "$root/android/app/src/main/jniLibs/arm64-v8a/"
