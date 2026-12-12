# S2-BATCH-S003-RECOVERY-FIN Batch 1: NEXT28-FIX commit 78aea29
$ErrorActionPreference = 'Continue'
$commit = '78aea298673889ec02d3eb22f50cc2cc3d865fd3'
$repo = 'A:\Project\openfo3-s2-w01'
$snap = 'A:\tmp\s2snap-w01'
$target = 'A:\tmp\s2t-snap-w01'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$result = 'A:\tmp\s2batch-recfin-b1-result.txt'
$checklog = 'A:\tmp\s2batch-recfin-b1-check.log'
$testlog = 'A:\tmp\s2batch-recfin-b1-test.log'
function Log($m) { Add-Content -Path $result -Value $m }
Set-Content -Path $result -Value 'START'
try {
  # Telemetry
  $os = Get-CimInstance Win32_OperatingSystem
  $ramPct = [math]::Round((1 - $os.FreePhysicalMemory / $os.TotalVisibleMemorySize) * 100, 1)
  Log ("RAM_USED_PCT=" + $ramPct)
  $gpu = & nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null
  Log ("GPU_TEMP_C=" + $gpu)
  $da = Get-PSDrive A; $dc = Get-PSDrive C
  Log ("A_FREE_GB=" + [math]::Round($da.Free / 1GB, 1))
  Log ("C_FREE_GB=" + [math]::Round($dc.Free / 1GB, 1))
  # Fresh snapshot dir
  if (Test-Path $snap) { Remove-Item -Recurse -Force $snap }
  New-Item -ItemType Directory -Path $snap | Out-Null
  $tar = 'A:\tmp\s2snap-recfin-b1.tar'
  Push-Location $repo
  & git archive --format=tar -o $tar $commit
  Log ("GIT_ARCHIVE_EXIT=" + $LASTEXITCODE)
  Pop-Location
  & tar -xf $tar -C $snap
  Log ("TAR_EXIT=" + $LASTEXITCODE)
  Remove-Item -Force $tar
  # Reset all extracted mtimes to now
  $now = Get-Date
  Get-ChildItem -Recurse -Force $snap | ForEach-Object { $_.LastWriteTime = $now }
  (Get-Item $snap).LastWriteTime = $now
  Log 'SNAPSHOT_READY'
  $env:CARGO_TARGET_DIR = $target
  $env:CARGO_BUILD_JOBS = '3'
  Push-Location $snap
  & $cargo check -p fo3_esm *> $checklog
  Log ("CHECK_EXIT=" + $LASTEXITCODE)
  & $cargo test -p fo3_esm *> $testlog
  Log ("TEST_EXIT=" + $LASTEXITCODE)
  Pop-Location
  Log 'DONE'
} catch {
  Log ("ERROR=" + $_.Exception.Message)
  Log 'DONE_WITH_ERROR'
}
