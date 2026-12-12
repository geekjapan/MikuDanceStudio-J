# MMD のサブステップ時計の採取

`mmd-step-clock.tsv` は同梱の Bullet 2.75 から採取した。列は渡した dt の float32 ビット、`stepSimulation` の戻り値、内部 tick の呼出し数、呼出し後の `m_localTime` の float32 ビットである。

Linux x64 ではリポジトリの `rust/` から次のコマンドで再採取できる。比較は Rust 試験と固定データだけで実行できる。C++ 参照版で測り直す際は、初回採取に使用したドライバーと C++ 本体を同じコミットから一時ディレクトリに取り出す。ローカルの Git にこのコミットを含む履歴が必要になる。

```sh
set -eu
out=$(mktemp -d)
fixtures="$PWD/crates/mds-bullet-core/tests/fixtures"
baseline=520ee5eeba98284f3ca526ce9e6fbfc7e38914f7
git -C .. archive "$baseline" | tar -x -C "$out"
(
cd "$out/rust"
CXX=clang++ cargo +1.95.0 build --locked --release -p mds-bullet-sys --target-dir "$out/target"
rustc +1.95.0 --edition=2021 --crate-name mds_crtmath --crate-type staticlib -O \
  crates/mds-crtmath/src/lib.rs -o "$out/libcrt.a"
shim=crates/mds-bullet-sys/shim
clang++ -std=c++17 -O2 -fdeclspec -ffp-contract=off -fno-fast-math -DBT_NO_PROFILE=1 \
  -I "$shim/sse_emu" -I ../recipes/bullet275/bullet-src/src -include "$shim/det_math.h" \
  crates/mds-bullet-core/tests/fixtures/mmd-step-clock.cpp \
  "$out"/target/release/build/mds-bullet-sys-*/out/libmds_bullet_sys.a \
  "$out/libcrt.a" -ldl -lpthread -lm -o "$out/capture"
)
"$out/capture" > "$out/native.tsv"
cmp "$out/native.tsv" "$fixtures/mmd-step-clock.tsv"
cargo +1.95.0 test --locked --release -p mds-bullet-core --test mmd_step_clock
```

## ジョイント解除

`mmd-remove-joint.tsv` は `6eee9738fa5bd2d9b98d3a340ef598f484635922` の `ReleasePhysConstraint` と同梱の Bullet 2.75 を Linux x86_64 で実行した記録。各行は削除要求 UID、残数、`stepSimulation` の戻り値、残数分の UID を配列順に並べ、最後に動的剛体 8 個の Y 座標を生成順に float32 の 16 進ビット列で記録した。

衝突を無効にした半径 0.5 の球を高さ 10 に重ねる。運動学的な球 1 個と質量 1 の動的な各球を全軸固定の 6DoF で結ぶ。生成時の UID は順に 7、11、7、19、-1、23、0、11。各行の UID を末尾から探し、最初に一致した制約を外す。重力の Y 成分は -98。各操作後に初回は 0 秒、以降は 1/60 秒を渡し、上限 10、固定刻み 1/60 秒で進める。

`rust/` で `cargo +1.95.0 test --locked -p mds-bullet-core --test mmd_remove_joint` を実行すると、C++ を使わずに比較できる。

## 剛体解除

`mmd-remove-body.tsv` は `b447fc6063c5f52ab89f4c5bc5691721abfa30a4` の `ReleasePhysConstraint` と `ReleasePhysRigid` を同梱の Bullet 2.75 で実行した記録。Linux x86_64 で計測した。列は削除する球の生成番号、追加する球の生成番号、床を除いた残存剛体数、制約数、サブステップ数、残存する球の Y 座標を生成順に並べた float32 の 16 進ビット列。追加しない行では生成番号を -1 とした。

初期状態は床と球 0 から 14。球 0 は運動学的な剛体で、球 13、14 とそれぞれ全軸固定の 6DoF で結ぶ。球 13、14 は削除直前に対応する制約を外す。球同士の衝突は無効にし、床との接触は有効にした。初回は 0 秒を渡し、以後は各行の操作後に 1/60 秒ずつ進めた。 `rust/` で `cargo +1.95.0 test --locked -p mds-bullet-core --test mmd_remove_body` を実行して比較する。
