$ErrorActionPreference = 'Continue'
$tele = 'A:\tmp\s2batch-gen-s001-gi-gm-telemetry.txt'
$lock = 'A:\tmp\s2snap-w27.batch-gen-s001-gi-gm.lock'
if (Test-Path $lock) { 'LOCK_EXISTS_ABORT' | Set-Content -Encoding ASCII 'A:\tmp\s2batch-gen-s001-gi-gm.abort'; exit 9 }
'batch-gen-s001-gi-gm' | Set-Content -Encoding ASCII $lock
$os = Get-CimInstance Win32_OperatingSystem
$ramPct = [math]::Round(100 * (1 - $os.FreePhysicalMemory / $os.TotalVisibleMemorySize), 1)
$gpu = (& nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null)
$da = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='A:'"
$dc = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
"RAM_PCT=$ramPct GPU_TEMP=$gpu A_FREE_GB=$([math]::Round($da.FreeSpace/1GB,1)) C_FREE_GB=$([math]::Round($dc.FreeSpace/1GB,1)) TIME=$(Get-Date -Format o)" | Set-Content -Encoding ASCII $tele
$procs = Get-Process cargo,rustc -ErrorAction SilentlyContinue
"CARGO_PROCS_BEFORE=$(@($procs).Count)" | Add-Content -Encoding ASCII $tele

$snap = 'A:\tmp\s2snap-w27'
if (Test-Path $snap) { Remove-Item -Recurse -Force $snap }
New-Item -ItemType Directory -Force $snap | Out-Null
Set-Location 'A:\Project\openfo3-s2-w27'
& git archive --format=tar -o 'A:\tmp\s2batch-gen-s001-gi-gm.tar' 5395d449ece9a8423b63f1de646b1526e0acbbff
"git_archive_exit=$LASTEXITCODE" | Add-Content -Encoding ASCII $tele
Set-Location $snap
& tar.exe -xf 'A:\tmp\s2batch-gen-s001-gi-gm.tar'
"tar_exit=$LASTEXITCODE" | Add-Content -Encoding ASCII $tele
$now = Get-Date
Get-ChildItem -Recurse -Force $snap | ForEach-Object { $_.LastWriteTime = $now }
"snapshot_done=$(Get-Date -Format o)" | Add-Content -Encoding ASCII $tele

$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-snap-w27'
$env:CARGO_BUILD_JOBS = '2'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$p1 = Start-Process $cargo -ArgumentList 'check','-p','fo3_gamebryo_core' -WorkingDirectory $snap -RedirectStandardOutput 'A:\tmp\s2batch-gen-s001-gi-gm-check.out' -RedirectStandardError 'A:\tmp\s2batch-gen-s001-gi-gm-check.err' -Wait -PassThru -WindowStyle Hidden
"check_exit=$($p1.ExitCode)" | Set-Content -Encoding ASCII 'A:\tmp\s2batch-gen-s001-gi-gm-check.exit'
$osM = Get-CimInstance Win32_OperatingSystem
$ramPctM = [math]::Round(100 * (1 - $osM.FreePhysicalMemory / $osM.TotalVisibleMemorySize), 1)
$gpuM = (& nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null)
"MID RAM_PCT=$ramPctM GPU_TEMP=$gpuM TIME=$(Get-Date -Format o)" | Add-Content -Encoding ASCII $tele
$p2 = Start-Process $cargo -ArgumentList 'test','-p','fo3_gamebryo_core' -WorkingDirectory $snap -RedirectStandardOutput 'A:\tmp\s2batch-gen-s001-gi-gm-test.out' -RedirectStandardError 'A:\tmp\s2batch-gen-s001-gi-gm-test.err' -Wait -PassThru -WindowStyle Hidden
"test_exit=$($p2.ExitCode)" | Set-Content -Encoding ASCII 'A:\tmp\s2batch-gen-s001-gi-gm-test.exit'
$os2 = Get-CimInstance Win32_OperatingSystem
$ramPct2 = [math]::Round(100 * (1 - $os2.FreePhysicalMemory / $os2.TotalVisibleMemorySize), 1)
$gpu2 = (& nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null)
$da2 = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='A:'"
$dc2 = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
"POST RAM_PCT=$ramPct2 GPU_TEMP=$gpu2 A_FREE_GB=$([math]::Round($da2.FreeSpace/1GB,1)) C_FREE_GB=$([math]::Round($dc2.FreeSpace/1GB,1)) TIME=$(Get-Date -Format o)" | Add-Content -Encoding ASCII $tele
Remove-Item -Force $lock
'done' | Set-Content -Encoding ASCII 'A:\tmp\s2batch-gen-s001-gi-gm.done'
