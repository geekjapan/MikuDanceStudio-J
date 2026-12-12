# Rust MSVC のリンク環境と Git、Python、Cargo を設定する。
$env:VSCMD_SKIP_SENDTELEMETRY="1"
$vs='C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools'
$tmp = cmd /c "`"$vs\VC\Auxiliary\Build\vcvars64.bat`" >nul && set"
foreach ($l in $tmp) { if ($l -match '^([^=]+)=(.*)$') { Set-Item -Path "env:$($matches[1])" -Value $matches[2] } }
$env:Path = "C:\Program Files\Git\cmd;C:\Python314;$env:USERPROFILE\.cargo\bin;$env:Path"
[Console]::OutputEncoding=[Text.Encoding]::UTF8
