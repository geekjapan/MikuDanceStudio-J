# MMD のサブステップ時計の採取

`mmd-step-clock.tsv` は同梱の Bullet 2.75 から採取した。列は渡した dt の float32 ビット、`stepSimulation` の戻り値、内部 tick の呼出し数、呼出し後の `m_localTime` の float32 ビットである。

Linux x64 ではリポジトリの `rust/` から次のコマンドで再採取できる。

```sh
out=$(mktemp -d)
CXX=clang++ cargo build --locked --release -p mds-bullet-sys --target-dir "$out/target"
rustc --edition=2021 --crate-name mds_crtmath --crate-type staticlib -O \
  crates/mds-crtmath/src/lib.rs -o "$out/libcrt.a"
fixtures=crates/mds-bullet-core/tests/fixtures
shim=crates/mds-bullet-sys/shim
clang++ -std=c++17 -O2 -fdeclspec -ffp-contract=off -fno-fast-math -DBT_NO_PROFILE=1 \
  -I "$shim/sse_emu" -I ../recipes/bullet275/bullet-src/src -include "$shim/det_math.h" \
  "$fixtures/mmd-step-clock.cpp" "$out"/target/release/build/mds-bullet-sys-*/out/libmds_bullet_sys.a \
  "$out/libcrt.a" -ldl -lpthread -lm -o "$out/capture"
"$out/capture" > "$out/native.tsv"
cmp "$out/native.tsv" "$fixtures/mmd-step-clock.tsv"
cargo test --locked --release -p mds-bullet-core --test mmd_step_clock
```
