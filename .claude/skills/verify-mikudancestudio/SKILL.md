---
name: verify-mikudancestudio
description: Rust 版 MikuDanceStudio-J の mds-app をユーザーと同じ操作で検証する。Windows での PMM 別名保存と再読込、Linux での表示言語切替、PNG 連番、MME の GIF テクスチャ、AI エージェント向けの CLI・MCP・API の変更後に使う。
---

# MikuDanceStudio-J の動作検証

[機能マップ](features/README.md)から変更した機能を選ぶ。画面操作には `mds-app` の編集画面、PNG 書き出しには `--frame-dump` を使う。GUI 試験では操作前後の画面と保存結果を確認する。内部のテストコマンドだけで画面操作の合格を判定しない。

## 実行ファイルの選択

- [Windows で PMM を別名保存する](windows.md)場合は、同ページの PowerShell 手順に進む。`mds-app.exe` のあるフォルダーにモデルを配置する必要はない。
- Linux の試験は以下の Bash 手順をリポジトリ直下で実行する。必要な OS パッケージは [README](../../../README.md#ソースからのビルド) を参照。
- 作業中のアプリ変更を試すなら作業ツリーからビルドする。CI 成果物なら実行元の `head_sha` と検証対象を照合する。MME には vkd3d-shader が必要なので [配布パッケージ](../../../docs/PACKAGING.md) をフォルダーごと展開するか、[GIF の手順](features/animated-texture.md)に従ってライブラリを用意する。

## Linux の準備

ビルドする場合は `rust/rust-toolchain.toml` が適用されるよう `rust/` で実行する。配布物や CI 成果物を使う場合はビルドを省き、`MDS_APP` に展開した実行ファイルの絶対パスを指定する。

```bash
(cd rust && cargo build --release --locked -p mds-app)
export MDS_APP="$PWD/rust/target/release/mds-app"
```

`CARGO_TARGET_DIR` や `--target` を指定した場合は出力パスを読み替える。次のブロックで今回の証拠ディレクトリを作り、同じシェルで目的の手順へ進む。

```bash
set -euo pipefail
test -x "${MDS_APP:?}"
export MDS_SKILL="$PWD/.claude/skills/verify-mikudancestudio"
mkdir -p out/verification
MDS_EVIDENCE=$(mktemp -d "$PWD/out/verification/run-XXXXXXXX")
export MDS_EVIDENCE
git rev-parse HEAD > "$MDS_EVIDENCE/checkout.txt"
sha256sum "$MDS_APP" > "$MDS_EVIDENCE/executable.sha256"
printf '証拠の保存先 %s\n' "$MDS_EVIDENCE"
```

- [表示言語の切替](features/language.md)では専用の Xvfb でアプリを起動する。既存のデスクトップにはクリックを送らない。
- [フレームの PNG 書き出し](features/frame-export.md)では同梱の PMM と参照画像を使い、逆順入力の失敗も確認する。
- [MME の GIF テクスチャ](features/animated-texture.md)では EMM、FX、GIF を一時ディレクトリに用意し、コマごとの画素を比較する。
- [AI エージェントからの操作](features/agent-api.md)では `--agent` で編集と保存を行い、別のプロセスで開き直す。専用の Xvfb で開いた画面にもつなぐ。

## 結果の記録

OS、実行ファイル、対象コミット、操作、出力先、判定根拠を残す。必要な素材、表示環境、ライブラリが欠けた場合は、止まった手順と理由を `pending` として記録する。実行できた試験と区別し、失敗時のログや部分出力も残す。終了時には自分が起動したプロセスと一時コピーだけを片付ける。
