# Bullet の基礎演算を Rust で再検証する

Rust 1.95.0 と Python 3.10 以降を使う。コマンドはリポジトリのルートで実行する。
C++ コンパイラ、Bullet のライブラリ、GPU は使わない。出力先を新しいディレクトリにすると、以前のログと区別できる。

```sh
rustup toolchain install 1.95.0 --profile minimal
python3 -I -B tools/bullet-replay/primitives/test_check.py -v
python3 -I -B tools/bullet-replay/primitives/check.py --out-dir out/primitive
```

成功すると `primitives.json` に実行した試験名、参照コミットとホストが残る。検査開始時に前の集計を取り除き、全工程を通った時だけ書き戻す。
`fixtures.log` で実行を確認できる。Linux x64 では `full.log` も確認する。

## 比較する演算

`rust/crates/mds-bullet/tests/pure_bullet.rs` の試験を製品と同じ Rust ソースで実行する。
`fixtures.txt` は旧 `bullet-rust-math-check --rust-only` で実行した 97 件の名前を記録したもの。新しい試験も実行し、基準にある名前の欠落、重複や無視を検出する。
通常の試験で使う数値は各試験が指定するホスト用のデータを参照する。対象は Windows x64、Linux x64・ARM64、macOS ARM64。

旧版が Linux x64 で計測した 18 系統のうち、次の 10 系統は既存の固定データと試験を使う。

| 旧 CI の記録名 | Rust が照合する内容 |
| --- | --- |
| math | ベクトル、回転、変換、時間積分 |
| shapes | 形状、マージンと境界箱 |
| joint-rows、coordinates | 拘束行とジョイント座標 |
| contacts、bodies | 接触点と剛体の更新 |
| pair-cache、axis-sweep | ペアの履歴と 32 ビットの軸掃引 |
| solver、contact-solver | ジョイント・接触のソルバー |

残りの 8 系統は、通常の試験に加え Linux x64 で下表の全行を使う。ファイル名は `linux-x64` 配下の接頭辞に対応する。
箱、カプセル、単体の比較関数は試験モジュール内にあるため、一時コピーにだけ `full_trace.rs` を加える。
ほかの 5 系統は既存の入力パス指定を利用する。対象の 11 試験のうち、GJK の補助試験 3 件は固定データでも再実行される。

| 接頭辞 | 入力行 | 出力行 | 比較対象 |
| --- | ---: | ---: | --- |
| activation | 22,008 | 22,008 | 活性・休止と速度 |
| box-box | 11,082 | 16,760 | 接触候補と接触点の集合 |
| capsule-capsule | 1,282 | 846 | カプセル同士の接触 |
| gjk-epa | 6,810 | 6,810 | 距離と貫通の計算 |
| gjk-pair | 5,081 | 5,081 | 混合形状の継続的な接触 |
| islands | 894 | 2,774 | 連結成分と処理順 |
| simplex | 29,940 | 29,940 | 有限入力での単体の更新 |
| support | 3,377 | 3,377 | サポート点 |
| 合計 | 80,474 | 87,596 | |

## 休止解除と符号付きゼロ

Linux x64 では次の 2 項目も毎回実行する。

- 連結成分の 894 入力に加え、休止解除に絞った 56 入力、168 出力行を照合する。別の一時コピーの `activate` の前後で、対象の剛体、状態、連結成分、補助番号、衝突時刻の割合、休止時間を全ビット比較する。通常の記録の呼び出しは 2,315 回と 2,205 回、追加の記録は各方向 24 回。旧観測ログからはケース番号と休止解除の行だけを抽出して保存した。`--reference-zip` は元ログ全体と抽出結果の両方を確認する。
- GJK EPA の生データの最初の正のゼロを負のゼロに置き換える。旧版と同じ query 6801 で失敗し、差分本文の SHA-256 が一致することを確認する。この検査は次の 80 件とは別に数える。

## 計算差の検出

Linux x64 で実行する。全件は再コンパイルを繰り返すので、特定の系統だけを試す場合は `--mutations gjk-pair` のように指定する。

```sh
python3 -I -B tools/bullet-replay/primitives/check.py --out-dir out/primitive-changes --mutations
```

`changes/*.json` の各組は、Rust ファイルの相対パス、変更前の文字列、変更後の文字列を表す。
旧 CI に含まれる誤りを再現するため、毎回一時コピーだけを変更してコンパイルし、指定した試験が計算結果の差で失敗するか確認する。
コンパイルエラー、異常終了、別の試験での失敗、差分のない失敗は不合格とする。変更は一件ごとに取り消し、最後に通常と全件の両方を再試験する。

- 箱 1 件、カプセル 4 件、単体 1 件は旧 CI に個々の診断ログがないため、該当する比較箇所と左右の値の不一致を確認する。
- サポート点 8 件、活性 12 件、GJK EPA 9 件、形状ペア 13 件、連結成分 32 件は差分本文の SHA-256 も照合する。ログの実行パス、スレッド番号と所要時間は含めない。
- 旧 CI と同じ範囲を使うため、箱、単体、形状ペアで全件を使い、残りは固定データを使う。

## 出典と再確認

[旧版の実行 48971215714](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/48971215714) の
`83aa3e151c43129ee880976419a4492cdac4a73f` で、Ubuntu x64、Clang 18.1.3 と Rust 1.95.0 を使用。
`linux-x64/source.json` に元の ZIP の識別子と SHA-256、各ファイルの名前、バイト数、行数、展開時の SHA-256 を記録している。
元の ZIP を保存している場合は次のコマンドで全件記録 16 ファイルの全バイト、既存の固定データ 25 ファイルの SHA-256 と診断 74 件を照合できる。既存の固定データは作業ツリーの CRLF を LF にそろえる。ZIP 内のプログラムは実行しない。

```sh
python3 -I -B tools/bullet-replay/primitives/check.py --out-dir out/primitive-source --reference-zip native-linux-x64.zip
```

通常の再生は元の ZIP の保管期限に依存しない。旧 C++ 版と異なる値が出た場合は、対象ホスト、操作番号と両方の値を記録して原因を確認する。
