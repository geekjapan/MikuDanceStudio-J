#!/usr/bin/env bash
# Build the mds-app package for macOS or Linux and write
# <out>/mds-app-<VERSION>-<commit>-<target>.tar.gz (docs/PACKAGING.md).
#
# Usage: package.sh <macos|linux-arm64|linux-amd64> [--native]
#   out: MDS_PACKAGE_OUT, else ${TMPDIR:-/tmp}/mds-package. The vkd3d-shader build is
#   MDS_VKD3D_OUT, else <out>/vkd3d (tools/vkd3d/build.sh runs when it is missing).
set -euo pipefail

IMAGE="rust@sha256:48b7f435b8fc6378ce43b44f15e3a47fd8919b2825f835c39bd4bd3da50af5b8" # rust:1-bookworm
target="${1:-}"
mode="${2:-}"
if [ "$#" -gt 2 ] || { [ -n "$mode" ] && [ "$mode" != --native ]; }; then
  echo "usage: package.sh <macos|linux-arm64|linux-amd64> [--native]" >&2
  exit 2
fi
case "$target" in
  macos) lib=libvkd3d-shader.1.dylib ;;
  linux-arm64|linux-amd64) lib=libvkd3d-shader.so.1 ;;
  *) echo "usage: package.sh <macos|linux-arm64|linux-amd64>" >&2; exit 2 ;;
esac
repo="$(cd "$(dirname "$0")/../.." && pwd)"
tmp="${TMPDIR:-/tmp}"
out="${MDS_PACKAGE_OUT:-${tmp%/}/mds-package}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
export MDS_VKD3D_OUT="${MDS_VKD3D_OUT:-$out/vkd3d}"

# The macOS library and binary target macOS 11, the default of aarch64-apple-darwin; vkd3d's
# configure would otherwise take the SDK's version.
export MACOSX_DEPLOYMENT_TARGET=11.0
[ -f "$MDS_VKD3D_OUT/$target/lib/$lib" ] || "$repo/tools/vkd3d/build.sh" "$target"
if [ "$target" = macos ] && ! otool -l "$MDS_VKD3D_OUT/macos/lib/$lib" | grep 'minos 11\.0' >/dev/null; then
  echo "package.sh: $MDS_VKD3D_OUT/macos/lib/$lib does not target macOS 11; delete it and run again" >&2
  exit 1
fi
for patch in "$repo"/tools/vkd3d/patches/*.patch; do
  cmp "$patch" "$MDS_VKD3D_OUT/$target/share/vkd3d/patches/${patch##*/}"
done
python3 -I "$repo/tools/package/licenses.py" --check

target_dir="$out/target-$target"
case "$target:$mode" in
  macos:*|linux-*:--native)
    (
      cd "$repo/rust"
      case "$target" in
        macos) host=aarch64-apple-darwin ;;
        linux-amd64) host=x86_64-unknown-linux-gnu ;;
        linux-arm64) host=aarch64-unknown-linux-gnu ;;
      esac
      rustc -vV | grep -Fx "host: $host" >/dev/null || {
        echo "package.sh: expected native toolchain $host" >&2; exit 1;
      }
      CARGO_TARGET_DIR="$target_dir" cargo build --release --locked -p mds-app
    ) ;;
  linux-*)
    arch="${target#linux-}"
    toolchain="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$repo/rust/rust-toolchain.toml")"
    mkdir -p "$target_dir" "$out/cargo-$arch"
    # cpal links ALSA and wayland-sys links libwayland-client.
    docker run --rm --platform "linux/$arch" -v "$repo:/src:ro" -v "$target_dir:/target" \
      -v "$out/cargo-$arch:/usr/local/cargo/registry" -e CARGO_TARGET_DIR=/target \
      -e TOOLCHAIN="$toolchain" -e CC=clang -w /src/rust "$IMAGE" bash -euc '
        apt-get update -qq >/dev/null
        apt-get install -y -qq --no-install-recommends clang pkg-config libasound2-dev libudev-dev libwayland-dev >/dev/null 2>&1
        rustup toolchain install "$TOOLCHAIN" --profile minimal >/dev/null 2>&1
        cargo build --release --locked -p mds-app
        echo "built on $(uname -m), $(ldd --version | head -1)"' ;;
esac

python3 -I "$repo/scripts/release.py" --target "$target" \
  --binary "$target_dir/release/mds-app" --runtime-dir "$MDS_VKD3D_OUT/$target/lib" --output "$out"
