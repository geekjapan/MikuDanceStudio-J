# MikuDanceStudio-J

MikuMikuDance 9.32 の動作を目標にした Rust 製のデスクトップアニメーションエディター。ワークスペースは `rust/`、アプリは `rust/crates/mds-app/` にある。編集画面には egui、描画には wgpu、物理演算には Rust に移植した Bullet 2.75 を使う。

## ビルドと検証

- `rust/` で `cargo build --release --locked -p mds-app` を実行する。Windows は `target/release/mds-app.exe`、Linux と macOS は `target/release/mds-app` を起動する。依存関係は [README](README.md#ソースからのビルド) を参照。
- PMM の別名保存、表示言語、PNG 連番、MME の動作は [画面と書き出しの検証手順](.claude/skills/verify-mikudancestudio/SKILL.md) を参照。比較基準と残る差は [Rust 版の比較試験](docs/RUST_TEST_PARITY.md) と [MME の比較試験](docs/RUST_MME_TEST_PARITY.md) にある。

## 使用言語

ユーザーへの回答・進捗報告と、このリポジトリで新規作成するスキル・検証手順は日本語で書く。コマンド、識別子、画面上のラベル、ログの引用には原文を使う。

## コミット規約（必須）

- コミットメッセージに `Co-Authored-By: Claude` を含む AI の署名やトレーラーを付けない。過去の該当トレーラーは 2026 年 9 月にすべて削除済み。

## コード検索ツール

- **Serena** の MCP はリポジトリのルートで起動する。`.serena/project.yml` の言語サーバー設定は現在 `cpp`。Rust の参照を追うには `rust-analyzer` や `rg` を使う。
- **CodeGraph** の索引は `.codegraph/` に置く。データベースはコミットしない。クローン直後に `codegraph init .`、変更後に `codegraph sync .` を実行する。
- **Graphify** の `graphify-out/graph.json` と `GRAPH_REPORT.md` はリポジトリで管理する。更新にはローカルの AST のみを使い、LLM を呼び出さない。前の索引に重ねると誤った辺が入るため、先に `graphify-out/` を消す。報告書の題名はフォルダー名になるので、`MikuDanceStudio-J` という名前のフォルダーで実行する。
  `rm -rf graphify-out && graphify extract . --code-only && graphify cluster-only . --no-label --no-viz`
