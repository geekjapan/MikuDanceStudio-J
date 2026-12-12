#!/bin/sh
# tools/skin_check/run.sh [out]
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
report() {
  cargo run --quiet --locked --manifest-path "$root/rust/Cargo.toml" \
    -p mds-skin --example skin_check -- "$root/tests/fixtures/rust" \
    "$root/tests/fixtures/rust/skin/cases.txt"
}
if [ -z "${1:-}" ] || [ "$1" = /dev/stdout ]; then
  report
elif [ -e "$1" ] && [ ! -f "$1" ]; then
  report >"$1"
else
  tmp=$(mktemp "$1.XXXXXXXX")
  trap 'rm -f "$tmp"' EXIT
  trap 'exit 1' HUP INT TERM
  report >"$tmp"
  if [ -L "$1" ]; then
    cat "$tmp" >"$1"
  else
    mv "$tmp" "$1"
  fi
fi
