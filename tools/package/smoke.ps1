# The Windows twin of smoke.sh: unpack the package into a fresh folder and run the frame dumps
# there. Runs in the console session (tools/windows/runtask.ps1); package-windows.sh scores the
# PNGs on the Mac with compare.py.
# Usage: smoke.ps1 -Zip <archive.zip> -Root <checkout> -Dir <fresh folder> [-Candidate]
param([Parameter(Mandatory)][string]$Zip, [Parameter(Mandatory)][string]$Root,
      [Parameter(Mandatory)][string]$Dir, [switch]$Candidate)
$ErrorActionPreference = 'Continue'
$frames = '0', '150', '300', '599'
$fx = "$Root\tests\fixtures\rust"
$shader = 'libvkd3d-shader-1.dll'
"== smoke $(Split-Path -Leaf $Zip) $(Get-Date -Format o) on $env:COMPUTERNAME, session $((Get-Process -Id $PID).SessionId)"
Remove-Item -Recurse -Force $Dir -ErrorAction SilentlyContinue
foreach ($d in 'app', 'scene', 'mme', 'out') { New-Item -ItemType Directory "$Dir\$d" -ErrorAction Stop | Out-Null }
tar.exe -x -f $Zip -C "$Dir\app" --strip-components=1
if ($LASTEXITCODE) { "unpack failed"; exit 1 }
if ($Candidate) {
    Get-FileHash $Zip | Format-List
    Get-Item "$Dir\app\README.txt", "$Dir\app\licenses\README.md" -ErrorAction Stop | Out-Null
    $runtime = Get-Content "$Dir\app\licenses\mingw-runtime\dlls.tsv" -ErrorAction Stop |
        ForEach-Object { ($_ -split "`t", 2)[0] }
    $expected = @('mds-app.exe', $shader) + @($runtime)
    $binaries = @(Get-ChildItem "$Dir\app" -File -Recurse -Force -ErrorAction Stop |
        Where-Object { $_.Extension -in '.exe', '.dll', '.lib', '.a' })
    if (Compare-Object $expected $binaries.Name -ErrorAction Stop) { throw "Unexpected packaged binaries: $($binaries.Name)" }
    foreach ($name in $expected) {
        "== dumpbin $name"
        $pe = & dumpbin /nologo /headers /dependents "$Dir\app\$name"
        $pe
        if ($LASTEXITCODE -or -not ($pe -match '^\s+8664 machine \(x64\)')) {
            throw "$name is not an x64 PE binary."
        }
        if ($pe -match '(?:MMDxShow|Bullet).*\.dll') { throw "$name imports a legacy product DLL." }
    }
}
foreach ($f in 'swing600.pmm', 'swing600-golden.pmm', 'chain8.pmd', 'chain8.pmx', 'chain8_ik.pmx', 'morph4.pmx') {
    Copy-Item "$fx\$f" "$Dir\scene\" -ErrorAction Stop
}
foreach ($f in "$fx\mmegold\anime.pmm", "$fx\mmegold\anime.fx", "$fx\chain8.pmx", "$fx\morph4.pmx",
               "$Root\rust\crates\mds-mmert\tests\data\blink.gif") {
    Copy-Item $f "$Dir\mme\" -ErrorAction Stop
}
(Get-Content "$fx\mmegold\anime.emm") -replace '^Pmd0 = .*anime\.fx', 'Pmd0 = anime.fx' |
    Set-Content -Encoding ASCII "$Dir\mme\anime.emm" -ErrorAction Stop

"== adapter (inferred: mds-app does not print it; its wgpu backend here is DX12)"
Get-CimInstance Win32_VideoController | % { "$($_.Name), driver $($_.DriverVersion)" }
Remove-Item Env:MDS_VKD3D_LIB -ErrorAction SilentlyContinue
Set-Location $Dir
foreach ($pmm in 'swing600', 'swing600-golden') {
    "== app\mds-app.exe --frame-dump scene\$pmm.pmm out $frames"
    & .\app\mds-app.exe --frame-dump "scene\$pmm.pmm" out @frames 2>&1 | % { "$_" }
    "exit $LASTEXITCODE"; if ($LASTEXITCODE) { exit 1 }
    foreach ($f in $frames) {
        $png = Get-Item "out\$pmm-$f.png" -ErrorAction Stop
        if ($png.Length -le 0) { throw "Empty frame: $png" }
        "dumped out/$pmm-$f.png $($png.Length) bytes"
    }
}
# Without the library beside the exe the MME runtime does not start and the dump fails.
"== app\mds-app.exe --frame-dump mme\anime.pmm out 0 3 (MDS_VKD3D_LIB unset)"
& .\app\mds-app.exe --frame-dump mme\anime.pmm out 0 3 2>&1 | % { "$_" }
"exit $LASTEXITCODE"; if ($LASTEXITCODE) { exit 1 }
foreach ($f in '0', '3') {
    $png = Get-Item "out\anime-$f.png" -ErrorAction Stop
    if ($png.Length -le 0) { throw "Empty frame: $png" }
    "dumped out/anime-$f.png $($png.Length) bytes"
}
if ($Candidate) {
    "== MME negative control (packaged shader DLL temporarily absent)"
    Rename-Item "app\$shader" "$shader.disabled" -ErrorAction Stop
    try {
        $noShader = & .\app\mds-app.exe --frame-dump mme\anime.pmm out 0 2>&1 | ForEach-Object { "$_" }
        $noShader
        if ($LASTEXITCODE -ne 1 -or -not ($noShader -match 'MME: vkd3d-shader: vkd3d-shader not found')) {
            throw 'The MME fixture did not report the expected missing shader error.'
        }
    } finally {
        Rename-Item "app\$shader.disabled" $shader -ErrorAction Stop
    }
}
exit 0
