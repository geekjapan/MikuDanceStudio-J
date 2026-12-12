param([Parameter(Mandatory)][string]$Bin)

$ErrorActionPreference = 'Stop'
$Bin = (Resolve-Path -LiteralPath $Bin).Path
$work = Join-Path ([IO.Path]::GetTempPath()) ("fx args " + [guid]::NewGuid())

function Test-OracleArguments([string]$Tool, [string[]]$Arguments, [string]$Diagnostic) {
    $info = [Diagnostics.ProcessStartInfo]::new((Join-Path $Bin "$Tool.exe"))
    $info.WorkingDirectory = $work
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    foreach ($arg in $Arguments) { $info.ArgumentList.Add($arg) }
    $process = [Diagnostics.Process]::Start($info)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(30000)) {
            $process.Kill()
            throw "$Tool が 30 秒以内に終了しませんでした"
        }
        if ($process.ExitCode -ne 2 -or $stdout.Result -cne '' -or $stderr.Result -cne "$Diagnostic`r`n") {
            throw "$Tool $Arguments exit=$($process.ExitCode) stdout=$($stdout.Result) stderr=$($stderr.Result)"
        }
        Write-Host "PASS $Tool $Arguments"
    } finally {
        $process.Dispose()
    }
}

New-Item -ItemType Directory -Path $work | Out-Null
try {
    [IO.File]::WriteAllBytes((Join-Path $work 'empty list.txt'), [byte[]](0xef, 0xbb, 0xbf, 0x20, 0x0d, 0x0a))
    Test-OracleArguments fx_reflect @() 'usage: fx_reflect [--no-mipmap] [--software-noopt] <file.fx>... [--list paths.txt]'
    Test-OracleArguments fx_reflect @('--list', 'empty list.txt') 'fx_reflect: cannot read list empty list.txt'
    Test-OracleArguments fx_reflect @('a.fx', '--list', 'missing.txt') 'fx_reflect: cannot read list missing.txt'
    $usage = 'usage: mme_passplan --root <corpus-root> --out <plan> <effect.fx>'
    $missing = 'cannot resolve the root or the effect path'
    $options = @('--root', '.', '--out', 'pass plan.txt')
    Test-OracleArguments mme_passplan @() $usage
    Test-OracleArguments mme_passplan ($options + @('a.fx', 'b.fx')) $usage
    Test-OracleArguments mme_passplan ($options + 'not found.fx') $missing
    Test-OracleArguments mme_passplan ($options + '--root') $missing
    if (Test-Path -LiteralPath (Join-Path $work 'pass plan.txt')) {
        throw '引数エラー時にプランが作成されました'
    }
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
