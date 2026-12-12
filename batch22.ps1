$ErrorActionPreference = "Continue"
function Tele($tag) {
  $os = Get-CimInstance Win32_OperatingSystem
  $used = [math]::Round((1 - $os.FreePhysicalMemory/$os.TotalVisibleMemorySize)*100,1)
  $cpu = (Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average
  $gpu = & nvidia-smi --query-gpu=temperature.gpu,utilization.gpu,power.draw,memory.used --format=csv,noheader 2>&1
  $da = [math]::Round((Get-PSDrive A).Free/1GB,2); $dc = [math]::Round((Get-PSDrive C).Free/1GB,2)
  Write-Output "TELE $tag mem_used_pct=$used cpu_pct=$cpu gpu=$gpu diskA_GB=$da diskC_GB=$dc"
}
Tele "before"
Set-Location A:\Project\openfo3-s2-w27
Write-Output ("HEAD=" + (& git rev-parse HEAD))
Write-Output ("BRANCH=" + (& git rev-parse --abbrev-ref HEAD))
Write-Output ("STATUS_LINES=" + ((& git status --porcelain | Measure-Object).Count))
$env:CARGO_TARGET_DIR = "A:\tmp\s2t-w27"
$env:CARGO_BUILD_JOBS = "5"
$cargo = "C:\Users\metal\.cargo\bin\cargo.exe"
& $cargo check -p fo3_render -p fo3_nif 2>&1 | Tee-Object -FilePath A:\tmp\s2t-w27-check22.log | Select-Object -Last 20
Write-Output "CHECK_EXIT=$LASTEXITCODE"
Tele "mid"
& $cargo test -p fo3_render -p fo3_nif 2>&1 | Tee-Object -FilePath A:\tmp\s2t-w27-test22.log | Select-Object -Last 60
Write-Output "TEST_EXIT=$LASTEXITCODE"
Tele "end"
