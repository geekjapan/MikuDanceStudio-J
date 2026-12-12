# P1 の振り子を Rust で再生する

キネマティック剛体から 8 個のカプセルをばね付きのジョイントで吊り下げる試験。
各フレームの変換と速度のハッシュを `trace.txt` に出力し、最後のハッシュと先端の Y 座標を標準出力に表示する。

## 実行

Rust 1.95.0 とリンカーを使う。以下はリポジトリのルートから実行する。C++ や追加のライブラリは不要。

```sh
rustup toolchain install 1.95.0 --profile minimal
cargo +1.95.0 test --release --locked --offline --manifest-path docs/prototypes/p1-bullet/rs/Cargo.toml
cargo +1.95.0 test --release --locked --offline --manifest-path docs/prototypes/p1-bullet/rs/Cargo.toml --no-default-features
sh docs/prototypes/p1-bullet/linux_run.sh out/p1
```

シェルスクリプトは `out/p1/run-<arch>-plain` と `out/p1/run-<arch>-det` にそれぞれ 600 フレーム分の記録を作る。
個別に実行するときは次のようにフレーム数を渡す。現在のディレクトリの `trace.txt` を上書きする。

```sh
cargo +1.95.0 run --release --locked --offline --manifest-path docs/prototypes/p1-bullet/rs/Cargo.toml -- 1200
```

- 既定の `det-math` は旧版の `det_math.h` と同じく、三角関数とべき乗を倍精度で評価してから単精度に丸める。
- `--no-default-features` は各環境の単精度関数を使う。関数の結果は OS や CPU によって異なることがある。
- この試作の旧ビルドは `USE_SIMD` を定義せず、拘束の行の内積を X、Y、Z の順に計算した。
  Rust では製品の物理計算の各モジュールを読み込み、`GroupSolver::setup` に `SolverMode::Scalar` を渡す。
  製品の `chain8_bench` は従来どおり SIMD の順で計算し、600 フレーム後のハッシュは `69c5ce49dd0962b5`。

## 参照データ

[旧実装](https://github.com/geekjapan/MikuDanceStudio-J/tree/054f726de0f7c9dc3ca7098c57c9ad9f25b289a8/docs/prototypes/p1-bullet) を
Linux x64 と Clang 18 で再計測した。旧 `build_bullet.sh` と同じ入力とコンパイルオプションを使用し、
コンパイラの同時実行数を 2 に制限した。`rs/tests/fixtures/` の 2 本は各 1,200 フレーム分の旧版の出力。
0、1、30、31、60、600、1,200 フレームで標準出力と全フレームのデータが一致した。

| ファイル | 600 フレーム後 | 1,200 フレームの記録全体の SHA-256 |
| --- | --- | --- |
| `det.txt` | `b7be367fb1ece153` | `9b01ae8659de7a90ade5ffb050559934b90605357ad54d2d1f7250337069e885` |
| `linux-plain.txt` | `19602262462a8cb1` | `4d4535f714065a97fa8f7438c401c04c5f598f1d983184ddfe8031fad29c3280` |

`det-math` の試験では全環境で 1,200 行と標準出力を照合する。単精度の試験は Linux GNU で全行、
macOS ARM64 で下記の過去の最終値を確認する。旧試作の Windows の単精度記録はなく、
初期値と 1 フレーム目、行数、実行を延ばしたときの先頭 600 行を確認する。

## 旧 C++ 試作時点の記録

以下は当時のビルドと観測結果。ここで言及するシムとスクリプトは上記の固定コミットから参照できる。

### P1. Bullet 2.75 from Rust, deterministic across CPUs

Question. Can a Rust program drive the vendored Bullet 2.75 through a C ABI, and
does one physics scene give bit-identical results on every target CPU?

Answer. Yes to both, once platform libm is replaced by `det_math.h`.

### Setup

- `shim/bt_shim.cpp` exposes `bt_world_new`, `bt_world_step`, `bt_world_hash`
  and `bt_world_tip_y` as `extern "C"`. The scene is a kinematic root capsule
  with 8 capsules hanging from it, linked by `btGeneric6DofSpringConstraint`
  with angular springs, gravity (0, -98, 0) and a static plane. The root follows
  a fixed polynomial path. Each frame calls `stepSimulation(1/30, 1, 1/60)`.
  The hash is FNV-1a over every body's transform and velocities.
- `build_bullet.sh` compiles `LinearMath`, `BulletCollision`, `BulletDynamics`
  from `recipes/bullet275/bullet-src/src` plus the shim with
  `-O2 -ffp-contract=off -fno-fast-math -fdeclspec`.
- `rs/` is a dependency-free Cargo crate that links `libbtshim.a`, runs 600
  frames, and writes one hash per frame to `trace.txt`.
- `shim/det_math.h` is force-included (`-include`) in the det builds. It routes
  `sinf`, `cosf`, `tanf`, `asinf`, `acosf`, `atanf`, `atan2f`, `expf`, `logf`
  and `powf` through the double-precision function and rounds to float.
- `linux_run.sh` repeats both builds inside `rust:1-bookworm` with clang.

### Results

| Target | libm | Final hash (frame 599) | trace.txt sha256 prefix |
|---|---|---|---|
| macOS arm64 | system | `29c3124e22c6ca1b` | `86a489a5dc5f0ad9` |
| macOS x86_64 (Rosetta) | system | `3ae627445fc532f6` | `5e0b5744ebfe98e8` |
| Linux arm64 (glibc) | system | `19602262462a8cb1` | `686352388a478199` |
| Linux amd64 (glibc) | system | `19602262462a8cb1` | `686352388a478199` |
| macOS arm64 | det_math | `b7be367fb1ece153` | `66bdc24e5bc301de` |
| macOS x86_64 (Rosetta) | det_math | `b7be367fb1ece153` | `66bdc24e5bc301de` |
| Linux arm64 | det_math | `b7be367fb1ece153` | `66bdc24e5bc301de` |
| Linux amd64 | det_math | `b7be367fb1ece153` | `66bdc24e5bc301de` |

The two macOS system-libm builds first diverge at frame 30. All four det_math
traces are byte-identical.

### What this does not show

- Windows. No Windows x64 build ran. MSVC's CRT math is a fifth libm.
- Parity with MikuMikuDance. The vendored `mmd*` x87 replay helpers compile
  only under `_MSC_VER && _M_IX86`. Every build here takes the plain float path,
  so the reachable parity target is the x64 (SSE) behavior, not x86 MMD.
- Real MMD scenes. The scene is synthetic. PMX rigid bodies and joints were not
  loaded.

### Toolchains

- macOS 27.0.1, Apple clang 21.0.0 (clang-2100.3.34.2), rustc 1.95.0.
- Linux image `rust@sha256:48b7f435b8fc6378ce43b44f15e3a47fd8919b2825f835c39bd4bd3da50af5b8`
  (`rust:1-bookworm`), rustc 1.99.1, Debian clang.

`build_bullet.sh` finds the Bullet sources and the shim relative to its own
directory. `BULLET_SRC` and `SHIM` override them, and `linux_run.sh` sets
`BULLET_SRC` for the container. They are throwaway prototype scripts, kept as
the record of what ran.
