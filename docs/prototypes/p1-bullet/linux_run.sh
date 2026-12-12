#!/bin/sh
# 実行例  sh docs/prototypes/p1-bullet/linux_run.sh out/p1
set -eu
here=$(CDPATH= cd "$(dirname "$0")" && pwd)
out=${1:-"$PWD"}
# 相対名は呼び出し元から解決する。CDPATH で別の試験結果を上書きしない。
case "$out" in
    /*) ;;
    *) out="$PWD/$out" ;;
esac
target=${CARGO_TARGET_DIR:-"$here/rs/target"}
case "$target" in
    /*) ;;
    *) target="$PWD/$target" ;;
esac
arch=$(uname -m)
# 出力先にある別プロジェクトの Cargo 設定を読み込まない。
cd "$here/rs"
host=$(rustc +1.95.0 -vV | awk '/^host: / {print $2}')
test -n "$host"
for mode in plain det; do
    dest="$out/run-$arch-$mode"
    mkdir -p "$dest"
    set --
    if [ "$mode" = plain ]; then set -- --no-default-features; fi
    cargo +1.95.0 build --locked --offline --quiet --release \
        --target "$host" --target-dir "$target/p1-$mode" "$@"
    (cd "$dest" && "$target/p1-$mode/$host/release/bt-proto")
done
