$ErrorActionPreference = 'Continue'
$repo = 'A:\Project\openfo3-snap-20261206'
$log = 'A:\tmp\snap-build.log'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$env:CARGO_TARGET_DIR = 'A:\Project\openfo3-snap-20261206\target'
Set-Location $repo
function Log($m) { Add-Content -Path $log -Value $m -Encoding ASCII }
Set-Content -Path $log -Value ('build start ' + (Get-Date -Format 'HH:mm:ss')) -Encoding ASCII
& $cargo build --workspace 2>&1 | Out-File -FilePath 'A:\tmp\snap-build-debug.log' -Encoding utf8
Log ('debug build exit=' + $LASTEXITCODE)
Log ('A free bytes=' + (Get-PSDrive A).Free)
if ($LASTEXITCODE -eq 0) {
  & $cargo build --release -p fo3_viewer 2>&1 | Out-File -FilePath 'A:\tmp\snap-build-release.log' -Encoding utf8
  Log ('release build exit=' + $LASTEXITCODE)
} else {
  Log 'release build skipped (debug build failed)'
}
Log ('A free bytes=' + (Get-PSDrive A).Free)
Log ('build script done ' + (Get-Date -Format 'HH:mm:ss'))
