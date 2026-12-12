#!/bin/sh
# tools/keypool_check/run.sh [depth] [--dump FILE]
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
exec cargo run --quiet --locked --release --manifest-path "$root/rust/Cargo.toml" \
  -p mds-edit --example keypool_check -- "$@"
