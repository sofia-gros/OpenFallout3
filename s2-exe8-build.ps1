$ErrorActionPreference = 'Continue'
$env:CARGO_BUILD_JOBS = '3'
$sw = [System.Diagnostics.Stopwatch]::StartNew()
$p = Start-Process -FilePath 'C:\Users\metal\.cargo\bin\cargo.exe' -ArgumentList 'build','--release','-p','fo3_viewer' -WorkingDirectory 'A:\Project\openfo3-int6' -NoNewWindow -Wait -PassThru -RedirectStandardOutput 'A:\tmp\s2-exe8-build.out.log' -RedirectStandardError 'A:\tmp\s2-exe8-build.err.log'
$sw.Stop()
"DONE EXIT=$($p.ExitCode) DURSEC=$([math]::Round($sw.Elapsed.TotalSeconds,1))" | Set-Content -Path 'A:\tmp\s2-exe8-build.done' -Encoding ASCII
