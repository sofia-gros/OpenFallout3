$ErrorActionPreference = 'Continue'
$log = 'A:\tmp\snap-build.log'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$env:CARGO_TARGET_DIR = 'A:\Project\openfo3-snap-20261206\target'
Set-Location 'A:\Project\openfo3-snap-20261206'
function Log($m) { Add-Content -Path $log -Value $m -Encoding ASCII }
& $cargo build --release -p fo3_viewer 2>&1 | Out-File -FilePath 'A:\tmp\snap-build-release2.log' -Encoding utf8
Log ('release build retry exit=' + $LASTEXITCODE)
Log ('A free bytes=' + (Get-PSDrive A).Free)
Log 'release retry done'
