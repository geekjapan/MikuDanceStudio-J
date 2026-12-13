# 旧 C++ ツールの再検証

## ソース変換と PMM の比較用コード

旧 Wave 3、4、5 の変換・調査用 Python スクリプト 11 本は、当時の C++ ソースを入力にする。
現行版の WAV 検査 `tools/wave_check/run.sh` は別のツールである。

次の手順は、変換スクリプトが入ったコミットのファイルを一時ディレクトリへ展開する。
`wave4a_make_verify.py` は変換前を `git show HEAD` から、変換後をディスクから読む。
一時リポジトリの HEAD だけを親コミットに設定する。履歴を保持するリポジトリのルートから Linux で実行する。

```sh
set -eu
release=b0b284c04ab3285d0201d7615d569fb0de333ab9
before=df3c9e3a871822fdf0f72c94e4cb07307d016231
tmp=$(mktemp -d)
git archive "$release" src include 'tools/wave[345]*.py' > "$tmp/source.tar"
tar -xf "$tmp/source.tar" -C "$tmp"
git init -q "$tmp"
git rev-parse --path-format=absolute --git-path objects > "$tmp/.git/objects/info/alternates"
git -C "$tmp" update-ref --no-deref HEAD "$before"
(
    cd "$tmp"
    python3 tools/wave4a_make_verify.py
    echo '4a8b10b780d763099dff0eb5e7e6452973bb6949478f3f6e9fcc24a825a798c3  build/wave4a/wave4a_verify.cpp' | sha256sum -c -
)
```

この手順で確認できるのは比較用コードの生成まで。変換処理のうち、特定の Windows パスや当時の未コミットの行位置を前提とするものは、その入力も別途必要になる。

## UI 一覧

[旧版から基準を再採取する](ui_inventory/README.md#旧版から基準を再採取する) の手順を使う。
現行の `python3 -I tools/ui_inventory/generate.py --check` では旧ソースを使わない。
