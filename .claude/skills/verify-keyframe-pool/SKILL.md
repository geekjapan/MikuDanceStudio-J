---
name: verify-keyframe-pool
description: MikuDanceStudio のキー登録、貼り付け、削除、検索カーソル、プール容量を変更したときに、ボーン、モーフ、表示キーのリンクと保存内容を旧 C++ 版の実測値と照合する。
---

# キーフレームのプールを検証する

## 手元で確認する

リポジトリ直下で Rust 1.95.0、Python 3 と POSIX シェルを使う。
`run.sh` は `mds-edit` の実際の編集処理を呼び、操作列を幅優先で探索する。
基準ファイルは旧 C++ 版から独立に採取した。出力には必ず別のパスを指定する。

```sh
set -eu
out=$(mktemp -d)
tools/keypool_check/run.sh 4 --dump "$out/depth4.txt" > "$out/depth4.log"
cat "$out/depth4.log"
if grep -Eq 'VIOLATION|cut at tracked-window bound' "$out/depth4.log"; then exit 1; fi
cmp rust/crates/mds-edit/tests/data/keypool-depth4.txt "$out/depth4.txt"
(cd rust && cargo test --locked -p mds-edit -- --nocapture)
python3 -m unittest discover -s tools/keypool_check -p 'test_*.py'
python3 tools/keypool_check/check_selector_mutation.py "$out/mutation"
```

4 設定の各行で 12,319 状態、121,814 遷移、打ち切り 0 件を確認する。
表示 1,000 件とモーフ 20,000 件を埋めた後の貼り付けは両方とも `ok`、
最後は `result: PASS` になる。深さ 5 も調べる場合は `tools/keypool_check/run.sh 5` を使う。

`keypool_replay` は旧版の操作一覧、初期状態、状態間の差分、全遷移を再生する。
基準ファイルの SHA-256 は `fa3ab370962892e45011deb10327ab0112b0056e81942588c398bb0e365d4069`。
Rust で生成した出力を基準にコピーすると、同じ誤りを両側に持ち込む。差が出たら最初の異なる
`S` 行の親番号と操作番号をたどり、`C` 行のコマンドを確認する。`T` 行ではコマンド順に
遷移先を比較し、`-` があれば追跡上限で打ち切った理由を調べる。

## 検証する条件

各トラックは所定の先頭レコードから始まり、先頭のフレームは 0 のまま動かない。
ボーンとモーフの先頭番号は各トラックの番号、表示キーの先頭は 0。
`next` と `previous` が対応し、フレームは厳密に増加し、末尾で必ず終了する。
他トラックの先頭へのリンク、共有、循環、どのトラックにも属さない使用中レコードは違反。
各操作の後に `KeyPool::validate_tracks` を実行する。上限到達後の貼り付けは
`Error::Full` を返し、リンクが保たれることも確認する。

入力はボーン 2 本、モーフ 2 件、IK 1 本、セレクター 2 件の PMX。
右b は移動と物理、左b は IK と固定軸を持つ。ルートのボーン番号は -1。
表示キーを貼り付ける際はルートを読み飛ばし、ボーン 0 だけをクリップボードの名前で照合する。

| 操作 | `mds-edit` で呼ぶ処理 |
|---|---|
| ボーン、モーフ、表示の貼り付け | `Tracks::paste_with` |
| 反転貼り付け、選択ボーンへの貼り付け | `Tracks::paste_bones` と `BoneTarget` |
| ボーン登録 | `Tracks::register_selected_bone_keys_with` |
| モーフ登録 | `Tracks::clear_marks` と `Tracks::register_morph_current` |
| 表示登録 | `Tracks::clear_marks` と `Tracks::register_display_current` |
| ボーンキーのクリック | 選択を解除し、該当レコードの `allocated` を 1 にする |
| 選択キー削除 | `Tracks::delete_marked` |

自動補間、物理チェック、物理モードは順に `(0,0,2)`、`(1,1,2)`、`(1,0,1)`、`(0,1,0)`。
フレーム 0〜2 の 49 操作を対象とする。各プールの先頭 24 件のフレーム、前後リンク、選択、
共通の検索カーソルで状態を区別する。同じ状態に至る複数の経路があれば、最短経路の
座標、回転、補間、表示情報を記録する。

カメラ、照明、セルフ影、重力、アクセサリの各プール、取り消しとやり直し、複数キーの
同時貼り付け、ボーン容量上限、別モデルへの接続補正、PMD の軸補正、物理エンジンへの通知、
モード 3、VMD の読み取り、UI の全呼び出し順は対象外。

## 異常を検出できることを確認する

`check_selector_mutation.py` は一時コピー内の `register.rs` でセレクター検査を
添字アクセスに置き換え、独立した Cargo 出力先で深さ 1 を実行する。
終了コード 1、変更した行で長さ 2 に対する添字 4294967295 の範囲外アクセス 3 件、
最短操作 `1. paste display key at frame 0`、既存出力の保持をすべて確認する。
コンパイル失敗、他の panic、検出漏れは失敗。元の作業ツリーは書き換えない。

`rust/crates/mds-edit/src/`、`mds-formats/src/key_pool.rs`、登録側の初期値や呼び出し順を
変更した場合は、`examples/support/keypool.rs` の `rig`、`apply`、`snapshot` と
`examples/keypool_check.rs` の操作一覧を実装と照合する。違反時は最短操作を実際の呼び出しで
再現し、検証器のずれと製品の不具合を切り分ける。

## 旧版から独立に再採取する

旧 C++ 版を手元で照合するときだけ、Git 履歴と AddressSanitizer 付き clang++ を使う。
Linux x64 または Apple Silicon で、対象コミットの内容を一時ディレクトリに展開する。

```sh
set -eu
out=$(mktemp -d)
ref=3e6c4f96d02a191ad3ceb599bf27fc67cbb794c9
git archive "$ref" tools/keypool_check include src/model rust/crates/mds-math/src/estimate_table.rs > "$out/source.tar"
tar -xf "$out/source.tar" -C "$out"
TMPDIR="$out" "$out/tools/keypool_check/run.sh" 4 --dump "$out/native.txt"
test ! -s "$out/keypool_check/asan.log"
cmp rust/crates/mds-edit/tests/data/keypool-depth4.txt "$out/native.txt"
```

## CI と同期記録

[Keyframe pool verification](../../../.github/workflows/keyframe-pool.yml) の成果物
`keyframe-pool-<sha>` でコミット、コンパイラー、探索、比較、変異、再生の記録を確認する。
対象ファイルの変更を読み、探索条件と操作表が実装に対応し、該当コミットで実行が成功したときに
同期記録を進める。実行の省略やキャンセルは合格に含めない。

Rust 版の Sync commit は `bdb3aa62215b99b661372f87191331064d916c8f`。
[実行 48960441385](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/48960441385)
の成果物番号は `16610951400`、ZIP の SHA-256 は
`7049578bba6706fd560091c3ac3c0b3c3b9530cf09e843ab7afba82384f6e011`。
Rust 1.95.0（Linux x86_64）で深さ 4 の全 4 設定を探索し、各設定で 12,319 状態、
121,814 遷移を確認した。出力は旧版の基準データとバイト単位で一致した。
セレクターの検査を外した場合はフレーム 0 への表示キーの貼り付け 1 回で異常を検出し、
通常版での再生試験は成功した。

旧 C++ 版の Sync commit は `06c1d0678ebf2abf62271a34d39311b2880757f7`。
[実行 40570323822](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/40570323822)
の成果物番号は `12765327787`、ZIP の SHA-256 は
`82bdf0f606425037c85be052bbf58a978d41e15e2517d6588a20d0670a5c9186`。
旧版の詳細は `git show 3e6c4f96:.claude/skills/verify-keyframe-pool/SKILL.md` で参照できる。
