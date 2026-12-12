# Usage: package.ps1 -Root <checkout> -Vkd3d <DLL directory> -Out <directory> [-ReleaseTag v10.06]
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Root, [Parameter(Mandatory)][string]$Vkd3d,
      [Parameter(Mandatory)][string]$Out, [string]$Name, [string]$ReleaseTag, [switch]$DedicatedHost)
$ErrorActionPreference = 'Stop'
if ($DedicatedHost) {
    . (Join-Path $Root 'tools/windows/env.ps1')
}
$Root = (Resolve-Path -LiteralPath $Root).Path
$Vkd3d = (Resolve-Path -LiteralPath $Vkd3d).Path
$Out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)
$previousTarget = $env:CARGO_TARGET_DIR
$previousFlags = $env:RUSTFLAGS
Push-Location (Join-Path $Root 'rust')
try {
    $env:CARGO_TARGET_DIR = Join-Path $Out 'target'
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    $toolchain = & rustc -vV
    if ($LASTEXITCODE -ne 0 -or $toolchain -notcontains 'host: x86_64-pc-windows-msvc') {
        throw 'Expected x86_64-pc-windows-msvc'
    }
    $binary = Join-Path $env:CARGO_TARGET_DIR 'release/mds-app.exe'
    foreach ($features in 'default', 'dxopenni') {
        $build = @('build', '--release', '--locked', '-p', 'mds-app')
        if ($features -ne 'default') { $build += @('--features', $features) }
        & cargo @build
        if ($LASTEXITCODE -ne 0) { throw "cargo exit $LASTEXITCODE" }
        if ($DedicatedHost) {
            & dumpbin /nologo /dependents $binary
            if ($LASTEXITCODE -ne 0) { throw "dumpbin exit $LASTEXITCODE" }
        }
    }
    $pack = @('-I', (Join-Path $Root 'scripts/release.py'), '--target', 'windows-x64',
              '--binary', $binary, '--runtime-dir', $Vkd3d, '--output', $Out)
    if ($ReleaseTag) { $pack += @('--tag', $ReleaseTag) }
    $archive = & python @pack
    if ($LASTEXITCODE -ne 0) { throw "release.py exit $LASTEXITCODE" }
    if ($Name -and [IO.Path]::GetFileNameWithoutExtension($archive) -ne $Name) {
        throw "Expected archive $Name.zip, got $archive"
    }
    Write-Output $archive
} finally {
    $env:CARGO_TARGET_DIR = $previousTarget
    $env:RUSTFLAGS = $previousFlags
    Pop-Location
}
