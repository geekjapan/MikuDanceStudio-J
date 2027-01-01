# MikuDanceStudio-J

> **MikuDanceStudio-J** is a fork of [jstzwj/MikuDanceStudio](https://github.com/jstzwj/MikuDanceStudio).
> 本仓库 MikuDanceStudio-J 是 jstzwj/MikuDanceStudio 的分支（fork）。
> 本リポジトリ MikuDanceStudio-J は jstzwj/MikuDanceStudio のフォークです。
> Fork notes / 分支说明 / フォークについて: [docs/FORK.md](docs/FORK.md)

Product version: [VERSION](VERSION). Release instructions: [RELEASES.md](docs/RELEASES.md).

Documentation / 文档索引 / ドキュメント: [docs](docs/README.md).

[English](#english) | [中文](#中文) | [日本語](#日本語)

**Status / 状态 / 状況 (2027-01-02 JST)**

- Development and verification are paused. The revision tested by the implementation team, `41c76297`, still requires independent verification. It has yet to be merged into `main` or released.
- 开发与验证已暂停。验证版本 `41c76297` 的独立验证尚未完成，尚未合入 `main`，也未发布。
- 開発・検証は休止中です。実装側が検証した `41c76297` は、独立検証が途中で、`main` への統合とリリースは未実施です。

[Compatibility results and restart checklist / 对照结果与恢复步骤 / 比較結果と再開手順](docs/RUST_RECOVERY_COMPARISONS.md) · [Issue #394](https://github.com/geekjapan/MikuDanceStudio-J/issues/394)

---

## English

MikuDanceStudio-J is a Rust desktop editor that aims to reproduce
[MikuMikuDance](https://learnmmd.com/downloads/) 9.32. Open a PMM project,
load PMD or PMX models, edit animation on the timeline, and preview physics
with the Rust port of Bullet 2.75. The editor uses wgpu and plays WAV audio.
It records uncompressed AVI or PNG sequences. The old DirectShow codec picker,
`MMDxShow.dll`, and NVIDIA 3D Vision are outside this build.
See the [comparison tests](docs/RUST_TEST_PARITY.md) and
[MME coverage](docs/RUST_MME_TEST_PARITY.md) for remaining differences.

### Run a package

This fork does not publish GitHub Releases. On a pull request, download the
[`Rust packages`](.github/workflows/rust-package.yml) artifact for your system
(`rust-package-windows-x64`, `rust-package-linux-amd64`, or `rust-package-macos`
for Apple silicon). Extract the artifact and the ZIP or tar.gz inside it.
Keep the files together and start `mds-app.exe` on Windows or `./mds-app` on
Linux and macOS. Supply your own models and motions. In the archive, open
`README.txt` for launch examples and `PACKAGING.md` for system requirements.
Source links in this README refer to the repository.

### Building from source

Install rustup and use the [pinned toolchain](rust/rust-toolchain.toml).
Use the x64 MSVC build tools on Windows or Xcode Command Line Tools on macOS.
On Ubuntu install `clang pkg-config libasound2-dev libudev-dev libwayland-dev`.
Run these commands from the repository root.

```sh
cd rust
cargo build --release --locked -p mds-app
```

Run `.\target\release\mds-app.exe` on Windows or `./target/release/mds-app` on
Linux and macOS. Append `--frame-dump scene.pmm out 0 3` to write two PNGs
without opening the editor. Create `out` first and supply a valid PMM file.

The [CI](.github/workflows/ci.yml) binary and this build omit the native
vkd3d-shader library that MME needs. [Packages](docs/PACKAGING.md) include it.
The Windows package also enables `dxopenni`. Kinect capture requires a separate
`Data/DxOpenNI.dll`.

### Use it from an AI agent

Claude Code, Codex, and other agents can use every feature of the editor
through `mds-app --agent`: a command line, an MCP server, and JSON-RPC.

```sh
claude mcp add mmd -- /opt/mds/mds-app --agent mcp --read-root /mmd --write-root /mmd/out
codex mcp add mmd -- /opt/mds/mds-app --agent mcp --read-root /mmd --write-root /mmd/out
```

Replace `/opt/mds` with the extracted package and `/mmd` with your project
folder. The agent reads and writes only inside the folders you name. To let it
work in a window that you have open, start the editor with `--agent-listen`.
[AGENT_API.md](docs/AGENT_API.md) (Japanese, also in the package) has examples
for each system, the 93 operations, and the known limits. It has been run on
Linux only; Windows and macOS are still to be checked.

Use `--virtual-kinect` to try [synthetic motion capture](docs/VIRTUAL_KINECT.md) without a sensor or DLL.

### Acknowledgments

* [jstzwj/MikuDanceStudio](https://github.com/jstzwj/MikuDanceStudio) — the
  upstream project this fork is based on
* [MikuMikuDance](https://learnmmd.com/downloads/) (Yu Higuchi) — the program
  whose behavior this project aligns to; thank you for two decades of
  contribution to the creative community
* [Bullet Physics](https://github.com/bulletphysics/bullet3) (zlib license)
* The MikuMikuEffect (MME) community

### License

Upstream distributes this project under the freeware terms in
[LICENSE](LICENSE), which it describes as the same terms as MikuMikuDance.
Third-party components follow their own licenses:
Bullet Physics (zlib), DirectX SDK / Windows SDK (Microsoft EULA).

In this fork, new code for the cross-platform port, written without copying
upstream code, is under the [MIT license](LICENSE-MIT). Everything else
(code inherited from upstream, changes to it, and the Rust crates
`mds-formats` and `mds-scene`, which port the upstream C++) is license
pending until the rights in the upstream code are clear. [LICENSE](LICENSE)
is kept unchanged from upstream. [docs/FORK.md](docs/FORK.md) lists which
paths are which. Once the rights are clear, the aim is to publish all of it as
open source.

As a rule, this fork follows and states the intentions of the original authors,
Yu Higuchi (MikuMikuDance) and jstzwj (upstream). To contribute to the
community, it is published as open source. If any problem arises, we will work
in good faith to resolve it. Please report problems in
[Issues](https://github.com/geekjapan/MikuDanceStudio-J/issues).

---

## 中文

MikuDanceStudio-J 是用 Rust 编写的桌面动画编辑器，目标是复现
[MikuMikuDance](https://learnmmd.com/downloads/) 9.32 的行为。可以打开 PMM 工程、
加载 PMD 和 PMX 模型、编辑时间轴，并用 Rust 移植的 Bullet 2.75 预览物理效果。
编辑器用 wgpu 渲染，支持播放 WAV，可录制未压缩 AVI 或输出 PNG 序列。
旧版的 DirectShow 编码器选择、`MMDxShow.dll` 和 NVIDIA 3D Vision 不在此版本中。
其余差异见[对照测试](docs/RUST_TEST_PARITY.md)和 [MME 验证范围](docs/RUST_MME_TEST_PARITY.md)。

### 运行软件包

本分支不发布 GitHub Release。请在 PR 的 [`Rust packages`](.github/workflows/rust-package.yml)
中下载对应的产物 `rust-package-windows-x64`、`rust-package-linux-amd64` 或
`rust-package-macos`（Apple 芯片）。解压下载的文件，再完整解压其中的 ZIP 或 tar.gz。
在 Windows 上启动 `mds-app.exe`，在 Linux 和 macOS 上运行 `./mds-app`。模型与动作需自行准备。
包内的 `README.txt` 提供启动示例，`PACKAGING.md` 列出运行环境。本文的源码链接指向仓库中的文件。

### 从源码构建

安装 rustup，使用[仓库指定的工具链](rust/rust-toolchain.toml)。Windows 需要 x64 MSVC 构建工具，
macOS 需要 Xcode 命令行工具。Ubuntu 需要安装
`clang pkg-config libasound2-dev libudev-dev libwayland-dev`。在仓库根目录执行以下命令。

```sh
cd rust
cargo build --release --locked -p mds-app
```

在 Windows 上运行 `.\target\release\mds-app.exe`，在 Linux 和 macOS 上运行
`./target/release/mds-app`。要在无窗口模式下输出两张 PNG，请先创建 `out` 目录，
再加上参数 `--frame-dump scene.pmm out 0 3`，将 `scene.pmm` 换成实际工程路径。

上述构建和 [CI](.github/workflows/ci.yml) 的单独可执行文件均需另配 MME 所用的原生
vkd3d-shader 库。[软件包](docs/PACKAGING.md)已包含此库。Windows 软件包还启用了
`dxopenni`，使用 Kinect 需另备 `Data/DxOpenNI.dll`。

### 供 AI 代理使用

Claude Code、Codex 等 AI 代理可以通过 `mds-app --agent` 使用编辑器的全部功能，入口有命令行、
MCP 服务器和 JSON-RPC。

```sh
claude mcp add mmd -- /opt/mds/mds-app --agent mcp --read-root /mmd --write-root /mmd/out
codex mcp add mmd -- /opt/mds/mds-app --agent mcp --read-root /mmd --write-root /mmd/out
```

请将 `/opt/mds` 换成软件包的解压目录，将 `/mmd` 换成作品目录。代理只能读写所指定的目录。
要让代理操作已打开的窗口，请用 `--agent-listen` 启动编辑器。各系统的示例、93 个操作和已知限制见
[AGENT_API.md](docs/AGENT_API.md)（日文，软件包内也有）。目前只在 Linux 上运行过，
Windows 和 macOS 尚未验证。

使用 `--virtual-kinect` 可在没有传感器和 DLL 的环境中体验[虚拟动作捕捉](docs/VIRTUAL_KINECT.md)。

### 致谢

* [jstzwj/MikuDanceStudio](https://github.com/jstzwj/MikuDanceStudio) ——
  本分支所基于的上游工程
* [MikuMikuDance](https://learnmmd.com/downloads/)（樋口優）——
  本工程对齐行为的目标程序，感谢二十年来对创作社区的贡献
* [Bullet Physics](https://github.com/bulletphysics/bullet3)（zlib 许可）
* MikuMikuEffect（MME）社区

### 许可

上游以 [LICENSE](LICENSE) 中的免费软件条款发布本工程，并说明其与 MikuMikuDance 的条款相同。
第三方组件遵循各自许可：Bullet Physics（zlib）、
DirectX SDK / Windows SDK（微软 EULA）。

本分支中，为跨平台移植新写、未复制上游代码的部分适用 [MIT 许可](LICENSE-MIT)。
其余部分（从上游继承的代码、对其的修改，以及移植上游 C++ 的 Rust crate `mds-formats` 和
`mds-scene`）在上游权利明确之前为“许可待定”。[LICENSE](LICENSE) 保持上游原文不变。
各路径的划分见 [docs/FORK.md](docs/FORK.md)。权利明确后，目标是将全部代码作为开源软件发布。

本分支原则上遵从并明示原作者（MikuMikuDance 的作者樋口優与上游作者 jstzwj）的意愿。
在此基础上，为回馈社区，本分支作为开源软件公开。如有任何问题，我们将诚实地设法解决。
请在 [Issues](https://github.com/geekjapan/MikuDanceStudio-J/issues) 中告知。

---

## 日本語

MikuDanceStudio-J は [MikuMikuDance](https://learnmmd.com/downloads/) 9.32 の動作を目標にした
Rust 製のデスクトップアニメーションエディターです。PMM プロジェクトを開き、PMD・PMX モデルを
読み込み、タイムラインで編集できます。物理プレビューには Rust に移植した Bullet 2.75、
描画には wgpu を使います。WAV を再生し、非圧縮 AVI または PNG 連番を出力できます。
旧版の DirectShow コーデック選択、`MMDxShow.dll`、NVIDIA 3D Vision は含みません。
残る差は[比較試験](docs/RUST_TEST_PARITY.md)と [MME の検証範囲](docs/RUST_MME_TEST_PARITY.md)を参照してください。

### 配布物の起動

このフォークでは GitHub Release を公開しません。PR の [`Rust packages`](.github/workflows/rust-package.yml) から
環境に合う成果物 `rust-package-windows-x64`、`rust-package-linux-amd64`、`rust-package-macos`（Apple シリコン）
のいずれかをダウンロードしてください。ダウンロードしたファイルを展開し、中の ZIP または tar.gz も
フォルダーごと展開します。Windows は `mds-app.exe`、Linux と macOS は `./mds-app` を起動します。
モデルとモーションは別途用意してください。配布物内では起動例を `README.txt`、実行環境を
`PACKAGING.md` で確認できます。本文のソースへのリンクはリポジトリ内のパスです。

### ソースからのビルド

rustup を導入し、[指定のツールチェーン](rust/rust-toolchain.toml)を使います。Windows は x64 MSVC ビルドツール、
macOS は Xcode コマンドラインツール、Ubuntu は `clang pkg-config libasound2-dev libudev-dev libwayland-dev`
を用意し、リポジトリのルートから実行します。

```sh
cd rust
cargo build --release --locked -p mds-app
```

Windows は `.\target\release\mds-app.exe`、Linux と macOS は `./target/release/mds-app` を起動します。
画面を開かずに PNG を 2 枚出力するには、先に `out` を作成し、実在する PMM のパスを使って
`--frame-dump scene.pmm out 0 3` を引数に加えます。

このビルドと [CI](.github/workflows/ci.yml) の単体実行ファイルで MME を使う場合は、ネイティブ版
vkd3d-shader が別途必要です。[配布物](docs/PACKAGING.md)には同梱します。Windows の配布物は
`dxopenni` も有効にします。Kinect での収録には `Data/DxOpenNI.dll` を別途用意してください。

### AI エージェントから使う

Claude Code や Codex などの AI エージェントは、`mds-app --agent` でエディターの全機能を使えます。
入口はコマンドライン、MCP サーバー、JSON-RPC の 3 つです。

```sh
claude mcp add mmd -- /opt/mds/mds-app --agent mcp --read-root /mmd --write-root /mmd/out
codex mcp add mmd -- /opt/mds/mds-app --agent mcp --read-root /mmd --write-root /mmd/out
```

`/opt/mds` は配布物を展開したフォルダー、`/mmd` は作品のフォルダーに読み替えます。エージェントが
読み書きできるのは、指定したフォルダーの中だけです。開いている画面を一緒に使うには、`--agent-listen`
を付けて起動します。OS ごとの例、93 操作の引数、残る制限は [AGENT_API.md](docs/AGENT_API.md)（配布物にも
同梱）にあります。実行を確かめたのは Linux だけで、Windows と macOS は未確認です。

実機や DLL がない場合は `--virtual-kinect` で[仮想センサーによる録画](docs/VIRTUAL_KINECT.md)を試せます。

### 謝辞

* [jstzwj/MikuDanceStudio](https://github.com/jstzwj/MikuDanceStudio) ——
  このフォークの元になった上流プロジェクト
* [MikuMikuDance](https://learnmmd.com/downloads/)（樋口優）——
  本プロジェクトが動作を合わせ込む対象のプログラム。20 年にわたる創作コミュニティへの
  貢献に感謝します
* [Bullet Physics](https://github.com/bulletphysics/bullet3)（zlib ライセンス）
* MikuMikuEffect（MME）コミュニティ

### ライセンス

上流は、[LICENSE](LICENSE) のフリーウェア条項で本プロジェクトを配布しており、
これを MikuMikuDance と同じ条項だと説明しています。サードパーティコンポーネントは
それぞれのライセンスに従います：Bullet Physics（zlib）、
DirectX SDK / Windows SDK（マイクロソフト EULA）。

このフォークで、クロスプラットフォーム化のために新しく書き、上流のコードを写していない部分は
[MIT ライセンス](LICENSE-MIT)です。それ以外の部分（上流から受け継いだコード、それを変更したコード、
上流の C++ を移植した Rust crate `mds-formats` と `mds-scene`）は、上流の権利が明確になるまで
「ライセンス保留」です。[LICENSE](LICENSE) は上流のファイルをそのまま残しています。
どのパスがどちらかは [docs/FORK.md](docs/FORK.md) にあります。権利が明確になれば、
すべてを OSS として公開することを目指しています。

このフォークは、原則として原作者（MikuMikuDance の作者の樋口優さんと、上流の作者の jstzwj さん）の
意向に従い、その意向を明示します。そのうえで、コミュニティへの寄与のために OSS として公開します。
万が一問題があれば、誠実に解決を図ります。問題のご指摘は
[Issues](https://github.com/geekjapan/MikuDanceStudio-J/issues) にお寄せください。
