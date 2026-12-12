$ErrorActionPreference = 'Stop'
$head = git -C A:\Project\openfo3-s2-w55 rev-parse HEAD
Write-Output "W55_HEAD=$head"
$os = Get-CimInstance Win32_OperatingSystem
$ramFree = [math]::Round($os.FreePhysicalMemory / 1MB, 2)
Write-Output "TELE_BEFORE RAM_FREE_GB=$ramFree"
foreach ($d in 'A','C') { $p = Get-PSDrive $d; Write-Output ("TELE_BEFORE DISK_{0}_FREE_GB={1}" -f $d, [math]::Round($p.Free / 1GB, 2)) }
$gpu = & nvidia-smi --format=csv,noheader --query-gpu=temperature.gpu,memory.used,memory.total
Write-Output "TELE_BEFORE GPU=$gpu"
if (Test-Path 'A:\tmp\s2snap-w55.lock') { throw 'lock already present' }
New-Item -ItemType File -Force 'A:\tmp\s2snap-w55.lock' | Out-Null
if (Test-Path 'A:\tmp\s2snap-w55') { Remove-Item -Recurse -Force 'A:\tmp\s2snap-w55' }
New-Item -ItemType Directory -Force 'A:\tmp\s2snap-w55' | Out-Null
if (Test-Path 'A:\tmp\s2snap-w55.tar') { Remove-Item -Force 'A:\tmp\s2snap-w55.tar' }
git -C A:\Project\openfo3-s2-w55 -c core.autocrlf=false archive --format=tar -o A:\tmp\s2snap-w55.tar 9229aabdf0cedb6bbc75ec849c55062c2711b46c
if ($LASTEXITCODE -ne 0) { throw 'git archive failed' }
Write-Output 'ARCHIVE_OK'
tar -xf A:\tmp\s2snap-w55.tar -C A:\tmp\s2snap-w55
if ($LASTEXITCODE -ne 0) { throw 'tar extract failed' }
$now = Get-Date
Get-ChildItem -Recurse -Force 'A:\tmp\s2snap-w55' | ForEach-Object { $_.LastWriteTime = $now }
Write-Output 'SNAP_OK'
(Get-ChildItem -Recurse -File 'A:\tmp\s2snap-w55').Count
