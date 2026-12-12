$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = 'powershell -NoProfile -ExecutionPolicy Bypass -File A:\Project\openfo3-re\staging\s2batch-ca40.ps1' }
"PID=$($r.ProcessId) RC=$($r.ReturnValue)"
