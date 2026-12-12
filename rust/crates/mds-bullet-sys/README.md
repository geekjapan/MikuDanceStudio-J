# 物理エンジンの C インターフェース

`mds-bullet-sys` は `mds-bullet-core` の Rust 実装を呼び出す。
C から使う場合は `shim/mds_bt.h`、`shim/mds_mmd.h` をインクルードし、静的ライブラリにリンクする。
Rust のアプリケーションは `mds-physics` または `mds-bullet` を使う。

```bash
cd rust
cargo +1.95.0 build --locked --release -p mds-bullet-sys
cargo +1.95.0 test --locked --release -p mds-bullet -p mds-bullet-sys --test world --test mmd_abi --test handles
cargo +1.95.0 run --locked --release -p mds-bullet --features bench --bin chain8_bench
```

ワールドが剛体とジョイントを所有する。破棄後はそのワールドの全ハンドルが無効になる。
同じワールドへの呼び出しは直列化する。各配列はヘッダーに記載された長さを確保する。
姿勢の回転は x, y, z, w 順で、行列は D3DX と同じ行ベクトル形式である。

通常のワールドは負の経過時間を拒否する。MMD ワールドは再生時の負の時間差を扱い、
サブステップ上限が 0 なら可変時間刻みを使う。固定時間刻みで 0 除算や整数変換の範囲外になる入力はエラーとして返す。
`mmd_abi` は [固定版の C++ から実測した5ケース](../../../tests/fixtures/rust/mmd_dynamics/README.md) を比較する。
