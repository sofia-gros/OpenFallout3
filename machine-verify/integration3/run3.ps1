$ErrorActionPreference = 'Continue'
$env:FO3_TRACE = '1'
$env:FO3_MEMDUMP = '1'
$exe = 'A:\Project\openfo3-body32\target-i686\i686-pc-windows-msvc\debug\fo3_main.exe'
$wd = 'A:\Project\openfo3-body32\run3'
New-Item -ItemType Directory -Force -Path $wd | Out-Null
$out = Join-Path $wd 'stdout.txt'
$err = Join-Path $wd 'stderr.txt'
Remove-Item $out, $err -ErrorAction SilentlyContinue
$p = Start-Process -FilePath $exe -WorkingDirectory $wd -RedirectStandardOutput $out -RedirectStandardError $err -PassThru
$exited = $p.WaitForExit(60000)
if (-not $exited) {
    Write-Output 'RESULT: TIMEOUT after 60s, killing'
    $p.Kill()
    $p.WaitForExit()
} else {
    Write-Output ('RESULT: exited, code=' + $p.ExitCode)
}
Write-Output ('stdout bytes: ' + (Get-Item $out).Length)
Write-Output ('stderr bytes: ' + (Get-Item $err).Length)
