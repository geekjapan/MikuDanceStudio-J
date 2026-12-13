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

## Bullet 2.75 の汎用 C API

旧版 56cc6c79 で定義のある単精度の 29 関数を `shim/Bullet-C-Api.h` から呼べる。
`plNewMeshInterface` は旧版と同じく null を返す。旧ヘッダーに宣言だけがあった関数は公開しない。
この API では SDK、ワールド、剛体、形状を呼び出し側が個別に破棄する。
同じハンドルを使う処理は直列化し、剛体はワールドから外してから破棄する。
カプセルは旧版の 2 球による表現で、第 2 引数は中央から各球の中心までの距離に相当する。

`cargo test --locked -p mds-bullet-sys --test pl` で姿勢、最近接点、床との接触を検査する。
Linux x64 は旧版のスカラー演算で採取した 5 形状の各 60 ステップの座標も照合する。
