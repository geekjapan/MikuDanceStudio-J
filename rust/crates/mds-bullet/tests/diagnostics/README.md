# Bullet 診断による出力変化の検査

リポジトリのルートから空の出力先を指定する。Python 3.12、Rust 1.95.0 と Clippy を使う。

```sh
python3 -I -B tools/bullet-replay/solver/check.py --out-dir out/solver-check
```

[再生試験](../../../../../tools/bullet-replay/solver/README.md) の一部として実行する。
`diagnostics/run.stdout` に試験結果、`diagnostics/changes.json` に診断用コピーの差分を残す。
ばねの速度計算と反復ループの設定箇所が各 1 件でない場合は失敗する。
通常のソルバーとホスト別の固定署名は変更しない。

各条件でワールドと観測バッファを新しく作る。診断なし、ばねのみ、ソルバーのみ、両方で球 2 個と床を 1/60 秒ずつ 32 回進める。旧試験に合わせて反復は 7 回に設定する。通常の物理演算の既定値は 10 回。

基準データは `255631187f4217d0483d60e4a7398d0fde8421c3` の `tests/bullet_diagnostics_fixture.cpp` を同梱の Bullet 2.75 と Linux x86_64 の clang++ 18.1.3 でビルドして採取した。旧版の `tests/check_bullet_diagnostics.py` でも 4 条件の標準出力が同じことを確認した。

- `state.txt` は診断なしの標準出力。初期速度、6 軸のモーター値、各フレームの球 A、球 B、床の順で、基底、原点、並進速度、角速度、力、トルクの float32 ビット列を記録した。最初の 6 軸の値は旧試験にある x64 MMD の参照値と一致する。
- `spring.txt` は `OPENMMD_DUMP_SPRING` の各更新から、lin、ang の tv と mf を軸 0 から 5 の順で取り出した motor 行と、vel 行を収める。最初は UID 4321 の単体試験、以降は UID 4322 のシミュレーション。
- `solver.txt` は `OPENMMD_DUMP_RESOLVE` と `OPENMMD_DUMP_SOLVES=32` で記録した joint と contact イベントを発生順に並べた。列は kind、iter、j、id_a、id_b。固定スロットの ID は -1。

Rust 試験は診断項目をメモリに記録する。旧版の環境変数とログファイルの入出力は使わない。無効な診断項目の出力は空であることも検査する。
