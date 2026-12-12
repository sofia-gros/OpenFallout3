$os = Get-CimInstance Win32_OperatingSystem
$ramFree = [math]::Round($os.FreePhysicalMemory / 1MB, 2)
Write-Output "TELE RAM_FREE_GB=$ramFree"
foreach ($d in 'A','C') { $p = Get-PSDrive $d; Write-Output ("TELE DISK_{0}_FREE_GB={1}" -f $d, [math]::Round($p.Free / 1GB, 2)) }
$gpu = & nvidia-smi --format=csv,noheader --query-gpu=temperature.gpu,memory.used,memory.total
Write-Output "TELE GPU=$gpu"
