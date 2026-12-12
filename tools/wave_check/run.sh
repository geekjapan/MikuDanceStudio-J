#!/bin/sh
# tools/wave_check/run.sh <wav-dir>
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
exec cargo run --quiet --locked --manifest-path "$root/rust/Cargo.toml" \
    -p mds-media --example wave_check -- "$@"
