$ErrorActionPreference = 'Continue'
Set-Location 'A:\Project\openfo3-int6'
$env:CARGO_BUILD_JOBS = '3'
$sw = [System.Diagnostics.Stopwatch]::StartNew()
& 'C:\Users\metal\.cargo\bin\cargo.exe' build --release -p fo3_viewer 1> 'A:\tmp\exe-11-build.out.log' 2> 'A:\tmp\exe-11-build.err.log'
$code = $LASTEXITCODE
$sw.Stop()
"DONE exit=$code dursec=$([math]::Round($sw.Elapsed.TotalSeconds,1))" | Out-File -Encoding ascii 'A:\tmp\exe-11-build.done'
