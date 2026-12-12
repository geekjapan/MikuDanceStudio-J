# D3DX9 と MME の検証用ツール

`fx_reflect.exe` と `mme_passplan.exe` は Windows のコンソールセッションで動く。
検証対象の `mds-fx`、`mds-mme`、`mds-mmert` にはリンクしない。
両方とも D3DX9 の `D3DXCreateEffectFromFileW` で実際のエフェクトをコンパイルし、
COM インターフェイスからパラメーター、注釈、パス、シェーダー情報と
`ValidateTechnique` の結果を読む。

## ビルドとテスト

リポジトリのルートで PowerShell を開く。x64 では DirectX の
`d3dx9_43.dll` と `D3DCompiler_43.dll` を読み込めるようにする。
DLL をリポジトリへ追加しない。Rust は 1.95 以上を使う。

```powershell
cargo build --locked --release --manifest-path tools\oracle\fx\Cargo.toml
cargo test --locked --manifest-path tools\oracle\fx\Cargo.toml -- --test-threads=1
cargo fmt --manifest-path tools\oracle\fx\Cargo.toml -- --check
cargo clippy --locked --manifest-path tools\oracle\fx\Cargo.toml --all-targets -- -D warnings
```

Cargo の実行ファイルは `tools\oracle\fx\target\release` にできる。
CI と同じ出力先で引数の検証だけを実行する場合は次の手順を使う。

```powershell
$root = 'C:\mds\repo'
$corpus = 'C:\mds\corpus\ray-mmd'
$bin = "$root\out\ci\fx\release"
cargo +1.95.0 build --locked --release --bins --manifest-path "$root\tools\oracle\fx\Cargo.toml" --target-dir "$root\out\ci\fx"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& "$root\tools\oracle\fx\test-args.ps1" -Bin $bin
```

最後の検査には PowerShell 7 を使う。引数エラーで終了するケースを検査するため、
D3D9 デバイスが作れない Windows CI でも実行できる。

## 反射情報を採取する

`fx_reflect` は HAL が使えない場合に NULLREF を試す。
先頭行にデバイス種別、コンパイルフラグ、ミップマップの有無を記録し、
以降は入力順に 1 ファイル 1 行の JSON を標準出力へ書く。
相対 `#include` の基準は各エフェクトのディレクトリ。
標準では `_INDEX=PSIZE15` と `MME_MIPMAP` を定義し、フラグは `0x1000` を使う。
`--no-mipmap` で後者の定義を外し、`--software-noopt` で `0xc0` を加える。
D3DX が返す文字列は Shift-JIS のバイト列を保持するため、非 ASCII バイトを
`\u00XX` に変換する。

次の例では、一覧の内容を UTF-8 で保存し、一覧自体には ASCII のファイル名を
使う。旧版と同様に一覧のファイル名は ANSI のファイル API を通る。
`Start-Process` で PowerShell による標準出力の再エンコードを避ける。

```powershell
$out = Join-Path $env:TEMP ("fx-oracles-" + [guid]::NewGuid())
New-Item -ItemType Directory $out | Out-Null
[string[]]$files = @(
    Get-ChildItem -LiteralPath $corpus -Recurse -File -Filter *.fx
    Get-ChildItem -LiteralPath "$root\res\assets" -File -Filter *.fx
) | ForEach-Object FullName
[Array]::Sort($files, [StringComparer]::Ordinal)
if ($files.Count -ne 517) { throw "expected 517 FX files, got $($files.Count)" }
[IO.File]::WriteAllLines("$out\files.txt", $files, (New-Object Text.UTF8Encoding($false)))
function Save-FxReflection([string]$exe, [string]$dest) {
    $p = Start-Process $exe -ArgumentList '--list', 'files.txt' -WorkingDirectory $out `
        -RedirectStandardOutput $dest -Wait -PassThru
    if ($p.ExitCode) { throw "fx_reflect exit $($p.ExitCode)" }
    $rows = @(Get-Content -LiteralPath $dest | ForEach-Object { $_ | ConvertFrom-Json })
    if ($rows.Count -ne ($files.Count + 1) -or $rows[0].fx_reflect -ne 1) { throw 'missing rows' }
    $errors = @($rows | Select-Object -Skip 1 | Where-Object { $_.result -ne 'ok' })
    if ($errors.Count) { throw ($errors | ConvertTo-Json -Depth 10) }
}
Save-FxReflection "$bin\fx_reflect.exe" "$out\fx-reflect.txt"
```

コンパイル失敗も `result=error` と HRESULT が付いた 1 行になる。
終了コードだけでは失敗を見落とす。引数や一覧が不正なら 2、
ウィンドウまたは D3D9 デバイスを作れなければ 3 で終了する。

`mds-fx` と照合するには Python 3 を使える環境で次を実行する。
比較スクリプトが入力を探せるように、採取時のパスには
`\repo\res\assets\` と `\corpus\ray-mmd\` を含める。

```sh
MDS_FX_REFLECT=/path/to/fx-reflect.txt MDS_CORPUS=/path/to/corpus \
  cargo test --locked --manifest-path rust/Cargo.toml -p mds-fx --test d3dx_reflect
```

## パスの実行記録を採取する

`mme_passplan.exe --root <dir> --out <plan> <effect.fx>` は
1000×600、A8R8G8B8、D24S8 の HAL デバイスを作る。
SAS の注釈とスクリプトに従ってリソースを作成し、各描画要求の時点で
レンダーターゲット、深度ステンシル、ビューポートを実機から読み取る。
描画要求は記録だけを行い、画像は生成しない。
`--root` 配下のパスは `<root>/...` に、文字列中の制御文字や非 ASCII バイトは
`\xNN` に置き換える。プランは LF 改行で指定ファイルに保存する。
`load rejected` も正常な採取結果で終了コードは 0。
引数や入出力のエラーは 2、HAL を使えない場合は 77 で終了する。

```powershell
$lane = "$root\tools\oracle\mme_passplan.ps1"
& $lane -Root $root -Corpus $corpus -Out "$out\plans"
```

[保存済みの 520 件](../../../tests/fixtures/rust/mme/README.md) は
RTX 3090 で採取した。GPU やドライバーが異なると `hardware` と
フォールバックを表す `!` が変わる場合がある。
旧版がアニメーション PNG の終端として判定する値は `0x494E4544`（`INED`）で、
通常の `IEND` を持つ PNG は `ANIMATEDTEXTURE` で拒否される。
検証用ツールはこの挙動も保持している。

## 旧版とバイト単位で比較する

移植前のコミット `75f278463b4b096a8c40bf8b638bc944b91c0422` を別の
作業ツリーに展開し、同じ環境で両方の実行ファイルをビルドする。
上の手順の続きで、新旧の実行ファイルに同じ絶対パス、同じ DLL、
同じ GPU とドライバーを使わせる。保存済みのプランを上書きしない。

```powershell
$old = 'C:\mds\before-fx-port'
git -C $root worktree add --detach $old 75f278463b4b096a8c40bf8b638bc944b91c0422
& "$old\tools\windows\build.ps1" -Root $old -Testing ON -Targets 'fx_reflect,mme_passplan'
$oldBin = "$old\out\ci\build\Release"
Save-FxReflection "$oldBin\fx_reflect.exe" "$out\old-reflect.txt"
& $lane -Root $root -Corpus $corpus -Out "$out\old-plans" -Exe "$oldBin\mme_passplan.exe"
if ((Get-FileHash "$out\fx-reflect.txt").Hash -ne (Get-FileHash "$out\old-reflect.txt").Hash) {
    throw 'fx_reflect mismatch'
}
$newHashes = @(Get-Content "$out\plans\SHA256SUMS")
$oldHashes = @(Get-Content "$out\old-plans\SHA256SUMS")
if ($newHashes.Count -ne 520 -or $oldHashes.Count -ne 520 -or
    (Compare-Object $oldHashes $newHashes -CaseSensitive)) { throw 'mme_passplan mismatch' }
```
