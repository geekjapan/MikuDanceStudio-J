# Bullet DBVT の記録を Rust で再生する

動的な境界箱の木（DBVT）に同じ操作を与え、旧版の検索結果、ノードの解放順、境界値と比較する。
Rust 1.95.0 と Python 3.10 以降を使う。C++ コンパイラと CMake は不要。

```sh
rustup toolchain install 1.95.0 --profile minimal
python3 -I -B tools/bullet-replay/dbvt/test_check.py -v
python3 -I -B tools/bullet-replay/dbvt/check.py --out-dir out/dbvt
```

`dbvt.json` に実行環境と各記録の試験名を保存する。実行に失敗した場合は集計を残さない。
各環境の `tests.log` に Rust の判定、`lifecycle.tsv` に実際の解放順が残る。

## 計測の区別

1 回の実行で下表の全記録を再生する。表示するホスト名は旧版を計測した環境を指す。
各記録で 19 試験を実行し、割り当て順 4 通りで 2,355 操作ずつと、破棄・明示的解放の 10 通りを照合する。
物理アドレス順と記録した順位が逆になる木も作り、汎用・SSE の両設定で回転の有無と検索結果を確認する。
同じ入力や割り当て順で共通の記録は、重複して保存していない。

| 記録 | 旧版の計算設定 | Select の順序 | 元の成果物 |
| --- | --- | --- | ---: |
| windows-x64 | mmd-win64-sse | 3, 2, 1 | 12769617984 |
| windows-x64-ffi | generic-reference | 2, 3, 1 | 12769617984 |
| linux-x64 | generic-reference | 2, 3, 1 | 12768918679 |
| linux-arm64 | generic-reference | 2, 3, 1 | 12769218338 |
| macos-arm64 | generic-reference | 2, 3, 1 | 12769873067 |

- 割り当て順を制御した昇順、降順、交互の 3 通りでは、木の形、座標のビット、状態、コールバックの順序を比較する。
- 通常の割り当てではアドレスにより分岐順が変わる。葉と境界箱は全件比較する。検索結果は重複数を保ってソートし、対の向きをそろえる。元の並びは書き換えない。
- 解放試験は Rust の `Box` の解放を実際に記録する。空の木、単一の葉、複数の葉、部分削除、全削除で、明示的な二度の `clear` と破棄だけの場合を比較する。
- Windows 版の 51 入力を使って、交差判定、両方向の結合、挿入順を調べる。汎用設定では 0 始まりの 27 番から 50 番だけ交差判定が異なることも検証する。
- 各環境の旧記録を現在の Rust で読む。現在のマシンで旧コンパイラやアロケーターを再現したという意味ではない。

## 元の計測

[旧 DBVT 計測](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/40581430642) の
`43e19fc9c482a5c10486174de600db6c18dabc94` から操作列、割り当て順別の木、Select の出力、解放順、コンパイル時の設定を保存した。
`data/source.json` は各 ZIP と改行を LF にそろえた各記録の SHA-256、行数、バイト数を保持する。
旧検査の `cases.py` が生成する全操作と入力を照合し、最初の 2,326 操作も別に検証する。

[旧 Windows CMake 計測](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/40465192152) は成果物 12716603181 を使う。
元の `rust/crates/mds-bullet/tests/dbvt_data/provenance.json` と 5 ファイルを参照し、こちらは改行も含めて照合する。

元の ZIP を保持している場合、表の 4 ファイルと CMake の 1 ファイルをそれぞれ `12769617984.zip` のような名前で同じディレクトリに置けば、出典も検証できる。

```sh
python3 -I -B tools/bullet-replay/dbvt/check.py --out-dir out/dbvt-source --archives out/archives
```

`--archives` を省略した通常の試験では、GitHub の成果物やネットワーク接続を必要としない。

### 旧 Rust 連携部分から呼び出した DBVT

[4 環境の計測](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/40419352187)では、Windows も含めて汎用の交差判定と結合、選択を使っていた。当時の Windows ジョブは SSE の期待値と比較したため不合格だった。元の結果と ZIP の識別子は `data/consumer.json` に保存した。

通常の再生では、4 環境で一致した 51 件の境界箱の入力、交差判定、両方向の結合を `data/consumer-aabb.tsv` とビット単位で照合する。旧アプリ用の SSE の検査も継続する。

4 個の ZIP を識別子.zip の名前で保存し、`check.py` に `--consumer-archives 保存先` を渡すと、各環境の計算設定、境界箱、Select、先頭 2,326 操作と割り当て順を固定した 3 通りの木も検査する。アドレスに依存する通常の割り当ての生データはこの 4 個の ZIP 間で比較しない。
