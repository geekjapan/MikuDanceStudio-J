# Kinect のポーズを照合する

リポジトリ直下で実行する。通常の照合には Rust だけを使う。

```sh
cargo test --manifest-path rust/Cargo.toml --locked -p mds-kinect --test pose_oracle
```

テストは `pose_check` に `pose_cases.txt` を渡す。標準出力の全行を旧 C++ 版で採取した
`pose_expected.txt` と比べる。28 ケース、195 フレームの値と改行が一致すれば成功する。

## 任意のケースを実行する

```sh
cargo run --manifest-path rust/Cargo.toml --locked -q -p mds-kinect --bin pose_check -- \
    rust/crates/mds-kinect/tests/fixtures/pose_cases.txt
```

1 行につき 1 レコードを記す。数値のうち浮動小数点数は `f32` のビット列を 16 進 8 桁で表す。
空行と `#` で始まる行は読み飛ばす。

```text
case <名前>
config <OpenNI 13|14|15> <fps> <左右反転 0|1> <未検出ボーンの初期化 0|1>
bone <キー> <バインド位置 y> <移動 x y z> <回転 x y z w>
ik <ボーンのキー> <有効 0|1>
frame <記録 0|1>
j <OpenNI ID 0..22> <位置 x y z>
end
```

`config` の既定値は `15 30 1 0`。ボーンはモデルの順に並べる。
キーの一覧は `tests/gen_cases.py` の `FULL_BONES` にある。
各 `frame` の下に関節の `j` 行を置く。未指定の関節はゼロで始まる。

出力は各フレームの番号、記録終了フラグ、関節 69 語、標準ポーズ 68 語、
補正値 4 語、各ボーンの移動と回転 7 語、記録数の順に並ぶ。
記録中は直近のサンプル 77 語も出力する。

## 旧 C++ 版の出力を再採取する

Linux x86_64 で Git、G++ と AddressSanitizer、Rust、Python 3 を使う。
旧スクリプトは Cargo をオフラインで実行する。先に通常の照合で依存パッケージを取得する。
次の手順は固定したコミットを一時ディレクトリに展開し、結果をそこだけに保存する。

```bash
set -euo pipefail
ref=8103cfbdc0e8dff051ab98c3f05604d2be07ab03
work=$(mktemp -d)
echo "$work"
git archive "$ref" include src/model src/features rust/Cargo.toml rust/rust-toolchain.toml \
    rust/crates/{mds-kinect,mds-math,mds-crtmath} | tar -xC "$work"
tests=rust/crates/mds-kinect/tests
python3 "$tests/gen_cases.py" | cmp - "$tests/fixtures/pose_cases.txt"
cmp "$work/$tests/fixtures/pose_cases.txt" "$tests/fixtures/pose_cases.txt"
(cd "$work" && TMPDIR="$work" CXX=g++ "$tests/cxx/run.sh" "$work/native.txt")
cmp "$work/native.txt" "$tests/fixtures/pose_expected.txt"
cargo run --manifest-path rust/Cargo.toml --locked -q -p mds-kinect --bin pose_check -- \
    "$tests/fixtures/pose_cases.txt" > "$work/rust.txt"
cmp "$work/native.txt" "$work/rust.txt"
```

旧版はモデル初期化、関節履歴、ポーズ計算に C++ を使う。D3DX と CRT 数学関数は
当時の Rust ライブラリを FFI 経由で呼ぶ。`cmp` がすべて終了コード 0 なら一致している。
