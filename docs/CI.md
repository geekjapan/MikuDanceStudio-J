# Continuous integration

`CI` runs on branch pushes, pull requests, and manual dispatches. Push and pull request runs share a concurrency group for the source branch, so a newer run cancels an older run. Manual runs use a separate group for each branch.

- [Windows x64 regression checks](../.github/workflows/windows-build.yml) build Rust tools for D3DX9 comparisons, install the DirectX test runtime, and run Rust regression tests. The job archives diagnostics, test logs, and camera comparison data.
- Rust release builds: compile the entire workspace with the lockfile on Windows x64, macOS Apple Silicon, and Linux x64 and ARM64. Each target uploads the `mds-app` executable in a tar archive to preserve executable permissions.
- Linux Rust: install the toolchain from `rust/rust-toolchain.toml`, fetch the pinned ray-mmd corpus, build the patched vkd3d-shader library, and run `tools/rust/check.sh` (format, Clippy with warnings denied, and workspace tests). Mesa supplies a software Vulkan adapter. FFmpeg supplies the media test tools. The Rust log is uploaded even when a check fails. Missing GPU adapters fail the job.

The [CI workflow](../.github/workflows/ci.yml) uploads the application binary for each target. The separate [Rust packages workflow](../.github/workflows/rust-package.yml) builds archives with runtime libraries and licenses on pull requests for Windows x64, Linux x64, and macOS arm64. It extracts and checks each package. Linux also exercises the GUI under Xvfb.

[Windows release](../.github/workflows/release.yml) calls `rust-package.yml` with an existing tag and runs only the source and Windows jobs. Only the publish job can write the ZIP and SHA-256 file to GitHub Releases. This fork does not publish releases. See the [release policy](RELEASES.md).

Windows Win32 and Intel macOS are unsupported and are excluded from the CI matrices.

The official Actions are pinned to release commit SHAs. No repository secrets or self-hosted runners are required.

## Keyframe pool verification

**Keyframe pool verification** は `mds-edit`、`mds-formats`、`mds-math`、ツール、
検証手順、ワークスペース設定の変更時と手動実行時に Ubuntu で動く。
Rust のバージョンは `rust/rust-toolchain.toml` に従う。

1. 実際の編集処理でボーン、モーフ、表示キーの操作を深さ 4 まで探索する。
   リンクの破損、範囲外アクセス、追跡範囲による探索の打ち切りは失敗とする。
   表示 1,000 件、モーフ 20,000 件まで埋めた後の貼り付けも検証する。
2. 旧 C++ 版から採取した `rust/crates/mds-edit/tests/data/keypool-depth4.txt` の
   SHA-256 を確認し、Rust の出力とバイト単位で照合する。この基準ファイルは生成し直さない。
3. 一時コピーで表示キーのセレクター検査を外す。フレーム 0 の貼り付けが最短の違反となり、
   該当行での配列の範囲外アクセスを確認できたときだけ成功とする。
4. `keypool_replay` で基準ファイルを読み、全状態と全遷移を再生する。

`keyframe-pool-<sha>` に実行したコミット、コンパイラー、探索・変異・比較・再生ログと
出力を保存する。キャンセルされた実行や抜けのある記録は合格と数えない。
[検証手順](../.claude/skills/verify-keyframe-pool/SKILL.md) に対象範囲、除外事項、
旧版から独立に採取する方法を記載した。

## Verification limits

The `mds-app-<target>` archives from `CI` contain only the executable. For MME, use the `rust-package-<target>` archives with the matching native vkd3d-shader library. See [runtime requirements](PACKAGING.md) for system libraries.

On Windows and macOS, package checks allow the specific error `mds-app: no wgpu adapter`. In that case the smoke test skips PNG verification. Rust adapter-specific hash tests can report a missing baseline on a new adapter, and corpus tests can report unsupported effects. Read the saved test logs before treating those checks as verified. The Rust suite also contains tests that deliberately exercise missing-input handling and tests ignored by default.

## Local checks

Run the Rust checks with the corpus and vkd3d library prepared as described in `tools/fixtures/fetch_corpus.sh` and `tools/vkd3d/build.sh`:

```sh
bash tools/rust/check.sh
```

Validate all workflow files, including reusable-workflow inputs:

```sh
go run github.com/rhysd/actionlint/cmd/actionlint@v1.7.12
```

GitHub execution requires these workflow files to be pushed. Branch protection and required checks are configured separately in repository settings.
