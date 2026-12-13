# Rust 版の実装と旧版との比較

現在のエントリーポイントは [mds-app](../rust/crates/mds-app/src/main.rs)。
旧版の参照先は `71cb2391e22196c7fa140c9230370c2a2ccca512`。
この時点では 349 本の .cpp、269 本の .h と .hpp、5 本の .inc があった。
下表は機能ごとの移行先を示す。旧版との一致度は各比較記録を参照する。

| 旧ディレクトリ | Rust の実装（rust/crates 以下） | 主な確認方法 |
| --- | --- | --- |
| src/main、app、window、features | mds-app、mds-doc、mds-edit、mds-ops | [UI 入力](RUST_UI_EVENTS.md)、[フレーム状態](RUST_FRAME_STATE.md)、[操作一覧](../tools/ui_inventory/inventory.tsv) |
| src/io、include/mikudancestudio のファイル配置 | mds-formats、mds-vsq、mds-doc、mds-accessory | [文字変換](RUST_CHARSET.md)、保存と再読込、異常入力 |
| src/math、model、骨とモーションの構造体 | mds-crtmath、mds-math、mds-pose、mds-scene、mds-skin、mds-kinect | [シーク](RUST_MODEL_SEEK.md)、[演算](../tools/oracle/math.md)、ポーズと変形の記録 |
| src/physics、recipes/bullet275 | mds-physics、mds-bullet-core、mds-bullet、mds-bullet-sys | [物理の比較](../tools/bullet-replay/README.md)、ワールドと関節、C ABI |
| src/render、Direct3D のラッパー | mds-render、mds-image、mds-d3d9 | [旧描画の比較と再計算](../tools/renderer-replay/README.md)、golden2 |
| src/exports、third_party/mmeffect | mds-fx、mds-mme、mds-mmert、mds-shader、mds-vkd3d | [MME の試験対応表](RUST_MME_TEST_PARITY.md)、エフェクトの計画と描画 |
| src/media、mmdxshow | mds-media、mds-app | [背景画像](RUST_BACKGROUND_PICTURES.md)、[WAV](RUST_WAV_PLAYBACK.md)、AVI のストリーム選択と出力の読み戻し |
| src/tools、tests | mds-trace、mds-app、各クレートの tests、tools/oracle | [スクリプト](RUST_SCRIPT_PARITY.md)、[試験対応表](RUST_TEST_PARITY.md)、Windows の DLL 検査 |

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
mds-bullet-sys の 2 枚のヘッダーは外部の C 呼び出し元向けの宣言。
シェーダーの検証用ヘッダーがある場合も個別に C11 のヘッダーとして構文検査する。
製品は Rust の物理コアを直接使う。Bullet のライセンスは配布物に残す。
vkd3d-shader は C の共有ライブラリで、検証用の C2Rust の実験とは独立している。

## 旧版を調べる場合

旧 Windows ビルド、Conan レシピ、レイアウト生成器、リソース生成用の補助スクリプト、
旧 C++ 試験を参照する場合は、履歴を含むクローンで次を実行する。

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
