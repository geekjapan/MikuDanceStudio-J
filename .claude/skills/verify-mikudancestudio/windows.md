# Windows で PMM の別名保存と再読込を検証する

Windows x64 の対話デスクトップで Rust 版 `mds-app.exe` を使う。画面操作は [フレーム移動と保存](features/win-project.md) を参照。PowerShell は試料の保護、起動、ファイルの照合を担当する。egui の現在フレームは画面左上に表示される。ウィンドウタイトルはプロジェクトを開いても `MikuDanceStudio` のままなので、開いたファイルは最下部のパスで確認する。

## 準備

リポジトリ直下から同じ PowerShell セッションで実行する。ソースから試す場合は [ビルド手順](../../../README.md#ソースからのビルド) の環境を用意する。ビルド済みの配布物を使う場合は次のブロックを省き、展開したフォルダー内の `mds-app.exe` を `$exe` に絶対パスで指定する。

```powershell
Push-Location .\rust
try {
    cargo build --release --locked -p mds-app
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    $exe = (Resolve-Path -LiteralPath '.\target\release\mds-app.exe').Path
} finally {
    Pop-Location
}
```

`CARGO_TARGET_DIR` や `--target` を使う場合は `$exe` を調整する。試料は実行ごとに新規ディレクトリへ複製する。画面撮影や自動保存のテスト用環境変数が設定されている場合は、それらを外したシェルで実行する。

```powershell
$ErrorActionPreference = 'Stop'
if ($env:MDS_APP_SCREENSHOT -or $env:MDS_APP_SAVE_AS) { throw 'Use an interactive session' }
$repo = (Get-Location).Path
$fixtures = Join-Path $repo 'tests\fixtures\rust'
$proof = Join-Path $repo ('out\verification\windows-' + [Guid]::NewGuid().ToString('N'))
$seed = Join-Path $proof 'swing600.pmm'
$saved = Join-Path $proof 'frame600.pmm'
$files = 'swing600.pmm', 'chain8.pmd', 'chain8.pmx', 'chain8_ik.pmx', 'morph4.pmx'
New-Item -ItemType Directory -Path $proof | Out-Null
$hashes = @{}
foreach ($name in $files) {
    $source = Join-Path $fixtures $name
    $hashes[$name] = (Get-FileHash -LiteralPath $source).Hash
    Copy-Item -LiteralPath $source -Destination $proof
}
function Assert-MdsInputs {
    foreach ($name in $files) {
        $copy = Join-Path $proof $name
        if ((Get-FileHash -LiteralPath $copy).Hash -ne $hashes[$name]) {
            throw "Changed input $name"
        }
    }
}
function Start-MdsVerification([string]$project, [string]$step) {
    $process = Start-Process -FilePath $exe -WorkingDirectory $proof -ArgumentList ('"{0}"' -f $project) -PassThru -Wait -RedirectStandardError (Join-Path $proof "$step.log")
    "$step pid=$($process.Id) exit=$($process.ExitCode) project=$project" |
        Add-Content -LiteralPath (Join-Path $proof 'run.txt') -Encoding UTF8
    if ($process.ExitCode -ne 0) { throw "Check $step.log" }
    Assert-MdsInputs
}
Assert-MdsInputs
@("checkout=$(git rev-parse HEAD)", "exe=$exe", "exe-sha256=$((Get-FileHash -LiteralPath $exe).Hash)",
  "input-sha256=$($hashes['swing600.pmm'])") |
    Set-Content -LiteralPath (Join-Path $proof 'run.txt') -Encoding UTF8
"Evidence $proof"
"Save As $saved"
```

## 起動と保存

次のコマンドはアプリを閉じるまで待機する。[画面操作の手順 1〜4](features/win-project.md) を実施し、画面の記録を `$proof` に保存する。入力と同じ場所に別名で保存すると、再読込時にも相対パスのモデルを参照できる。

```powershell
if (Test-Path -LiteralPath $saved) { throw 'Use a new output path' }
Start-MdsVerification $seed 'open'
if ((Get-Item -LiteralPath $saved).Length -eq 0) { throw 'Empty PMM' }
$savedHash = (Get-FileHash -LiteralPath $saved).Hash
if ($savedHash -eq $hashes['swing600.pmm']) { throw 'Saved PMM matches frame 0 input' }
"saved-sha256=$savedHash" | Add-Content -LiteralPath (Join-Path $proof 'run.txt') -Encoding UTF8
```

## 再読込

保存先に `frame600.emm` が自動生成された場合はそのまま残す。次の起動では、操作を加える前に [手順 5](features/win-project.md) の表示を確認し、画面を記録して終了する。

```powershell
Start-MdsVerification $saved 'reopened'
if ((Get-FileHash -LiteralPath $saved).Hash -ne $savedHash) { throw 'PMM changed on reopen' }
Get-Content -LiteralPath (Join-Path $proof 'run.txt')
Get-ChildItem -LiteralPath $proof | Select-Object Name, Length
```

## 判定

`run.txt` で 2 回の起動と終了コードを確認し、画面の記録で `swing600.pmm` の `frame 0`、移動後の `frame 600`、保存先、再起動直後の `frame600.pmm` の `frame 600` を照合する。ハッシュの一致だけでは保存フレームを判定できない。画面が確認できない場合は `pending` とし、Wine で実行した結果は Windows 実機の結果と分けて記録する。
