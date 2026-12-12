$ErrorActionPreference = "Continue"
$log = "A:\tmp\batch-rehome-gde-gfg-fix-main.log"
function Log($m) { $m | Out-File -FilePath $log -Append -Encoding ascii; Write-Output $m }
$lockPath = "A:\tmp\s2snap-w35.batch-rehome-gde-gfg-fix.lock"
$snap = "A:\tmp\s2snap-w35"
$target = "A:\tmp\s2t-snap-w35"
$repo = "A:\Project\openfo3-s2-w35"
$commit = "688c04f73d14220b6f27aba6d811a23cc3114a2d"
$cargo = "C:\Users\metal\.cargo\bin\cargo.exe"
$foreign = Get-ChildItem "A:\tmp" -Filter "s2snap-w35.*.lock" -ErrorAction SilentlyContinue | Where-Object { $_.FullName -ne $lockPath }
if ($foreign) { Log ("FOREIGN LOCK PRESENT: " + ($foreign.Name -join ",")); exit 3 }
"batch-rehome-gde-gfg-fix $commit" | Out-File -FilePath $lockPath -Encoding ascii
Log "LOCK WRITTEN $lockPath"
try {
  $conflict = Get-Process cargo,rustc -ErrorAction SilentlyContinue
  if ($conflict) { Log ("CARGO CONFLICT: " + ($conflict.ProcessName -join ",")); exit 5 }
  Log "NO CARGO CONFLICT"
  $os = Get-CimInstance Win32_OperatingSystem
  Log ("TELE-BEFORE FreeRAMGB=" + [math]::Round($os.FreePhysicalMemory/1MB,2) + " TotalRAMGB=" + [math]::Round($os.TotalVisibleMemorySize/1MB,2))
  Get-PSDrive A,C | ForEach-Object { Log ("TELE-BEFORE Drive " + $_.Name + " FreeGB=" + [math]::Round($_.Free/1GB,2)) }
  $gpu = & nvidia-smi --format=csv --query-gpu=temperature.gpu,memory.used,memory.total,utilization.gpu 2>$null
  Log ("TELE-BEFORE GPU: " + ($gpu -join " | "))
  $cfree = (Get-PSDrive C).Free/1GB
  if ($cfree -lt 30.0) { Log "STOP C DRIVE BELOW 30 GB"; exit 4 }
  if (Test-Path $snap) { Remove-Item $snap -Recurse -Force }
  New-Item -ItemType Directory -Path $snap | Out-Null
  $tar = "A:\tmp\batch-rehome-gde-gfg-fix.tar"
  if (Test-Path $tar) { Remove-Item $tar -Force }
  & git -C $repo archive --format=tar -o $tar $commit 2>&1 | Out-File -FilePath $log -Append -Encoding ascii
  Log ("GIT ARCHIVE EXIT=" + $LASTEXITCODE)
  & tar -xf $tar -C $snap 2>&1 | Out-File -FilePath $log -Append -Encoding ascii
  Log ("TAR EXTRACT EXIT=" + $LASTEXITCODE)
  $blob = & git -C $repo rev-parse "$commit`:crates/fo3_gamebryo_core/src/extra_data.rs"
  Log ("BLOB extra_data.rs=" + $blob)
  $now = Get-Date
  Get-ChildItem $snap -Recurse -Force | ForEach-Object { $_.LastWriteTime = $now; $_.CreationTime = $now }
  Log "MTIMES RESET DONE"
  $env:CARGO_BUILD_JOBS = "2"
  $env:CARGO_TARGET_DIR = $target
  Push-Location $snap
  & $cargo check -p fo3_gamebryo_core > "A:\tmp\batch-rehome-gde-gfg-fix-check.log" 2>&1
  Log ("CHECK EXIT=" + $LASTEXITCODE)
  $os2 = Get-CimInstance Win32_OperatingSystem
  Log ("TELE-MID FreeRAMGB=" + [math]::Round($os2.FreePhysicalMemory/1MB,2))
  Get-PSDrive A,C | ForEach-Object { Log ("TELE-MID Drive " + $_.Name + " FreeGB=" + [math]::Round($_.Free/1GB,2)) }
  $gpu2 = & nvidia-smi --format=csv --query-gpu=temperature.gpu,memory.used,memory.total,utilization.gpu 2>$null
  Log ("TELE-MID GPU: " + ($gpu2 -join " | "))
  & $cargo test -p fo3_gamebryo_core > "A:\tmp\batch-rehome-gde-gfg-fix-test.log" 2>&1
  Log ("TEST EXIT=" + $LASTEXITCODE)
  Pop-Location
  Log "DONE"
} finally {
  Remove-Item $lockPath -Force -ErrorAction SilentlyContinue
  Log "LOCK REMOVED"
}
