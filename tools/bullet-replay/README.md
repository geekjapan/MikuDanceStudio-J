# Bullet の旧版と Rust 版を比較する

旧版で入力・応答を採取して保存し、同じ入力を現在の物理エンジンに与えて比較する。
数値だけでなく、接触や処理の順序、物体の登録・解放、エラー時の状態も対象にする。
比較に使う Rust ソースは `rust/crates/mds-bullet/src/core` にある。

## 5 組の試験を実行する

リポジトリのルートから Bash で実行する。Python 3.12（標準の lzma を含む）、Rust 1.95.0、
Rust 用のリンカーを使う。実行中は対象のソース、検査用データ、手順書を変更しない。
結果は毎回新しいディレクトリに書く。

```bash
set -eu
rustup toolchain install 1.95.0 --profile minimal --component clippy
out=$(mktemp -d)
echo "$out"
export CXX=false
for group in dbvt primitives solver-index solver worlds; do
    python3 -I -B "tools/bullet-replay/$group/test_check.py" -v
    python3 -I -B "tools/bullet-replay/$group/check.py" --out-dir "$out/$group"
done
```

| 案内 | 確認項目 | 旧版の検査との対応 |
| --- | --- | --- |
| [dbvt](dbvt/README.md) | 木の履歴 5 組、割り当て順 4 通り、検索・解放・数値演算 | dbvt、Windows の CMake でビルドした DBVT |
| [primitives](primitives/README.md) | 18 系統の演算、衝突判定、休止・復帰、ホストごとの入力と結果 | math、shape、joint、coordinate、contact、body、pair-cache、axis、solver、contact-solver、activation、box-box、capsule-capsule、gjk-epa、gjk-pair、islands、simplex、support、joint-host-probe |
| [solver-index](solver-index/README.md) | 36 場面でソルバーの作業番号をいつ参照し、どの剛体に書き戻すか | solver-index-lifecycle |
| [solver](solver/README.md) | 混合・永続ソルバー、衝突の振り分け、登録と運動 | mixed-solver、persistent-solver、dispatcher、world-objects、world-motion |
| [worlds](worlds/README.md) | 31 条件のワールドで、接触候補と衝突、物体の運動、ステップの進行を照合 | dbvt-broadphase、discrete-world、dynamics-world、mmd-collision |

各組の手順書に、固定値の出所、対応ホスト、結果ファイル、利用できる追加試験を記載した。
旧版の記録は数値や処理順の比較に使う。現在のホストで旧 C++ をビルドした証拠にはならない。
コンパイラによる演算順、浮動小数点数の符号、アドレスの違いは各組の判定条件に従う。
たとえば混合ソルバーでは、内部値の NaN の符号が異なる箇所を記録ごとに確認し、最終値を全語比較する。

## 製品と C インターフェース

アプリは `mds-physics` 経由で Rust の物理ワールドを使う。[C インターフェース](../../rust/crates/mds-bullet-sys/README.md)
は `mds-bullet-sys` の静的ライブラリを使う。既存の `shim/mds_bt.h` と `shim/mds_mmd.h` は C の宣言用で、
実装は `src/world.rs` と `src/mmd.rs` にある。ベンチマークは `mds-bullet/examples/chain8.rs` を使う。

```bash
cd rust
export CXX=false
cargo +1.95.0 test --locked -p mds-bullet-core -p mds-bullet-sys -p mds-bullet -p mds-physics --all-features
cargo +1.95.0 run --locked --release -p mds-bullet --features bench --bin chain8_bench
```

製品の 600 フレームの基準は `final 69c5ce49dd0962b5`。処理時間は測定する機械で変わる。
[自由落下](../../rust/crates/mds-bullet/tests/data/README.md) と
[サブステップ時計](../../rust/crates/mds-bullet-core/tests/fixtures/README.md) の記録には個別の再採取手順がある。
[試作版 P1](../../docs/prototypes/p1-bullet/RESULTS.md) では当時の演算方法で別の値を検査する。

## 以前の採取手順を読む

各組の固定値を再現する際は、その組の手順書に指定された採取元のコミット、ホスト、コンパイラを使う。
以前の検査全体の配置を調べる場合は、削除前のコミットを一時ディレクトリに展開できる。
このコミットがローカルの Git 履歴にあることを確認する。

```sh
set -eu
old=$(mktemp -d)
git archive 95dda43601f68d8b5040f1af07a3170ff35a2aa8 | tar -xf - -C "$old"
find "$old/tools" -path '*/bullet-*/README.md' -print
```

旧 `tools/bullet-rust-名称-check` のほか、CMake の計測は `tools/bullet-dbvt-cmake-reference`、
ジョイントのホスト別採取は `tools/bullet-joint-host-probe`、作業番号の計測は `tools/bullet-solver-index-lifecycle`
にあった。旧ビルド用の手順・コンパイラのログ検査もこの履歴に含まれる。
再採取した出力は別の場所に置いて比較し、比較元を上書きしない。
