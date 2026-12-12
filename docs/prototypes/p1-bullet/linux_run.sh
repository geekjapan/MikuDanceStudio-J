#!/bin/sh
# 実行例  sh docs/prototypes/p1-bullet/linux_run.sh out/p1
set -eu
here=$(CDPATH= cd "$(dirname "$0")" && pwd)
out=${1:-"$PWD"}
arch=$(uname -m)
for mode in plain det; do
    dest="$out/run-$arch-$mode"
    mkdir -p "$dest"
    set --
    if [ "$mode" = plain ]; then set -- --no-default-features; fi
    (
        cd "$dest"
        cargo +1.95.0 run --locked --offline --quiet --release \
            --manifest-path "$here/rs/Cargo.toml" "$@"
    )
done
