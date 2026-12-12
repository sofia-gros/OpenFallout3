$cmd = 'powershell -NoProfile -ExecutionPolicy Bypass -File A:\Project\openfo3-re\staging\s2batch-ca37.ps1'
$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cmd }
Write-Output ('PID=' + $r.ProcessId + ' RC=' + $r.ReturnValue)
