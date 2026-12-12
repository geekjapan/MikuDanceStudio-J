# Free sphere native oracle

`free-sphere-native.tsv` was recorded from the existing `mds_bt` shim at base
`4105040`, using its vendored Bullet 2.75, scalar SSE emulation and pure Rust UCRT
math replacements. No native source was changed for this capture.

現行の `free_sphere_oracle` は Rust の公開 API を使う。C++ の記録と比較するには、
リポジトリのルートで次のコマンドを実行する。出力先は固定データと別にする。

```sh
set -eu
out=$(mktemp -d)
CXX=false cargo +1.95.0 run --manifest-path rust/Cargo.toml --locked --release \
  -p mds-bullet --example free_sphere_oracle > "$out/current.tsv"
cmp rust/crates/mds-bullet/tests/data/free-sphere-native.tsv "$out/current.tsv"
```

Linux x64 で旧シムの計測まで確認するときは、上の `out` と、採取用の example が
追加された時点の履歴を使う。現在の Rust 版が出力した値で旧記録を更新しない。

```sh
mkdir "$out/source"
git archive 48b361eb6b71d4522eb685eb4cc7f3919649f5cb rust recipes/bullet275/bullet-src | tar -xf - -C "$out/source"
(cd "$out/source/rust" && CXX=clang++ cargo +1.95.0 run --locked --release \
  --target-dir "$out/old-target" -p mds-bullet --example free_sphere_oracle) > "$out/old.tsv"
cmp rust/crates/mds-bullet/tests/data/free-sphere-native.tsv "$out/old.tsv"
```

Each row contains the case index, frame index, unclamped native substep count,
aggregate FNV state hash, then three bodies' position xyz and quaternion xyzw.
Float words and hashes are hexadecimal. The hash also checks each motion state's
3x3 basis and velocity x. Collision masks are zero. Inputs live in
`tests/support/pilot_cases.rs`.

The six cases use dt=0, dt=1/60, dt=1/30 with execution clamped to one step,
dt=1/30 with up to four steps, mixed fixed-step remainders, and variable steps
including zero and a value below Bullet's epsilon. There are 64 frames per case.
Masses, damping factors and rotations differ across the three bodies. These are
noncolliding, gravity-driven spheres. This fixture does not validate collisions,
constraints, sleeping or angular velocity driven by torque.

`free_sphere_native.rs` は公開 API から、`pure_bullet.rs` はコアから同じ記録を検査する。
Windows x64、Linux x64・ARM64、macOS ARM64 で、Rust 1.95.0 と Python 3.10 以降を使用する。

```sh
python3 -I -B tools/bullet-replay/primitives/check.py --out-dir out/bullet-primitives
CXX=false cargo +1.95.0 test --manifest-path rust/Cargo.toml --locked --release -p mds-bullet --test free_sphere_native
```

The translated core retains the full Bullet zlib notice in `src/core/mod.rs`.
Pilot math/body/time operations were compared with stock Bullet 2.75 non-x86
branches from the official archive with SHA-256
`0ebae4b2afabcd493d5878efb4582f3dda82e2088b3ca18d6ec6aeb0ef69329d`.
New math (including solver SSE dot) and shape inertia include vendored local
patches whose ancestry remains pending audit, as do unported vendored ranges. The wrapper remains MIT and crate metadata
remains `MIT AND Zlib`. Frozen fixtures establish numerical behavior, not legal
provenance or complete Bullet/L2 replacement.
