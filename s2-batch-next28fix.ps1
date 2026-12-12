$ErrorActionPreference = "Continue"
$tele = "A:\tmp\s2batch-next28fix-telemetry.txt"
$done = "A:\tmp\s2batch-next28fix-done.txt"
Remove-Item $done -ErrorAction SilentlyContinue
function Tele($label) {
  $os = Get-CimInstance Win32_OperatingSystem
  $freePct = [math]::Round(100.0 * $os.FreePhysicalMemory / $os.TotalVisibleMemorySize, 1)
  $usedPct = [math]::Round(100.0 - $freePct, 1)
  $gpu = (& nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null)
  $da = Get-PSDrive A
  $dc = Get-PSDrive C
  $line = "$label RAMused=$usedPct% GPUtemp=$gpu A_freeGB=$([math]::Round($da.Free/1GB,1)) C_freeGB=$([math]::Round($dc.Free/1GB,1))"
  Add-Content $tele $line
}
Set-Content $tele "S2-BATCH-S003-NEXT28-FIX telemetry"
Tele "pre-build"
# Snapshot: fresh extract of commit 78aea29
$snap = "A:\tmp\s2snap-w01"
if (Test-Path $snap) { Remove-Item $snap -Recurse -Force }
New-Item -ItemType Directory $snap | Out-Null
$tar = "A:\tmp\s2snap-next28fix.tar"
Remove-Item $tar -ErrorAction SilentlyContinue
& git -C A:\Project\openfo3-s2-w01 archive --format=tar -o $tar 78aea298673889ec02d3eb22f50cc2cc3d865fd3
Add-Content $tele "git archive exit=$LASTEXITCODE"
& tar.exe -xf $tar -C $snap
Add-Content $tele "tar extract exit=$LASTEXITCODE"
$now = Get-Date
Get-ChildItem $snap -Recurse -Force | ForEach-Object { $_.LastWriteTime = $now }
Get-Item $snap | ForEach-Object { $_.LastWriteTime = $now }
$env:CARGO_BUILD_JOBS = "3"
$env:CARGO_TARGET_DIR = "A:\tmp\s2t-snap-w01"
$cargo = "C:\Users\metal\.cargo\bin\cargo.exe"
& $cargo check -p fo3_esm --manifest-path "$snap\Cargo.toml" *> "A:\tmp\s2batch-next28fix-check.log"
$checkExit = $LASTEXITCODE
Tele "post-check"
& $cargo test -p fo3_esm --manifest-path "$snap\Cargo.toml" *> "A:\tmp\s2batch-next28fix-test.log"
$testExit = $LASTEXITCODE
Tele "post-test"
Set-Content $done "check_exit=$checkExit test_exit=$testExit"
