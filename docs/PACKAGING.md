# Rust 版 mds-app の梱包と検証

[配布用ワークフロー](../.github/workflows/rust-package.yml) は PR で Windows x64、Linux x64、macOS arm64 を検証します。PR から GitHub Release は作成しません。既存タグと Windows x64 の配布物の扱いは [RELEASES.md](RELEASES.md) にあります。

| 環境 | `--target` | Rust のターゲット | 通常のアーカイブ名 |
|---|---|---|---|
| Windows x64 | `windows-x64` | `x86_64-pc-windows-msvc` | `mds-app-<VERSION>-<commit>-windows-x86_64.zip` |
| Linux x64 | `linux-amd64` | `x86_64-unknown-linux-gnu` | `mds-app-<VERSION>-<commit>-linux-amd64.tar.gz` |
| Linux arm64（ローカル） | `linux-arm64` | `aarch64-unknown-linux-gnu` | `mds-app-<VERSION>-<commit>-linux-arm64.tar.gz` |
| macOS arm64 | `macos` | `aarch64-apple-darwin` | `mds-app-<VERSION>-<commit>-macos.tar.gz` |

## 同梱物と実行環境

各アーカイブには同じ名前のトップフォルダーが 1 つあり、隣に `.sha256` ファイルが生成されます。全体を展開し、フォルダー内の `mds-app`（Windows では `mds-app.exe`）を起動します。実行ファイルはシステムフォントを使います。リポジトリの `res/` やテスト用 PMM は不要です。

- 物理演算は `mds-physics` から Rust の `mds-bullet-core` を使います。アプリの通常依存・ビルド依存に `mds-bullet-sys` は含まれません。
- MME 用に [tools/vkd3d/build.sh](../tools/vkd3d/build.sh) でパッチを適用したネイティブ版 vkd3d-shader 2.1 を同梱します。`MDS_VKD3D_LIB` が未設定なら実行ファイルの隣から読み込みます。
- Windows は Windows 10 以降と DirectX 12 対応アダプターを想定します。MSVC の C ランタイムは静的リンクです。`libvkd3d-shader-1.dll` と `licenses/mingw-runtime/dlls.tsv` に記載した `libgcc_s_seh-1.dll` を同梱します。`dxopenni` 機能を有効にした実行ファイルを使い、Kinect 用の `Data/DxOpenNI.dll` は必要な場合に別途用意します。
- Linux のコンテナ版は Debian 12（glibc 2.36）でビルドします。`libvkd3d-shader.so.1` を同梱します。ALSA、`libwayland-client0`、Vulkan ローダーとドライバーが必要です。エディターのウィンドウには X11 または Wayland の実行環境も必要です。
- macOS は Apple silicon、macOS 11 以降と Metal 対応環境を想定します。`libvkd3d-shader.1.dylib` を同梱します。配布用の署名と公証は行いません。
- `README.txt` に起動例、対象環境、コミットを記録します。`VERSION`、`LICENSE`、`LICENSE-MIT`、`README.md`、`PACKAGING.md`、`RELEASES.md`、[AGENT_API.md](AGENT_API.md)、`licenses/` も同梱します。

## ローカルでのビルド

リポジトリのルートから実行します。Git、Python 3、rustup と `rust/rust-toolchain.toml` 指定のツールチェーンを使用します。ライセンス検査では Rust の文書が必要です。Windows 用 DLL と Linux 版の標準ビルドには Docker、macOS 版には Xcode のコマンドラインツールと Bison 3 以上が必要です。

```sh
(cd rust && rustup show active-toolchain && rustup component add rust-docs)
export MDS_PACKAGE_OUT="/tmp/mds-package"
export MDS_VKD3D_OUT="$MDS_PACKAGE_OUT/vkd3d"
bash tools/package/package.sh linux-amd64
```

Linux arm64 は `linux-arm64`、Mac 上の macOS 版は `macos` を指定します。macOS では Xcode のコマンドラインツールと Bison 3 以上を使用します。Perl の JSON モジュールがない場合は、ビルド中に JSON 4.10 の SHA-256 を照合して作業フォルダーに展開します。

Linux ホストで既に同じターゲットの vkd3d-shader、適用パッチの記録（`share/vkd3d/patches/`）、ソースアーカイブがある場合は `bash tools/package/package.sh linux-amd64 --native` でホストの Rust を使えます。ビルドには Clang、pkg-config、ALSA、libudev、Wayland の開発用パッケージを用意します。ネイティブビルドで必要な glibc はホスト環境に依存します。

Windows 版の DLL は Linux などの Docker ホストで `bash tools/vkd3d/build.sh windows` を実行して用意します。生成した `$MDS_VKD3D_OUT/windows/bin/*.dll` を Windows ホストの `out/vkd3d` に置き、MSVC x64 ツールチェーンと Python を使える PowerShell から実行します。既定機能と `dxopenni` 付きの両方をビルドし、後者を梱包します。

```powershell
./tools/package/package.ps1 -Root "$PWD" -Vkd3d out/vkd3d -Out out/package
$zip = Get-ChildItem out/package -Filter '*.zip' -File
python -I tools/package/smoke.py $zip.FullName --target windows-x64
```

[tools/windows/README.md](../tools/windows/README.md) の専用 Windows ホストを使用する場合は、従来の `tools/package/package-windows.sh` も利用できます。このスクリプトは SSH でコミット済みのソースを送り、リモートの作業ツリーを更新します。`-DedicatedHost` は専用ホストの `tools/windows/env.ps1` を読み込み、両ビルドの DLL 依存関係も `dumpbin /dependents` で記録します。

## 展開後の検証

`tools/package/smoke.py` はアーカイブと `.sha256` を、ビルド元と同じコミットのチェックアウトで検証します。次は Linux x64 の例です。

```sh
python3 -I tools/package/smoke.py "$MDS_PACKAGE_OUT"/*-linux-amd64.tar.gz --target linux-amd64
```

1. SHA-256、アーカイブ名、同梱文書と実行ファイル、全ライブラリの CPU 種別を照合します。重複、余分なファイル、ディレクトリ外へのパス、リンクを拒否します。
2. 空のディレクトリに展開し、別の作業ディレクトリから同梱アプリを起動します。`MDS_VKD3D_LIB` と `MDS_FRAME_DUMP_PICTURE_VIEWPORT` は引き継ぎません。
3. `--mds-trace` で `swing600.pmm` の 600 フレームを出力し、`tests/fixtures/rust/l2/swing600-600.trace` と照合します。不正なフレーム数で前の出力が残ることも確かめます。
4. `--mds-mesh-dump` でテキスト形式とバイナリ形式の X ファイルを読み、`accessory/dump/` の記録と照合します。
5. `mmegold/anime.pmm` の MME トレースを 2 フレーム生成します。検証用コピーのシェーダーライブラリを一時的に外し、起動したアプリが読み込み失敗を返して既存の出力を保護することを確認します。
6. `--frame-dump` で `swing600-golden.pmm` の 0、150、300、599 フレームを出力します。`compare.py` が地面線とボーン軸を除外し、RGB の最大差が 4 以内の画素が 99.99% 以上、全画素の最大差が 48 以内であることを確認します。`--mds-frame-dump` では MME の 0、3 フレームを PNG として読み戻します。
7. `--mds-msaa-probe`、`--mds-edge-probe`、`--mds-ground-probe` のレポートを `golden2/` の記録と照合します。`--mds-frame-dump-4096` では `selfshadow.pmm` の 0、30 フレームを描画して読み戻します。セルフシャドウのない `groundshadow.pmm` では、先頭の PNG を書いた後に終了コード 1 で停止し、次の PNG は存在しないことを確かめます。
8. 同梱の [AGENT_API.md](AGENT_API.md) から例を取り出し、文書が使う 2 つのフォルダー名だけを置き換えて、そのまま実行します（`tools/package/agent_examples.py`）。素材は `chain8.pmx` とそのモーションの複製です。Linux と macOS では `--agent run`、`read`、`export`、`api` の例、Windows では Windows PowerShell と PowerShell 7 の例を使います。登録の例の引数で MCP サーバーを起動し、文書の JSON で開く、編集、保存を行います。どちらも、保存した PMM を別のプロセスの `--agent read` で開き直し、モデル、ボーンのキー、カメラのキーの値を照合します。macOS では先に全ファイルへ隔離属性を付け、文書のコマンドで外してから起動します。`--gui` では `--agent-listen` の画面を開き、`--live` の例も実行します。例のパスは引用符で囲んでいないので、一時フォルダー（`TMPDIR`、Windows は `TEMP`）のパスに空白やシェルの記号があると、理由を表示して止まります。
9. `--mds-script` で構文エラー時にファイルを保存しないことを確認します。続いて `script2/multiply-camera.txt` のカメラ編集を実行し、PMM、VMD、自動生成の EMM、保存ステップと SHA-256 を記録した `manifest.tsv` を Windows 版の記録と照合します。EMM は実行ファイルのあるディレクトリの絶対パスだけを置換します。スクリプト内の相対入力は実行ファイルがある場所を基準にします。出力先ディレクトリは事前に作成します。

Linux CI は Vulkan のソフトウェア描画を使える状態にし、PNG 検査と GUI での保存・再読込を必須とします。以下の手順で仮想画面にエディターを開き、再生後の画面を PNG に、シーンを別の PMM に保存します。窓の内寸は 1280×720 ポイントです。撮影時の表示倍率に応じて PNG の寸法を照合します（1 倍で 1280×720 画素、2 倍で 2560×1440 画素）。保存した PMM を読み直し、600 フレームのトレースを改めて照合します。Xvfb と xauth が必要です。

```sh
xvfb-run -a -s '-screen 0 1280x960x24' python3 -I tools/package/smoke.py \
  "$MDS_PACKAGE_OUT"/*-linux-amd64.tar.gz --target linux-amd64 --gui
```

Windows と macOS の CI は `--allow-no-adapter` を指定し、アプリが終了コード 1 と `mds-app: no wgpu adapter` だけを返した場合に限り PNG 検査を未実施として記録します。アダプターがない場合は、描画診断と、AGENT_API.md の絵を作る例も未実施です。トレース、メッシュ、MME の読み込み、スクリプト編集はどの環境でも必須です。エディターの手動操作、実機の Kinect、MME 画像の画素一致はこの検査の対象外です。

従来の `smoke.sh` は Linux では新しい Debian コンテナ、macOS ではホストで描画を検証します。`smoke.ps1` は Windows のコンソールセッションで動作します。どちらも `swing600.pmm`、`swing600-golden.pmm`、`mmegold/anime.pmm` を描画します。

## ライセンス検査

`python3 -I tools/package/licenses.py --check` は生成結果と `licenses/` を照合します。梱包時に `licenses/` がビルド元のコミットと異なる場合は停止します。Rust の標準ライブラリ、Bullet 2.75、AMD AOCL-LibM、vkd3d-shader のソース情報・適用パッチ、MinGW ランタイム、依存クレートの表示を含みます。vkd3d の元アーカイブは `$MDS_VKD3D_OUT/dl/vkd3d-2.1.tar.xz` に必要です。

`cargo metadata --locked` で、上記 4 ターゲットについて `mds-app/dxopenni` を含む通常依存・ビルド依存を列挙します。各ターゲットでリンクしないクレートが含まれる場合があります。ライセンス文書を持たないクレートは `licenses/fetched/` の保存済み文書を使います。`dispatch 0.2.0` の `NOTE` は全文が見つからなかった記録です。プロジェクト内の保留部分は [FORK.md](FORK.md) に記載しています。

依存変更時は `python3 -I tools/package/licenses.py` で再生成します。新しい外部文書を取得する場合は `--fetch` を指定します。`gh api` で公開時のコミットまたは該当リリースタグから取り寄せます。Windows のランタイムが変わった場合は `bash tools/package/mingw-copyright.sh` で `dlls.tsv` と対応する表示を更新します。

```sh
python3 -I scripts/test_release.py
python3 -I tools/package/test_distribution.py
python3 -I tools/package/test_licenses.py
python3 -I tools/package/test_smoke.py
```
