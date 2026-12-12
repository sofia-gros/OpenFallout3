$ErrorActionPreference = 'Continue'
$tele = 'A:\tmp\s2batch-ca38-telemetry.txt'
$os = Get-CimInstance Win32_OperatingSystem
$ramPct = [math]::Round(100 * (1 - $os.FreePhysicalMemory / $os.TotalVisibleMemorySize), 1)
$gpu = (& nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null)
$da = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='A:'"
$dc = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
"RAM_PCT=$ramPct GPU_TEMP=$gpu A_FREE_GB=$([math]::Round($da.FreeSpace/1GB,1)) C_FREE_GB=$([math]::Round($dc.FreeSpace/1GB,1)) TIME=$(Get-Date -Format o)" | Set-Content -Encoding ASCII $tele

$snap = 'A:\tmp\s2snap-w05'
if (Test-Path $snap) { Remove-Item -Recurse -Force $snap }
New-Item -ItemType Directory -Force $snap | Out-Null
Set-Location 'A:\Project\openfo3-s2-w05'
& git archive --format=tar -o 'A:\tmp\s2batch-ca38.tar' f182295623ea7269dd827e061f4090ee17992bc4
"git_archive_exit=$LASTEXITCODE" | Add-Content -Encoding ASCII $tele
Set-Location $snap
& tar.exe -xf 'A:\tmp\s2batch-ca38.tar'
"tar_exit=$LASTEXITCODE" | Add-Content -Encoding ASCII $tele
$now = Get-Date
Get-ChildItem -Recurse -Force $snap | ForEach-Object { $_.LastWriteTime = $now }
"snapshot_done=$(Get-Date -Format o)" | Add-Content -Encoding ASCII $tele

$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-snap-w05'
$env:CARGO_BUILD_JOBS = '3'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$p1 = Start-Process $cargo -ArgumentList 'check','-p','fo3_ui' -WorkingDirectory $snap -RedirectStandardOutput 'A:\tmp\s2batch-ca38-check.out' -RedirectStandardError 'A:\tmp\s2batch-ca38-check.err' -Wait -PassThru -WindowStyle Hidden
"check_exit=$($p1.ExitCode)" | Set-Content -Encoding ASCII 'A:\tmp\s2batch-ca38-check.exit'
$p2 = Start-Process $cargo -ArgumentList 'test','-p','fo3_ui' -WorkingDirectory $snap -RedirectStandardOutput 'A:\tmp\s2batch-ca38-test.out' -RedirectStandardError 'A:\tmp\s2batch-ca38-test.err' -Wait -PassThru -WindowStyle Hidden
"test_exit=$($p2.ExitCode)" | Set-Content -Encoding ASCII 'A:\tmp\s2batch-ca38-test.exit'
$os2 = Get-CimInstance Win32_OperatingSystem
$ramPct2 = [math]::Round(100 * (1 - $os2.FreePhysicalMemory / $os2.TotalVisibleMemorySize), 1)
$gpu2 = (& nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null)
"POST RAM_PCT=$ramPct2 GPU_TEMP=$gpu2 TIME=$(Get-Date -Format o)" | Add-Content -Encoding ASCII $tele
'done' | Set-Content -Encoding ASCII 'A:\tmp\s2batch-ca38.done'
