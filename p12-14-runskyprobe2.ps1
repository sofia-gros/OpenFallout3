$ErrorActionPreference = 'Continue'
Set-Location 'A:\Project\openfo3-p12-surface'
$exe = Get-ChildItem -Recurse -Filter 'fo3_viewer-*.exe' 'target\debug\build' | Where-Object { $_.FullName -match 'out' } | Select-Object -First 1
if (-not $exe) { $exe = Get-ChildItem -Recurse -Filter 'fo3_viewer-*.exe' 'target\debug\deps' | Select-Object -First 1 }
Write-Output ("exe=" + $exe.FullName)
$log = 'A:\Project\openfo3-re\staging\p12-14-skyprobe2.log'
& $exe.FullName probe_sky_nif --nocapture 2>&1 | Out-File -Encoding utf8 $log
Write-Output "test-exit=$LASTEXITCODE"
Write-Output 'RUN-DONE'
