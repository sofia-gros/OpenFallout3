$ErrorActionPreference = 'Continue'
$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-w13'
$env:CARGO_BUILD_JOBS = '5'
Set-Location -LiteralPath 'A:\Project\openfo3-s2-w13'
& 'C:\Users\metal\.cargo\bin\cargo.exe' check -p fo3_nif *> 'A:\tmp\s2t-w13-check21.log'
Write-Output ('CHECK_EXIT=' + $LASTEXITCODE)
& 'C:\Users\metal\.cargo\bin\cargo.exe' test -p fo3_nif *> 'A:\tmp\s2t-w13-test21.log'
Write-Output ('TEST_EXIT=' + $LASTEXITCODE)
