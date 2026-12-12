# WAV・VSQ・PMM 0001・スキニングの出力照合

現在の検証ツールは Rust で動作する。通常の検証では Git 管理下の期待値を保持し、別の出力先と比較する。
リポジトリ直下で Rust 1.95.0 を使い、次の手順で4種類すべてを照合できる。

```sh
set -eu
work=$(mktemp -d)
fixtures=tests/fixtures/rust
tools/wave_check/run.sh "$fixtures/wav-does-not-exist" >/dev/null 2>&1 && exit 1
tools/wave_check/run.sh "$fixtures/media/wav" > "$work/wave.txt"
cmp "$fixtures/media/wave-dump.txt" "$work/wave.txt"
tools/vsq_check/run.sh
tools/pmm1_check/run.sh "$work/pmm1"
diff -ru "$fixtures/pmm1/expected" "$work/pmm1"
tools/skin_check/run.sh "$work/skin.dump"
cmp "$fixtures/skin/skin.dump" "$work/skin.dump"
```

## 旧 C++ 実装での独立した再採取

旧実装のコミットを別の作業ディレクトリに展開する。現在の検証ツールや保存済みの期待値は変更しない。
AddressSanitizer 付きの Clang、CMake、Rust、Python 3 が必要。PMM 0001 の旧ツールは `9ef4817` のポータブル版も参照する。
浅いクローンでは対象の履歴を先に取得する。

```sh
set -eu
work=$(mktemp -d)
git worktree add --detach "$work/cpp" 56cc6c796272808e8809561d6136970d29e25cea
(
    cd "$work/cpp"
    export TMPDIR="$work"
    ASAN_OPTIONS=detect_leaks=0 tools/wave_check/run.sh tests/fixtures/rust/media/wav > "$work/wave.txt"
    tools/vsq_check/run.sh
    tools/pmm1_check/run.sh "$work/pmm1"
    tools/skin_check/run.sh "$work/skin.dump"
)
cmp tests/fixtures/rust/media/wave-dump.txt "$work/wave.txt"
diff -ru tests/fixtures/rust/pmm1/expected "$work/pmm1"
cmp tests/fixtures/rust/skin/skin.dump "$work/skin.dump"
git worktree remove "$work/cpp"
```

Linux では旧 WAV ツールのテスト用 DirectSound バッファが終了時に残るため、その呼び出しだけリーク検査を無効にする。
VSQ は旧ツール自体が `expected/` と出力を照合する。PMM の親なしカメラと疎なフレームの例は
当時のポータブル版で正しく扱えないため、`mds-formats` の `pmm1` テストでも個別に検証する。
