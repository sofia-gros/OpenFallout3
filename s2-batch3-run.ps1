$ErrorActionPreference = "Continue"
$log = "A:\Project\openfo3-re\staging\s2-batch3-log.txt"
function Log($s) { Add-Content -Path $log -Value $s -Encoding ASCII; Write-Output $s }
function Telemetry($tag) {
  $os = Get-CimInstance Win32_OperatingSystem
  $memPct = [math]::Round((1 - ($os.FreePhysicalMemory / $os.TotalVisibleMemorySize)) * 100, 1)
  $commitUsed = $os.TotalVirtualMemorySize - $os.FreeVirtualMemory
  Log ("TELEMETRY " + $tag + " mem_used_pct=" + $memPct + " commit_used_kb=" + $commitUsed + " commit_total_kb=" + $os.TotalVirtualMemorySize)
  $gpu = & nvidia-smi --query-gpu=temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader 2>&1
  Log ("TELEMETRY " + $tag + " gpu=" + $gpu)
  $da = Get-PSDrive A; $dc = Get-PSDrive C
  Log ("TELEMETRY " + $tag + " diskA_free_gb=" + [math]::Round($da.Free/1GB,2) + " diskC_free_gb=" + [math]::Round($dc.Free/1GB,2))
}
Set-Content -Path $log -Value "S2-BATCH-3 START" -Encoding ASCII
Telemetry "BEFORE"
$items = @(
  @{ W="w17"; Dir="A:\Project\openfo3-s2-w17"; Head="a9b429e"; Crates=@("fo3_gamebryo_core") },
  @{ W="w28"; Dir="A:\Project\openfo3-s2-w28"; Head="796eb30"; Crates=@("fo3_gamebryo_core") },
  @{ W="w29"; Dir="A:\Project\openfo3-s2-w29"; Head="7d2e099"; Crates=@("fo3_gamebryo_core","fo3_nif") }
)
$idx = 0
foreach ($it in $items) {
  $idx++
  if ($idx -eq 2) { Telemetry "MID" }
  Log ("ITEM " + $it.W + " dir=" + $it.Dir + " expect_head=" + $it.Head)
  Set-Location $it.Dir
  $head = (& git rev-parse --short HEAD 2>&1 | Out-String).Trim()
  $full = (& git rev-parse HEAD 2>&1 | Out-String).Trim()
  $porc = (& git status --porcelain 2>&1 | Out-String).Trim()
  Log ("HEAD " + $it.W + " short=" + $head + " full=" + $full + " clean=" + ($porc -eq ""))
  if ($porc -ne "") { Log ("PORCELAIN " + $it.W + " " + $porc) }
  $env:CARGO_TARGET_DIR = "A:\tmp\s2t-" + $it.W
  $env:CARGO_BUILD_JOBS = "5"
  $cargo = "C:\Users\metal\.cargo\bin\cargo.exe"
  foreach ($crate in $it.Crates) {
    Log ("CHECK_START " + $it.W + " " + $crate)
    & $cargo check -p $crate 2>&1 | Tee-Object -FilePath ("A:\Project\openfo3-re\staging\s2-batch3-check-" + $it.W + "-" + $crate + ".log") | Out-Null
    Log ("CHECK_EXIT " + $it.W + " " + $crate + " " + $LASTEXITCODE)
    Log ("TEST_START " + $it.W + " " + $crate)
    & $cargo test -p $crate 2>&1 | Tee-Object -FilePath ("A:\Project\openfo3-re\staging\s2-batch3-test-" + $it.W + "-" + $crate + ".log") | Out-Null
    Log ("TEST_EXIT " + $it.W + " " + $crate + " " + $LASTEXITCODE)
  }
}
Telemetry "END"
Log "S2-BATCH-3 DONE"
