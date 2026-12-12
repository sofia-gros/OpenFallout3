$cmd = 'powershell -NoProfile -ExecutionPolicy Bypass -File A:\Project\openfo3-re\staging\s2-batch-recfin-b2.ps1'
$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cmd }
Write-Output ('PID=' + $r.ProcessId + ' RC=' + $r.ReturnValue)
