$ErrorActionPreference = 'Continue'
$log = 'A:\Project\openfo3-re\staging\s2-batch8-log.txt'
function W($s) { Add-Content -Path $log -Value $s -Encoding ASCII }
function Tele($tag) {
  $os = Get-CimInstance Win32_OperatingSystem
  $tot = $os.TotalVisibleMemorySize; $free = $os.FreePhysicalMemory
  $usedPct = [math]::Round((($tot - $free) * 100.0 / $tot), 1)
  $cs = Get-CimInstance Win32_PageFileUsage -ErrorAction SilentlyContinue
  $commitUsed = 0; $commitTot = 0
  $perf = Get-Counter '\Memory\Committed Bytes','\Memory\Commit Limit' -ErrorAction SilentlyContinue
  if ($perf) { $commitUsed = [int64]$perf.CounterSamples[0].CookedValue; $commitTot = [int64]$perf.CounterSamples[1].CookedValue }
  $gpu = & nvidia-smi --query-gpu=temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader 2>$null
  $da = Get-PSDrive A; $dc = Get-PSDrive C
  $aGB = [math]::Round($da.Free/1GB,2); $cGB = [math]::Round($dc.Free/1GB,2)
  W ("TELEMETRY $tag mem_used_pct=$usedPct commit=$commitUsed/$commitTot gpu=[$gpu] diskA_free_GB=$aGB diskC_free_GB=$cGB")
}
Set-Content -Path $log -Value 'S2-BATCH-8 start' -Encoding ASCII
Tele 'BEFORE'
Set-Location 'A:\Project\openfo3-s2-w08'
$head = & git rev-parse HEAD 2>&1
W ("HEAD=$head")
$st = & git status --porcelain 2>&1
W ("STATUS_PORCELAIN_LINES=" + @($st).Count)
if ($st) { $st | ForEach-Object { W ("STATUS: $_") } }
$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-w08'
$env:CARGO_BUILD_JOBS = '5'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
& $cargo check -p fo3_ui *> 'A:\Project\openfo3-re\staging\s2-batch8-check-fo3_ui.log'
W ("CHECK_FO3_UI_EXIT=$LASTEXITCODE")
& $cargo test -p fo3_ui *> 'A:\Project\openfo3-re\staging\s2-batch8-test-fo3_ui.log'
W ("TEST_FO3_UI_EXIT=$LASTEXITCODE")
Tele 'MID'
& $cargo check -p fo3_bsa *> 'A:\Project\openfo3-re\staging\s2-batch8-check-fo3_bsa.log'
W ("CHECK_FO3_BSA_EXIT=$LASTEXITCODE")
& $cargo test -p fo3_bsa *> 'A:\Project\openfo3-re\staging\s2-batch8-test-fo3_bsa.log'
W ("TEST_FO3_BSA_EXIT=$LASTEXITCODE")
Tele 'END'
W 'S2-BATCH-8 done'
