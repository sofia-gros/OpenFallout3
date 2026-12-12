$ErrorActionPreference = "Continue"
$log = "A:\tmp\s2batch-loadsave-t3-1-main.log"
function Tele($tag) {
  $os = Get-CimInstance Win32_OperatingSystem
  $ram = [math]::Round((1-$os.FreePhysicalMemory/$os.TotalVisibleMemorySize)*100,1)
  $gpu = & nvidia-smi --format=csv --query-gpu=temperature.gpu 2>$null | Select-Object -Last 1
  $a = [math]::Round((Get-PSDrive A).Free/1GB,1)
  $c = [math]::Round((Get-PSDrive C).Free/1GB,1)
  "TELE $tag RAMpct=$ram GPUtemp=$gpu AfreeGB=$a CfreeGB=$c time=$(Get-Date -Format o)" | Tee-Object -FilePath $log -Append
}
Tele "before"
Set-Location "A:\Project\openfo3-s2-w13"
& git rev-parse ceb64eebb6a691be301328f73b7f390131d5ef97 2>&1 | Tee-Object -FilePath $log -Append
if (Test-Path "A:\tmp\s2snap-w13") { Remove-Item "A:\tmp\s2snap-w13" -Recurse -Force }
New-Item -ItemType Directory -Path "A:\tmp\s2snap-w13" -Force | Out-Null
& git archive --format=tar -o "A:\tmp\s2batch-loadsave-t3-1.tar" ceb64eebb6a691be301328f73b7f390131d5ef97 2>&1 | Tee-Object -FilePath $log -Append
Set-Location "A:\tmp\s2snap-w13"
& tar -xf "A:\tmp\s2batch-loadsave-t3-1.tar" 2>&1 | Tee-Object -FilePath $log -Append
"EXTRACT_DONE files=$((Get-ChildItem -Recurse -File).Count)" | Tee-Object -FilePath $log -Append
$now = Get-Date
Get-ChildItem -Recurse | ForEach-Object { $_.LastWriteTime = $now }
Get-ChildItem -Recurse -File | ForEach-Object { $_.LastWriteTime = $now }
"MTIMES_RESET $now" | Tee-Object -FilePath $log -Append
$env:CARGO_BUILD_JOBS = "3"
$env:CARGO_TARGET_DIR = "A:\tmp\s2t-snap-w13"
$env:CARGO_TERM_COLOR = "never"
Tele "pre-build"
& "C:\Users\metal\.cargo\bin\cargo.exe" check -p fo3_nif 2>&1 | Tee-Object -FilePath "A:\tmp\s2batch-loadsave-t3-1-check.log"
"CHECK_EXIT=$LASTEXITCODE" | Tee-Object -FilePath $log -Append
Tele "mid"
& "C:\Users\metal\.cargo\bin\cargo.exe" test -p fo3_nif 2>&1 | Tee-Object -FilePath "A:\tmp\s2batch-loadsave-t3-1-test.log"
"TEST_EXIT=$LASTEXITCODE" | Tee-Object -FilePath $log -Append
Tele "after"
"DONE" | Tee-Object -FilePath $log -Append
