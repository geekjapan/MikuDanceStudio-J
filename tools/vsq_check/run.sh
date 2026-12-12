#!/bin/sh
# VSQ の入力と既存の基準ファイルを照合する。
# Usage: tools/vsq_check/run.sh [--update]
#   Without --update the dumps are compared with the committed ones in
#   tests/fixtures/rust/vsq/expected and any difference fails. With --update
#   they are rewritten.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
fix=$root/tests/fixtures/rust/vsq
out=$(mktemp -d "${TMPDIR:-/tmp}/vsq_check.XXXXXXXX")
trap 'rm -rf "$out"' EXIT
trap 'exit 1' HUP INT TERM
mkdir -p "$out/work" "$out/got"

target=${CARGO_TARGET_DIR:-"$root/rust/target"}
cargo build --quiet --locked --manifest-path "$root/rust/Cargo.toml" \
  --target-dir "$target" -p mds-vsq --example vsq_check

# cases.tsv: <file> <model>, written by the fixture generator.
while read -r file model; do
  case $file in ''|'#'*) continue ;; esac
  stem=${file%.vsq}
  cp "$fix/$file" "$out/work/$file"
  for lang in jp en; do
    "$target/debug/examples/vsq_check" "$out/work/$file" "$model" "$lang" \
      "$out/got/$stem@$model.$lang"
  done
  # The .txt does not depend on the language; keep one.
  cmp "$out/got/$stem@$model.jp.txt" "$out/got/$stem@$model.en.txt"
  mv "$out/got/$stem@$model.jp.txt" "$out/got/$stem@$model.txt"
  rm "$out/got/$stem@$model.en.txt"
done < "$fix/cases.tsv"

if [ "${1:-}" = "--update" ]; then
  rm -rf "$fix/expected"
  mkdir "$fix/expected"
  cp "$out/got/"* "$fix/expected/"
  echo "updated $(ls "$fix/expected" | wc -l | tr -d ' ') files in tests/fixtures/rust/vsq/expected"
else
  diff -r "$fix/expected" "$out/got"
  echo "vsq_check: $(ls "$out/got" | wc -l | tr -d ' ') files match tests/fixtures/rust/vsq/expected"
fi
