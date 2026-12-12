$out = 'A:\tmp\s2batch-ca40-probe.txt'
$lines = @()
Get-CimInstance Win32_Process -Filter "Name='cargo.exe' or Name='rustc.exe'" | ForEach-Object { $lines += ("PROC " + $_.ProcessId + " " + $_.Name + " " + $_.CommandLine) }
if ($lines.Count -eq 0) { $lines += 'PROC none' }
$os = Get-CimInstance Win32_OperatingSystem
$ramPct = [math]::Round(100 * (1 - $os.FreePhysicalMemory / $os.TotalVisibleMemorySize), 1)
$gpu = (& nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader 2>$null)
$da = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='A:'"
$dc = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
$lines += "RAM_PCT=$ramPct GPU_TEMP=$gpu A_FREE_GB=$([math]::Round($da.FreeSpace/1GB,1)) C_FREE_GB=$([math]::Round($dc.FreeSpace/1GB,1)) TIME=$(Get-Date -Format o)"
$lines += "SNAP_EXISTS=$(Test-Path 'A:\tmp\s2snap-w05')"
$lines | Set-Content -Encoding ASCII $out
