# Rust 版の実装と旧版との比較

現在のエントリーポイントは [mds-app](../rust/crates/mds-app/src/main.rs)。
移植前の比較元は `56cc6c796272808e8809561d6136970d29e25cea`。
以前の集計に使った `71cb2391` の時点で既に移行していた試験や補助ツールも含めた。
拡張子別の集計には C 呼び出し用の宣言や試験専用のスタブも含まれる。

| ディレクトリ | .cpp | .h | .hpp | .inc |
| --- | ---: | ---: | ---: | ---: |
| src | 151 | 0 | 22 | 5 |
| include | 0 | 2 | 33 | 0 |
| recipes/bullet275 | 121 | 180 | 0 | 0 |
| third_party/mmeffect | 23 | 27 | 0 | 0 |
| tools | 48 | 19 | 17 | 0 |
| tests | 54 | 0 | 3 | 0 |
| rust/crates | 6 | 8 | 3 | 0 |
| docs/prototypes | 1 | 1 | 0 | 0 |
| 合計 | 404 | 237 | 78 | 5 |

各領域の移行先と検証方法を以下に示す。各試験の比較元は採取時のコミットに固定している。

| 旧ディレクトリ | Rust の実装（rust/crates 以下） | 主な確認方法 |
| --- | --- | --- |
| src/main、app、window、features | mds-app、mds-doc、mds-edit、mds-ops | [UI 入力](RUST_UI_EVENTS.md)、[フレーム状態](RUST_FRAME_STATE.md)、[操作一覧](../tools/ui_inventory/inventory.tsv) |
| src/io、include/mikudancestudio のファイル配置 | mds-formats、mds-vsq、mds-doc、mds-accessory | [文字変換](RUST_CHARSET.md)、保存と再読込、異常入力 |
| src/math、model、骨とモーションの構造体 | mds-crtmath、mds-math、mds-pose、mds-scene、mds-skin、mds-kinect | [シーク](RUST_MODEL_SEEK.md)、[演算](../tools/oracle/math.md)、ポーズと変形の記録 |
| src/physics、recipes/bullet275 | mds-physics、mds-bullet-core、mds-bullet、mds-bullet-sys | [物理の比較](../tools/bullet-replay/README.md)、[Bullet の対応表](../rust/crates/mds-bullet-core/PORTING.md)、ワールドと関節、C ABI |
| src/render、Direct3D のラッパー | mds-render、mds-image、mds-d3d9 | [旧描画の比較と再計算](../tools/renderer-replay/README.md)、golden2 |
| src/exports、third_party/mmeffect | mds-fx、mds-mme、mds-mmert、mds-shader、mds-vkd3d | [MME の試験対応表](RUST_MME_TEST_PARITY.md)、エフェクトの計画と描画 |
| src/media、mmdxshow | mds-media、mds-app | [背景画像](RUST_BACKGROUND_PICTURES.md)、[WAV](RUST_WAV_PLAYBACK.md)、AVI のストリーム選択と出力の読み戻し |
| src/tools、tests | mds-trace、mds-app、各クレートの tests、tools/oracle | [スクリプト](RUST_SCRIPT_PARITY.md)、[試験対応表](RUST_TEST_PARITY.md)、Windows の DLL 検査 |
| rust/crates 内の旧 C++ 試験とラッパー | mds-bullet-sys、mds-kinect、mds-scene | handles、pose_oracle、l1_parity |
| docs/prototypes/p1-bullet | docs/prototypes/p1-bullet/rs | [スカラー再生](prototypes/p1-bullet/rs/tests/trace.rs) |
| tools の比較プログラム | tools/bullet-replay、tools/renderer-replay、tools/oracle、各形式の検査 | 旧版の記録との照合、[当時の比較ツール](../tools/legacy-tools.md) |

旧版の一覧は履歴を含むクローンで再集計できる。

```sh
git ls-tree -r --name-only 56cc6c796272808e8809561d6136970d29e25cea |
  awk -F '[/.]' '$NF ~ /^(cpp|h|hpp|inc)$/ {print $1, $NF}' | sort | uniq -c
```

## 検査

Git 作業ツリーのルートから実行する。描画試験には Vulkan、コーパスと vkd3d-shader が必要。
Linux の準備手順と環境変数は [CI](../.github/workflows/ci.yml) にある。

```sh
set -eu
out=$(mktemp -d)
rustc +1.95.0 --edition 2021 tools/rust/check_sources.rs -o "$out/check-sources"
"$out/check-sources"
git ls-files -z -- '*.h' | xargs -0 -r clang -Irust/ports/vkd3d-shader/include -std=c11 -Wall -Werror -pedantic-errors -x c-header -fsyntax-only
python3 -I tools/ui_inventory/generate.py --check
CXX=false bash tools/rust/check.sh
```

ソース検査は Git のインデックスを対象とする。拡張子とビルド設定名だけでは、
生成コードや実行時の互換性は判定できない。CI は各ホストで Cargo からビルドする。
mds-bullet-sys の `mds_bt.h`、`mds_mmd.h`、`Bullet-C-Api.h` は外部の C 呼び出し元向けの宣言。
シェーダーの検証用ヘッダーがある場合も個別に C11 のヘッダーとして構文検査する。
製品は Rust の物理コアを直接使う。Bullet のライセンスは配布物に残す。
製品に同梱する vkd3d-shader は C の共有ライブラリ。Linux GNU で比較に使う [Rust 版](../rust/ports/vkd3d-shader/README.md)は x86-64 と ARM64 が対象。

## 旧版を調べる場合

描画検証を移した時点の `71cb2391` には旧 Windows ビルド、Conan レシピ、レイアウト生成器、リソース生成用の補助スクリプト、
旧 C++ 試験が残っている。履歴を含むクローンで次を実行する。

```sh
base=71cb2391e22196c7fa140c9230370c2a2ccca512
git show "$base:tools/windows/build.ps1"
git ls-tree -r --name-only "$base" -- src include recipes tests third_party
```

旧サンプル読み戻しと中心位置の比較実験では、収集時のコードと入力を固定している。
旧版を再コンパイルする収集処理は上記の履歴に残し、現行版は実測結果の検査と
Rust での GPU 再生を行う。中心位置の再採取には上記コミットの
`.github/workflows/renderer-msaa-center-probe.yml`、サンプルの再採取には
[描画検証手順](../tools/renderer-replay/README.md) に記した当時の版を使う。

## 互換性の範囲

- 旧バイナリのメモリ配置、Win32 のウィンドウハンドル、DirectShow フィルターの COM 登録、
  Exp 関数の外部 DLL 向け呼び出し規約を Rust アプリの API として提供しない。
  MME の呼び出しはプロセス内で処理する。
- 動画は非圧縮 AVI と Motion JPEG の読み込み、非圧縮 AVI と PNG 連番の出力を検証する。
  OS に追加した任意のコーデックと 3D Vision はこの経路には含まれない。
- UI 一覧は操作の処理先を示す。旧版との動作差や未検証の条件は比較記録に記す。描画には画素差、物理と外部親の保存には
  浮動小数点の差が残る。検査の通過だけで全機能の互換性を判断しない。
