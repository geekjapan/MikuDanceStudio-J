# MMD ワールドの剛体行列と姿勢

Linux x86-64 でコミット `56cc6c796272808e8809561d6136970d29e25cea` の Bullet 2.75 と C++ の `mds_mmd` shim をビルドして実測した。Rust 製の採取ドライバーが `mds_mmd_world_create` で各ワールドを構築し、操作列に従って剛体・ジョイントを登録する。`mds_mmd_world_step(dt, 10, 1/60)` の直後に全登録剛体から `mds_mmd_body_matrix` の16成分を登録順に記録した。姿勢のケースでは `mds_mmd_body_reseat` の直後に `mds_mmd_body_pose` の位置3成分と回転4成分を記録した。ファイルはヘッダーを持たず、各成分の f32 ビットを little-endian で並べている。

| ファイル | 操作 | 収録数 |
|---|---|---:|
| contacts.bin | 球・箱・カプセルの接触、負・ゼロ・クランプされる時間差 | 126ステップ × 3行列 |
| joint-ground.bin | 運動学剛体と動的な箱をばねで結び、床と同時に解く | 90ステップ × 2行列 |
| kinematic-floor.bin | 質量を持つ箱の運動学フラグ、重力、床の切替 | 240ステップ × 1行列 |
| shared-kinematic.bin | 正の逆質量を持つ運動学剛体を2つの島のばね端点として共有し、90ステップ後に動的へ戻す | 180ステップ × 3行列 |
| basis-pose.bin | 対角成分を変えて行列からクォータニオンへの4分岐を通す | 4姿勢 |

## 固定した C++ から比較する

Linux x86-64 のリポジトリ直下で次を実行する。元の C++ を別ディレクトリでコンパイルし、そのライブラリだけを採取ドライバーにリンクする。採取先は一時ディレクトリとし、5ファイルを個別に照合する。

```bash
set -euo pipefail
tmp=$(mktemp -d)
baseline=56cc6c796272808e8809561d6136970d29e25cea
mkdir "$tmp/source"
git archive "$baseline" | tar -x -C "$tmp/source"
(cd "$tmp/source/rust" && CXX=clang++ CARGO_TARGET_DIR="$tmp/target" \
  cargo +1.95.0 build --locked --release -p mds-bullet-sys)
deps="$tmp/target/release/deps"
rlibs=("$deps"/libmds_bullet_sys-*.rlib)
test "${#rlibs[@]}" -eq 1
rustc +1.95.0 --edition=2021 -D warnings -O tools/oracle/mmd_dynamics.rs \
  -L "dependency=$deps" --extern "mds_bullet_sys=${rlibs[0]}" -o "$tmp/capture"
"$tmp/capture" "$tmp/measured"
for file in tests/fixtures/rust/mmd_dynamics/*.bin; do
  cmp "$file" "$tmp/measured/${file##*/}"
done
```

## Rust のワールドを比較する

通常の Cargo テストでは同じ操作列を `MmdWorld` に渡し、各出力を固定ファイルの全 f32 語と照合する。

```bash
(cd rust && CXX=false cargo +1.95.0 test --locked --release -p mds-physics --test mmd_dynamics)
```
