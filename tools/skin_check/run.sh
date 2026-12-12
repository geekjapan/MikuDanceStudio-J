#!/bin/sh
# tools/skin_check/run.sh [out]
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
exec cargo run --quiet --locked --manifest-path "$root/rust/Cargo.toml" \
    -p mds-skin --example skin_check -- "$root/tests/fixtures/rust" \
    "$root/tests/fixtures/rust/skin/cases.txt" >"${1:-/dev/stdout}"
