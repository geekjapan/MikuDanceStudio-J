# 配布版シェーダーの書式と可変長引数

`shader-format-facts.yml` の `compiled-inputs` は Linux GNU の x86_64 と
AArch64 で配布物をビルドし、入力一覧とコンパイラの依存情報を確認した後、
同じホストで書式試験を実行する。検査用クレートの依存4件は配布物の
Cargo.lock と同じバージョン・チェックサムで固定している。先行ビルドで
取得したキャッシュを使い、書式試験ではネットワークを使用しない。

## 再現手順

リポジトリのルートで実行する。キャッシュが空なら先に
`cargo +1.95.0 fetch --locked --manifest-path rust/ports/vkd3d-shader/Cargo.toml`
で配布版の依存を取得する。

```sh
export CARGO_TARGET_DIR="$(mktemp -d)" CXX=false CARGO_INCREMENTAL=0
manifest=tools/vkd3d-rust-probe/port-format-tests/Cargo.toml
cargo +1.95.0 test --offline --locked --manifest-path "$manifest" -- --show-output
cargo +1.95.0 run --offline --locked --manifest-path "$manifest" -- --facts
```

`--facts` は呼出元の単位と関数、定義側の単位と関数、引数の格納順を
タブ区切りで出力し、最後に集計と未証明の範囲を表示する。
`i` は u32 経由の整数、`l` は64ビット整数、`p` はポインター、
`d` は double を表す。異常対照の一部は意図した拒否を
`#[should_panic]` で確認している。最終結果の失敗数が0であることを確認する。

## 検査する内容

- syn で配布版24単位を読み、Slot を渡す関数33定義、他単位での66宣言、
  4,151か所の呼び出し、4,231個の引数を照合する。所有単位、関数名、
  Slot ポインターを含む固定引数の数、呼び出し件数の基準は
  `port-format-tests/owners.tsv` にある。
- 幅と精度の `*`、長さ修飾子、`%%`、条件式の両枝、定数テンプレートを
  考慮した4,159書式候補を検査する。動的な1件の扱いは次節に示す。
- 配布版の `c2rust_stable_varargs.rs` を直接読み込み、`Cursor::start`、
  `copy_arg`、`as_arg` を経てホストの libc の `vsnprintf` を呼ぶ。
  x86_64 では24バイトのカーソルへのポインター、AArch64 では32バイトの
  カーソルを値で渡す。後者はスタックに Slot 配列を指定し、レジスター領域の
  オフセットは0で初期化する。サイズ・アラインメントと AArch64 のフィールド位置は
  配布コード内の定数アサーションでも検査される。
- `spirv_compiler_emit_immediate_constant_buffers` の `icb%zu` は
  `register_idx` を u32 経由で u64 までゼロ拡張する。この式を照合し、
  0、1、2の31乗、u32の最大値で出力を確認する。不正な書式や引数は
  構文検査で拒否し、libc に渡さない。

## 動的なブロック名の由来

`spirv_compiler_emit_label` では、既に生成されたブロック名そのものを
`vkd3d_spirv_build_op_name` の書式として渡す。追加の引数は0件である。
この呼び出しに限り、次の経路を確認する。

1. `ir.rs` の `cf_flattener_iterate_instruction_array` から
   `cf_flattener_create_block_name` を呼ぶ10か所で、書式の文字を英数字、
   アンダースコア、符号なし整数変換 `%u` に限定する。変換が正常に完了した文字列に
   パーセント記号は残らない。
2. 生成関数はカーソルを初期化し、`vkd3d_string_buffer_vprintf` を使う。
   生成した `buffer.buffer` を配列要素に代入する。
   `vsir_program_flatten_control_flow_constructs` が配列と件数を
   `program` に渡し、`spirv_compiler_generate_spirv` が
   `compiler` に渡す。検査器は対象フィールドへの直接代入6件と生成呼び出しを照合する。
3. `spirv.rs` の消費側で、添字が件数未満であることと要素が null でないことを
   検査する条件の内側に、該当の動的書式と空の引数列があることを確認する。
   実行試験では `switch%u_case%u` から生成した名前を再び書式にして出力を照合する。

この経路の検査は、別名ポインター経由の上書き、解放後の利用、割り当て失敗、
実行時の全入力に対する文字列内容の保証までは扱わない。型の照合は配布版の
表記と Slot の格納形式を対象とする。元の C の型昇格、Clang の構文木や
CBOR の識別子、C2Rust の観測機能を切り替えた再変換結果の同一性は範囲外である。
