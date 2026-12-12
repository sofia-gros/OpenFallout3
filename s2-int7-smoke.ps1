$log = 'A:\Project\openfo3-re\staging\s2-int7-smoke.log'
$os = Get-CimInstance Win32_OperatingSystem
$ram = [math]::Round(100*(1-$os.FreePhysicalMemory/$os.TotalVisibleMemorySize),1)
$a = Get-PSDrive A
$c = Get-PSDrive C
"RAM_PCT=$ram" | Out-File $log -Encoding ascii
"A_FREE_GB=$([math]::Round($a.Free/1GB,1))" | Out-File $log -Append -Encoding ascii
"C_FREE_GB=$([math]::Round($c.Free/1GB,1))" | Out-File $log -Append -Encoding ascii
$gpu = & nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader
"GPU_TEMP=$gpu" | Out-File $log -Append -Encoding ascii
if ($ram -gt 85) { "RAM_GATE_FAIL" | Out-File $log -Append -Encoding ascii; exit 9 }
"SMOKE_START" | Out-File $log -Append -Encoding ascii
cmd /c "cd /d A:\Project\openfo3-int6 && set ""CARGO_BUILD_JOBS=3"" && C:\Users\metal\.cargo\bin\cargo.exe check -p fo3_esm -p fo3_ui -p fo3_nif >> A:\Project\openfo3-re\staging\s2-int7-smoke.log 2>&1"
"CARGO_EXIT=$LASTEXITCODE" | Out-File $log -Append -Encoding ascii
"SMOKE_DONE" | Out-File $log -Append -Encoding ascii
