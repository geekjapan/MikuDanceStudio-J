# 描画の比較と再計算

`run.py` は現在の Rust ソースを一時ディレクトリに複製し、対照用と計測用を別々にビルドする。
計測箇所の挿入前に位置が一意か、挿入を逆にたどると元のファイルに戻るかを確認する。
製品に計測用の機能や DLL 依存は追加しない。

**終了コード 0 は記録と比較結果を検査できたことを表す。**
画像の合否と旧版との差は `result.json` で確認する。
未知の差、欠落、余分な呼び出し、GPU のスキップ、計測による結果の変化はエラーになる。

## 実行方法

Python 3.12 と Rust 1.95.0 を使う。対象は x86-64。リポジトリのルートで実行し、
`--out` には作業ツリー外の未作成ディレクトリを指定する。
Cargo の依存関係を再利用するには `CARGO_TARGET_DIR` に専用ディレクトリの絶対パスを指定する。
未指定時は作業用の一時ディレクトリも終了時に削除する。

### Linux

CPU の検査には GPU が不要。GPU の検査には Vulkan と Mesa の llvmpipe を使う。
Ubuntu 24.04 の CI は `clang pkg-config libvulkan1 mesa-vulkan-drivers vulkan-tools` を用意する。

```bash
set -eu
tmp=$(mktemp -d)
rustup toolchain install 1.95.0 --profile minimal
python3 -I -B tools/renderer-replay/run.py cpu --out "$tmp/cpu"
flock "${TMPDIR:-/tmp}/mds-rust-test.lock" python3 -I -B tools/renderer-replay/run.py gpu --out "$tmp/gpu"
for mode in cpu gpu; do
  python3 -I -B -O tools/renderer-replay/run.py verify --out "$tmp/$mode"
  python3 -I -B tools/renderer-replay/test_run.py --evidence "$tmp/$mode"
done
```

### Windows

x64 MSVC、LLVM の `llvm-objdump`、DirectX End-User Runtimes (June 2010) の
x64 `d3dx9_43.dll` を使う。CI は `tools/ci/install-directx-runtime.ps1` で
配布元アーカイブの SHA-256 を検査してからインストールする。
ソースのチェックアウト時は `core.autocrlf=false` を使う。

```powershell
$out = Join-Path $env:TEMP ("mds-renderer-" + [guid]::NewGuid())
rustup toolchain install 1.95.0 --profile minimal
python -X utf8 -I -B tools/renderer-replay/run.py windows --out $out
if ($LASTEXITCODE) { throw "計測に失敗" }
python -X utf8 -I -B -O tools/renderer-replay/run.py verify --out $out
if ($LASTEXITCODE) { throw "再検証に失敗" }
python -X utf8 -I -B tools/renderer-replay/test_run.py --evidence $out
```

Linux で Windows 向けにビルドして比較する場合は、Wine が使える環境と
`x86_64-w64-mingw32-objdump`、MinGW-w64 のリンカーを準備する。
Wine の Z ドライブから作業ディレクトリを参照できることと、実物の x64 DLL が必要。
`WINEPREFIX` は D3D9 と Rust の実行に必要な Windows API が使える既存の 64 ビット環境にする。

```bash
rustup target add --toolchain 1.95.0 x86_64-pc-windows-gnu
WINEDLLOVERRIDES='d3dx9_43=n,b' xvfb-run -a -s '-screen 0 1280x960x24' \
  python3 -I -B tools/renderer-replay/run.py windows --wine "$WINE" --dll "$DLL" --out "$tmp/windows"
python3 -I -B -O tools/renderer-replay/run.py verify --out "$tmp/windows"
```

### 記録の読み方

`sha256.json` は比較に使ったソースと証跡ファイルの一覧を持つ。
`verify` は同じ版のチェックアウトと記録から入力、呼び出し順、値、画像、命令位置を再検査する。
既存の証跡を書き換えず、保存された実行ファイルも起動しない。
別の版や改行設定の異なる作業ツリーで照合すると、ファイルが異なるため停止する。
SHA-256 は変更の検出用であり、証跡を作成した主体の認証は行わない。

| 対象 | 記録する内容 | 比較先 |
| --- | --- | --- |
| `cpu` | 影候補の選択と順序 18 条件、5 メッシュ、3 行列 × 5 点、実行時の 5 演算 | 旧 C++ の呼び出し記録、D3DX 変換、過去の Windows ダンプ |
| `windows` | 上記と D3DX9 の実呼び出しを最適化 0・2 の対照用と計測用で取得 | 同一入力の変換前後、過去の D3DX 値、実際に消費したバイトと戻り値 |
| `gpu` | `golden2` の全 30 描画、各 8 サンプル、床の変更 2 条件 | 対照版、独立した Rust の再計算、13 枚の参照画像、旧 C++ の影・床記録 |

- `cpu` は `mds-accessory` の読み込み、変換、影の判定を呼び出す。
  旧モデル側の条件も `shadow.rs` で検査する。旧版の候補から選択する判定と、
  実際に GPU に送った描画の記録を分けて読む。
- `windows` は一時コピーした `tools/oracle/fx` の D3D9 デバイスを共用し、
  読み込み、FVF 274 への変換、法線生成、座標・同次座標の変換を Rust の FFI から実行する。
  HAL と NULLREF のどちらを使ったか記録する。DLL 自体は証跡に含めない。
  `census` は計測した命令位置から試験用 PE 内の直接分岐をたどる。
  間接分岐と例外テーブルに範囲のない関数は未解決として記録する。
  DLL 内の全経路や最適化後のデータフローの同等性は証明しない。
- `gpu` は `tools/renderer-sample-readback` の読み戻し・独立再計算器と
  PNG・マスク検査を再利用する。床を 2 倍に拡大した場合と最初の三角形の
  頂点順を反転した場合も別々に実行する。判定基準と参照 PNG は変更しない。

## 既知の差

- `selfshadow_30` の旧呼び出し列は床 A0、モデル M0、M1 の順。
  現在の計測では全 8 サンプルが M0、M1 の順で、床 A0 が欠ける。
  床のアップロード時に 4 頂点の X と Z がそれぞれ 1 ULP 異なる。
  旧版の未初期化の可能性がある UV は判定に使わない。
- `golden2` は 16 テスト中 13 件が成功し、`selfshadow_30`、`skin_0`、`skin_30` は失敗する。
  画素誤差 4 以下の割合 99.99% 以上、最大誤差 48 以下の既存判定で確認する。
  出力画像や 3 件の結果が変化した場合は実測の差を調べる。
- W が 1 と 3 の逆数は旧 Wine 環境で `3f800000` と `3eaaaaab`、
  Rust の固定表で `3f7fffff` と `3eaaaaaa`。各値は binary32 のビット列。
  床単体、単位行列、アフィン変換のダンプには旧 Wine 参照と 20、20、30 成分の差がある。
  `cube.x` と `frames.x` は既存の Windows ダンプを使う。
  実機で計測した逆数と命令単体の値は別々に記録し、差の原因を CPU と断定しない。

## 旧版の参照値

`oracle/` は x64 の旧版を MinGW-w64 と Wine で実行した結果から作成した。
D3DX9_43.dll の SHA-256 は `84b900dbd7fa978d6e0caee26fc54f2f61d92c9c75d10b35f00e3e82cd1d67b4`。

- `shadow.txt` は旧生成器の V1 入力と実行結果。`mutant.txt` は旧 C++ で
  アクセサリの呼び出しだけを除いた実行結果。対応するソースと入力の基点は
  `2210a280` と `2c40c287`。
- `geometry.json` は `2c40c287` の床の配置、材質、面、変換後の値。
  `native.json` は `77b3e431` の入力で変換前後に一致した位置、面、属性、材質数。
  `direct.txt` は旧 D3DX の 30 回の関数呼び出し。
  この計測では `LoadAccessoryObject` のメッシュ処理と実物の DLL を使用し、
  アプリ内のパス探索とテクスチャ画像の読み込みを省いた。
- `floor-*.x.txt` は旧アプリの `--mds-mesh-dump` を 2 回実行し一致した出力。

以前の MSVC 固定環境の生成手順と証跡形式を調べる場合は、当時のファイルを専用の作業ツリーで参照する。
`renderer-closure-census` は `b1d81447` を基点にした旧形式の検査に対応している。
現行の CI では旧 C++ の生成・コンパイルや旧 MSVC 用の全依存追跡は行わない。

```bash
legacy=$(mktemp -d)
git worktree add --detach "$legacy" 6574722bfbb6a6b38c7d17b40f74edc8c3b9fcc3
ls "$legacy"/.github/workflows/renderer-*.yml
python3 -B "$legacy/tools/renderer-floor-profile/run.py" --help
```

固定版の再計算器のパーサー試験は `3cf0711d` の Git オブジェクトを参照するため、
履歴のあるチェックアウトで `python3 -I -B tools/renderer-sample-readback/test_run.py` を実行する。
