#!/bin/sh
# tools/pmm1_check/run.sh [out-dir]
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
fixtures=$root/tests/fixtures/rust/pmm1
out=${1:-"$fixtures/expected"}
mkdir -p "$out"
tmp=$(mktemp -d "$out/.pmm1.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
for scene in v1_rig v1_scene v1_multi; do
  cargo run --quiet --locked --manifest-path "$root/rust/Cargo.toml" \
    -p mds-formats --example pmm1_dump -- "$fixtures" "$scene.pmm" >"$tmp/$scene.dump"
done
for scene in v1_rig v1_scene v1_multi; do
  if [ -e "$out/$scene.dump" ] && [ ! -f "$out/$scene.dump" ]; then
    echo "not a regular file: $out/$scene.dump" >&2
    exit 1
  fi
done
for scene in v1_rig v1_scene v1_multi; do
  if [ -L "$out/$scene.dump" ]; then
    cat "$tmp/$scene.dump" >"$out/$scene.dump"
  else
    mv "$tmp/$scene.dump" "$out/$scene.dump"
  fi
  echo "$scene.dump $(shasum -a 256 "$out/$scene.dump" | cut -d' ' -f1)"
done
