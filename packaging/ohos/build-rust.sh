#!/usr/bin/env bash
set -euo pipefail

# OHOS_NDK_HOME is the OpenHarmony SDK root containing native/, as expected by napi-build-ohos.
: "${OHOS_NDK_HOME:?Set OHOS_NDK_HOME to the OpenHarmony SDK directory containing native/}"
native_dir="$OHOS_NDK_HOME/native"
if [[ ! -x "$native_dir/llvm/bin/clang" ]]; then
  echo "Cannot find SDK clang at $native_dir/llvm/bin/clang" >&2
  exit 1
fi

export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$native_dir/llvm/bin/clang"
export CC_aarch64_unknown_linux_ohos="$native_dir/llvm/bin/clang"
export CXX_aarch64_unknown_linux_ohos="$native_dir/llvm/bin/clang++"
export AR_aarch64_unknown_linux_ohos="$native_dir/llvm/bin/llvm-ar"
export CFLAGS_aarch64_unknown_linux_ohos="--target=aarch64-linux-ohos --sysroot=\"$native_dir/sysroot\""
export CXXFLAGS_aarch64_unknown_linux_ohos="$CFLAGS_aarch64_unknown_linux_ohos"
# Encoded flags preserve SDK paths containing spaces.
ohos_flags=(-C target-feature=+fp16 -C link-arg=--target=aarch64-linux-ohos -C "link-arg=--sysroot=$native_dir/sysroot")
for flag in "${ohos_flags[@]}"; do
  CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:+${CARGO_ENCODED_RUSTFLAGS}$'\x1f'}$flag"
done
export CARGO_ENCODED_RUSTFLAGS
cd "$(dirname "$0")/../.."
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-stable}"
cargo build --locked -p effectcraft-ohos --target aarch64-unknown-linux-ohos --release --lib -j 2 "$@"
