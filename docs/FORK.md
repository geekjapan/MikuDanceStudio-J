# MikuDanceStudio-J について

MikuDanceStudio-J は [jstzwj/MikuDanceStudio](https://github.com/jstzwj/MikuDanceStudio) のフォークです。
上流は MikuMikuDance v9.32 を動作レベルで移植するプロジェクトです。
このフォークは上流のコードをそのまま受け継ぎ、不具合の修正、検証ツール、Rust への移行作業を加えています。

## 上流との関係

| ブランチ | 中身 |
|---|---|
| `main` | 上流 `main` の `2fd98d4`（2026-10-25、VERSION 10.06）を取り込み、このフォークの変更を足したもの |
| `next` | 上流 `next` と同じ。2026-10-25 時点でどちらも `9ef4817` |
| `rm-2-l1-trace` | RM-2 の C++ L1 トレース。上流 `next` が土台なので `main` には入れていません |

上流を取り込む手順は次のとおりです。

```sh
git remote add upstream https://github.com/jstzwj/MikuDanceStudio.git
git fetch upstream
git merge upstream/main
```

取り込むときは次の 2 点に注意してください。

- 上流は `src/` と `include/` を clang-format 23.1.0 で整形しています（[FORMATTING.md](FORMATTING.md)）。このフォークが変えた C++ も同じ形式に保ち、取り込み後に `python scripts/format_sources.py --check` を通してください。衝突したファイルは、両側を上流の `.clang-format` で整形してから 3-way マージすると、整形差分に埋もれずに解決できます。
- keyframe pool 検証の対象ファイルが変わったら、`tools/keypool_check/run.sh` を実行してください。そのうえで [verify-keyframe-pool](../.claude/skills/verify-keyframe-pool/SKILL.md) の手順に従って、同期コミットを進めます。

## このフォークで加えたもの

| 内容 | 場所 | 状態 |
|---|---|---|
| keyframe 登録が track の先頭レコードを奪う不具合と、プール末尾の範囲外読み出しの修正 | `src/model/keyframe_common.hpp`、`key_registrars.cpp`、`model_keyframe_edit.cpp` | `main`（`eb6a174`） |
| keyframe pool の有界検証 | `tools/keypool_check/`、`.claude/skills/verify-keyframe-pool/` | `main` |
| Serena、CodeGraph、Graphify の設定 | `.serena/`、`graphify-out/`、`AGENTS.md` | `main` |
| Rust 移行 wave 1 の計画と試作の記録 | [RUST_MIGRATION_PLAN.md](RUST_MIGRATION_PLAN.md)、[prototypes/](prototypes/) | `main`（[PR #1](https://github.com/geekjapan/MikuDanceStudio-J/pull/1)） |
| Rust 移行 RM-1 から RM-9 | `rust/`、`tests/fixtures/rust/`、`tools/fixtures/`、`tools/oracle/`、`tools/rust/`、`tools/vkd3d/` `main`（[PR #2](https://github.com/geekjapan/MikuDanceStudio-J/pull/2)、#4 から #10。RM-2 の [PR #3](https://github.com/geekjapan/MikuDanceStudio-J/pull/3) は `next` 向け） |
| 日本語ロケールの Windows でビルドできるようにする MSVC の `/utf-8` | `CMakeLists.txt` | `main`（[PR #15](https://github.com/geekjapan/MikuDanceStudio-J/pull/15)） |
| vkd3d-shader の不具合 2 件 | [#11](https://github.com/geekjapan/MikuDanceStudio-J/issues/11)、[#12](https://github.com/geekjapan/MikuDanceStudio-J/issues/12) | 上流への報告は保留 |

## ドキュメント

| 文書 | 内容 | 由来 |
|---|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | 子システムの境界と、意図して残している差異 | 上流 |
| [PORTING_STATUS.md](PORTING_STATUS.md) | 移植と検証の状態 | 上流 |
| [X64_RECONSTRUCTION.md](X64_RECONSTRUCTION.md) | 参照バイナリと証拠の扱い | 上流 |
| [README.md](README.md) | 文書の索引 | 上流 |
| [FORMATTING.md](FORMATTING.md) | C++ の整形規則 | 上流 |
| [archive/alignment_worklog_2026-09_10.md](archive/alignment_worklog_2026-09_10.md) | 対照作業の記録 | 上流、このフォークが追記 |
| [RELEASES.md](RELEASES.md) | 版番号とリリース手順 | 上流 |
| [reconstruction/](reconstruction/) | 旧 x86 の台帳 | 上流 |
| [RUST_MIGRATION_PLAN.md](RUST_MIGRATION_PLAN.md) | Rust 移行の計画 | このフォーク |
| [prototypes/](prototypes/) | Bullet と MME の試作の記録 | このフォーク |

上流の文書は主に中国語です。このフォークで足した文書は英語か日本語です。

## 版番号とリリース

`VERSION` は上流の版に合わせます（現在 10.06）。このフォーク独自の版番号は付けません。

GitHub Actions の [Rust packages](../.github/workflows/rust-package.yml) は PR で Windows x64・Linux x64・macOS arm64 の配布物を検証します。
[Windows release](../.github/workflows/release.yml) は `v*` タグまたは既存タグを指定した手動実行で Windows x64 の配布物を扱います。このフォークではリリース用のタグを作成・送信せず、公開もしません。詳細は [RELEASES.md](RELEASES.md) にあります。

## 公開の方針

このフォークは、原則として原作者の意向に従い、その意向を明示します。
原作者とは、MikuMikuDance の作者である樋口優さんと、上流の作者である jstzwj さんです。
そのうえで、コミュニティへの寄与のために、このフォークを OSS として公開します。

- 原作者と上流の名前と出典を明記します。
- 万が一問題があれば、誠実に解決を図ります。該当する部分の修正や公開の停止も含めて対応します。
- 問題のご指摘は [Issues](https://github.com/geekjapan/MikuDanceStudio-J/issues) にお寄せください。

## ライセンス

このフォーク独自の部分は MIT ライセンスです。下表で別のライセンスを明記した部分を除き、それ以外の部分は、上流の権利が明確になるまで「ライセンス保留」です。

| 範囲 | ライセンス |
|---|---|
| 下の行に挙げたもの以外のすべて。上流から受け継いだコード、それを変更したコード、上流の C++ を移植した `rust/crates/mds-formats`、`mds-scene`、`mds-edit`、`mds-pose` を含みます | ライセンス保留 |
| `rust/`（上の 4 crate と `mds-crtmath`、`mds-bullet`、`mds-bullet-core`、`mds-bullet-sys`、`mds-vkd3d` を除く）、`tools/fixtures/`、`tools/oracle/`、`tools/orchestrate/`、`tools/package/`、`tools/rust/`、`tools/vkd3d/`、`tools/windows/`、`tests/fixtures/rust/`、`docs/FORK.md`、`docs/PACKAGING.md`、`licenses/` のこのフォーク独自の文書と生成用メタデータ（第三者の文書とライセンス保留部分を除く）、`docs/RUST_MIGRATION_PLAN.md`、`docs/RUST_WAVE2_PLAN.md`、`docs/prototypes/` | [MIT](../LICENSE-MIT) |
| `rust/crates/mds-vkd3d`、`tools/vkd3d-rust-checksum/`、`tests/fixtures/vkd3d-rust-checksum/`。vkd3d 2.1 の checksum 実装の翻訳と検証です。著作権表示と全文は crate 内にあります | [LGPL-2.1-or-later](../rust/crates/mds-vkd3d/LICENSE) |
| `rust/crates/mds-bullet`。独自 wrapper は MIT、`src/core/` の変更済み Bullet 翻訳は保持した Zlib 表示に従います。形状のローカル慣性パッチの来歴は引き続き監査中です | MIT AND Zlib |
| `rust/crates/mds-bullet-sys`。Rust の物理演算を C から使う互換インターフェイス | MIT AND Zlib |
| `rust/crates/mds-bullet-core`。配布する Rust 版の物理演算で使う Bullet 2.75 の翻訳。表記は [Cargo.toml](../rust/crates/mds-bullet-core/Cargo.toml) に従います | Zlib |
| `rust/crates/mds-crtmath`。AMD AOCL-LibM（BSD-3-Clause）の翻訳を含み、AMD の表示は crate の README にあります | MIT AND BSD-3-Clause |

[LICENSE](../LICENSE) は上流のファイルを、文面を変えずにそのまま残しています。
パッケージに含める依存ライセンス文書と未入手の全文は [PACKAGING.md](PACKAGING.md) に記録しています。`dispatch 0.2.0` は MIT と宣言していますが、パッケージにも公開リポジトリにもライセンス全文が見つかっていません。`licenses/fetched/dispatch-0.2.0/NOTE` はその欠落を記録するもので、全文の代用やライセンス確認完了を意味しません。
MIT の crate は、それぞれの `Cargo.toml` にもライセンスを書いてあります。ライセンス保留の crate は `license` 欄を空けています。
`mds-bullet-sys` は Rust で実装した C 互換層です。配布する `mds-app` の物理演算は `mds-physics` から `mds-bullet-core` を呼び出し、ネイティブの Bullet はリンクしません（[PACKAGING.md](PACKAGING.md)）。
`mds-bullet/src/core/mod.rs` に変更済み翻訳である旨と完全な Zlib 表示を保持しています。`mds-bullet-core` はこの翻訳を共有しています。
数学・自由落下 body・時刻管理の pilot が使う演算は、公式 Bullet 2.75 アーカイブ（SHA-256 `0ebae4b2afabcd493d5878efb4582f3dda82e2088b3ca18d6ec6aeb0ef69329d`）の非 x86 分岐と比較しています。これは MMD 固有の未確認アセンブリの翻訳という意味ではありません。
追加した数学演算（solver SSE dot を含む）と形状の慣性計算には vendored ローカルパッチが含まれ、その来歴と未移植の vendored 範囲の監査は未完了です。この比較でそれらの権利関係が確定したとは扱いません。`mds-vkd3d` は vkd3d-shader の checksum 実装を Rust に移植しています。これは部分的な移植です。完全な Rust 置き換えは必須であり、完了するまでは現在のパッケージに LGPL の native vkd3d-shader が含まれます（[PACKAGING.md](PACKAGING.md)）。

### MIT の範囲の書き方

上流のコードは、MikuMikuDance の実行ファイルを解析して再構成したものです。
MIT の範囲には、上流のコードを写したものも移植したものも入れません。
新しく書くときに参照してよいのは、公開されている仕様と文書、fixture、上流のプログラムが出力したトレース、形式や手順を文章で書いた仕様書だけです。
同じ動作かどうかは、トレースを比べて確かめます。
`mds-formats` と `mds-scene` は上流の C++ を読んで移植したので、ライセンス保留の範囲に置いています。MIT の範囲で書き直す計画は、[RUST_MIGRATION_PLAN.md](RUST_MIGRATION_PLAN.md) の Licensing 節にあります。

### 上流の部分

上流の LICENSE は、MikuMikuDance の readme と同じ条項だと書いています。
しかし確認できた MikuMikuDance の readme（v2.02 日本語版と v9.32 x64 英語版）には、販売の禁止や改変版の再配布の禁止にあたる記述がありません。
両方の readme にあるのは、作った画像や動画の公開に許可は要らないことと、免責です。v2.02 にはさらに、権利者から申し立てがあればツールの公開をやめる場合がある、とあります。
問題となる条文については、上流の作者に [jstzwj/MikuDanceStudio#1](https://github.com/jstzwj/MikuDanceStudio/issues/1) で問い合わせ、2026-10-25 に作者の jstzwj さんから回答を得ました。

- 第 4 条は公開フォークを妨げない。改変したソースの無償公開と、自前のビルドの配布を認める。
- 条項は元の MikuMikuDance のライセンスを、そのまま写したもの。
- 樋口優氏の考えは知らない。jstzwj さんが書いたコードと、それを移植した Rust コードの改変と配布には異存がない。
- コミュニティがオープンソースとして開発と配布を続けることに異存はない。LICENSE は後日更新して明確にする。

このため、このフォークの公開と配布は続けます。ただし具体的なライセンスはまだ示されていないので、上流の LICENSE が更新されるまで、上流から受け継いだ部分と移植した部分は「ライセンス保留」のままにします。
上流の部分の権利が明確になれば、上流の部分も含めて OSS として公開することを目指しています。

MIT ライセンスは、MikuMikuDance 本体の権利や、モデル、モーションなどのデータの権利を与えるものではありません。
