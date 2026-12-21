# PMM の指定フレームを PNG に書き出す

Linux の [共通の準備](../SKILL.md#linux-の準備)を済ませてから、リポジトリ直下で実行する。Rust 版の `mds-app --frame-dump` に PMM、出力先、昇順のフレーム番号を渡すと、編集画面を開かずに PNG を書き出せる。

## 確認する動作

- フレーム 0、150、300、599 を一度に指定し、それぞれのポーズを 640 × 360 の画像として保存する。
- 順序を誤って指定すると、理由を表示して終了する。

## 実行と判定

```bash
(
  set -euo pipefail
  out="${MDS_EVIDENCE:?}/frame-export"
  mkdir "$out"
  exec > >(tee "$out/actions.log") 2>&1
  set -x
  scene=tests/fixtures/rust/swing600-golden.pmm
  "${MDS_APP:?}" --frame-dump "$scene" "$out/png" 0 150 300 599
  python3 -I tools/package/compare.py "$out/png" tests/fixtures/rust/golden swing600-golden 0 150 300 599
  sha256sum "$out"/png/*.png
  test "$(find "$out/png" -type f | wc -l)" -eq 4

  if "$MDS_APP" --frame-dump "$scene" "$out/rejected" 150 0 >"$out/rejected.log" 2>&1; then
    echo '順序を誤った指定が成功した' >&2
    exit 1
  fi
  grep -F 'frames must be strictly ascending' "$out/rejected.log"
  test ! -e "$out/rejected"
)
```

合格条件は 4 枚すべてでフレーム別の画素比較が `pass` となり、逆順入力のメッセージと出力先未作成の確認が通ること。[比較器](../../../../tools/package/compare.py)は各画像の形式と寸法を読み、オーバーレイを除いた RGB の差が 4 以内の画素が 99.99% 以上、最大差が 48 以下か判定する。PNG、`actions.log`、`rejected.log` を残す。

## 注意点

- PMM は同じディレクトリの `chain8_ik.pmx`、`morph4.pmx`、`chain8.pmx`、`chain8.pmd` を参照する。四つのファイルを読めない場合は入力不足として記録する。
- 参照画像があるのは `swing600-golden.pmm` の指定した四フレーム。通常版の `swing600.pmm` はカメラの向きとモデルの配置が異なる。
- シーンを描くには wgpu アダプターが必要。途中で終了した場合は、部分出力とエラーを同じ証拠ディレクトリに残す。
