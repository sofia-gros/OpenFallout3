$ErrorActionPreference = 'Continue'
$log = 'A:\tmp\snap-build.log'
$cargo = 'C:\Users\metal\.rustup\toolchains\1.95.0-x86_64-pc-windows-msvc\bin\cargo.exe'
$env:CARGO_TARGET_DIR = 'A:\Project\openfo3-snap-20261206\target'
Remove-Item Env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS -ErrorAction SilentlyContinue
Set-Location 'A:\Project\openfo3-snap-20261206'
function Log($m) { Add-Content -Path $log -Value $m -Encoding ASCII }
& $cargo build --release -p fo3_viewer 2>&1 | Out-File -FilePath 'A:\tmp\snap-build-release4.log' -Encoding utf8
Log ('release build tc1.95 exit=' + $LASTEXITCODE)
Log ('A free bytes=' + (Get-PSDrive A).Free)
