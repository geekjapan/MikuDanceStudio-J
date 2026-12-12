# MME pass-plan lane: runs mme_passplan.exe once per effect file and writes the
# plans plus a SHA256SUMS file.
#   <Out>\ray-mmd\<relative path>.plan.txt   every *.fx under -Corpus
#   <Out>\extra\<name>.fx.plan.txt           every *.fx in tests\fixtures\rust\mme\effects
# Needs build.ps1 (with tests on: the tool is built with them) first, and the
# console session for the D3D9 device:
#   runtask.ps1 -Script <checkout>\tools\oracle\mme_passplan.ps1 -Log <x.log>
#               -TimeoutSec 7200 -ScriptArgs '-Root <checkout> -Out <empty dir>'
# -Filter limits the run to relative paths that contain the text (debugging).
param([Parameter(Mandatory)][string]$Root, [Parameter(Mandatory)][string]$Out,
      [string]$Corpus = 'C:\mds\corpus\ray-mmd', [string]$Filter = '', [int]$PerFileSec = 300,
      [string]$Exe = '')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
if (-not $Exe) { $Exe = "$Root\out\ci\build\Release\mme_passplan.exe" }
$Exe = (Resolve-Path -LiteralPath $Exe).Path
$sets = @(
    @{ Label = 'ray-mmd'; Dir = $Corpus },
    @{ Label = 'extra'; Dir = "$Root\tests\fixtures\rust\mme\effects" })
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path -LiteralPath $Out).Path
$startOptions = @{ FilePath = $Exe; PassThru = $true; WorkingDirectory = $Out }
if ($env:OS -eq 'Windows_NT') { $startOptions.WindowStyle = 'Hidden' }
$ok = 0; $bad = 0
foreach ($set in $sets) {
    if (-not (Test-Path -LiteralPath $set.Dir)) { "skip $($set.Label): $($set.Dir) not found"; continue }
    $dir = (Resolve-Path -LiteralPath $set.Dir).Path.TrimEnd('\')
    [string[]]$files = @(Get-ChildItem -Recurse -File -Filter *.fx -LiteralPath $dir |
        ForEach-Object { $_.FullName.Substring($dir.Length + 1) })
    [Array]::Sort($files, [StringComparer]::Ordinal)
    foreach ($rel in $files) {
        if ($Filter -and -not $rel.Contains($Filter)) { continue }
        $effect = Join-Path $dir $rel
        $plan = Join-Path $Out "$($set.Label)/$rel.plan.txt"
        New-Item -ItemType Directory -Force (Split-Path $plan) | Out-Null
        $p = Start-Process @startOptions -ArgumentList @('--root', "`"$dir`"", '--out', "`"$plan`"", "`"$effect`"")
        if (-not $p.WaitForExit($PerFileSec * 1000)) { $p.Kill(); $p.WaitForExit(); "TIMEOUT $($set.Label)/$rel" }
        if ($p.ExitCode -eq 0 -and (Test-Path -LiteralPath $plan)) { $ok++ } else { $bad++; "FAIL exit=$($p.ExitCode) $($set.Label)/$rel" }
    }
}
"plans ok=$ok failed=$bad"
if ($bad -or -not $ok) { throw "mme_passplan failed=$bad ok=$ok" }
$rels = [string[]](Get-ChildItem -Recurse -File -Filter *.plan.txt -LiteralPath $Out | ForEach-Object { $_.FullName.Substring($Out.Length + 1).Replace('\', '/') })
[Array]::Sort($rels, [StringComparer]::Ordinal)
$lines = [string[]]($rels | ForEach-Object {
    $hash = (Get-FileHash -LiteralPath (Join-Path $Out $_) -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $_"
})
[IO.File]::WriteAllText((Join-Path $Out 'SHA256SUMS'), (($lines -join "`n") + "`n"), (New-Object Text.UTF8Encoding($false)))
"SHA256SUMS lines=$($lines.Count)"
