$ErrorActionPreference = 'Stop'
if (Test-Path 'A:\tmp\s2snap-w13') { Remove-Item -Recurse -Force 'A:\tmp\s2snap-w13' }
New-Item -ItemType Directory -Force 'A:\tmp\s2snap-w13' | Out-Null
if (Test-Path 'A:\tmp\s2snap-w13.tar') { Remove-Item -Force 'A:\tmp\s2snap-w13.tar' }
git -C A:\Project\openfo3-s2-w13 archive --format=tar -o A:\tmp\s2snap-w13.tar fae132c4eea37f88129a2f9c54bb71ec65d2eb80
if ($LASTEXITCODE -ne 0) { throw 'git archive failed' }
tar -xf A:\tmp\s2snap-w13.tar -C A:\tmp\s2snap-w13
if ($LASTEXITCODE -ne 0) { throw 'tar extract failed' }
$now = Get-Date
Get-ChildItem -Recurse -Force 'A:\tmp\s2snap-w13' | ForEach-Object { $_.LastWriteTime = $now }
Get-ChildItem -Recurse -File 'A:\tmp\s2snap-w13\crates\fo3_nif\src' | Select-Object -First 3 FullName, LastWriteTime | Format-Table -AutoSize | Out-String | Write-Output
Write-Output 'SNAP_OK'
(Get-ChildItem -Recurse -File 'A:\tmp\s2snap-w13').Count
