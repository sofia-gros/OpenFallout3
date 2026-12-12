$ErrorActionPreference = "Continue"
$lock = "A:\tmp\s2snap-w27.batch-gen-s001-sl3.lock"
Set-Content -Path $lock -Value "batch-gen-s001-sl3" -Encoding ASCII
if (Test-Path "A:\tmp\s2snap-w27") { Remove-Item -Recurse -Force "A:\tmp\s2snap-w27" }
New-Item -ItemType Directory -Force "A:\tmp\s2snap-w27" | Out-Null
Set-Location "A:\Project\openfo3-s2-w27"
git archive b90c0b173f8b5e0e8417b8589761aa87ab568b6e --format=tar --output=A:\tmp\s2snap-w27.tar
if ($LASTEXITCODE -ne 0) { Write-Output "ARCHIVE-FAIL"; Remove-Item -Force $lock; exit 9 }
Set-Location "A:\tmp\s2snap-w27"
tar -xf A:\tmp\s2snap-w27.tar
if ($LASTEXITCODE -ne 0) { Write-Output "EXTRACT-FAIL"; Remove-Item -Force $lock; exit 9 }
$now = Get-Date
Get-ChildItem -Recurse -Force "A:\tmp\s2snap-w27" | ForEach-Object { $_.LastWriteTime = $now }
Write-Output "SNAPSHOT-READY"
$os = Get-CimInstance Win32_OperatingSystem
Write-Output ("MID RAMfreeGB=" + [math]::Round($os.FreePhysicalMemory/1MB,1))
Get-PSDrive A,C | ForEach-Object { Write-Output ($_.Name + ":freeGB=" + [math]::Round($_.Free/1GB,1)) }
$env:CARGO_BUILD_JOBS = "2"
$env:CARGO_TARGET_DIR = "A:\tmp\s2t-snap-w27"
cargo check -p fo3_gamebryo_core > A:\tmp\s2-batch-gen-s001-sl3-check.log 2>&1
Write-Output ("CHECK-EXIT=" + $LASTEXITCODE)
cargo test -p fo3_gamebryo_core > A:\tmp\s2-batch-gen-s001-sl3-test.log 2>&1
Write-Output ("TEST-EXIT=" + $LASTEXITCODE)
Remove-Item -Force $lock
Write-Output "DONE"
