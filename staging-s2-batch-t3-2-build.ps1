$env:CARGO_BUILD_JOBS = '3'
$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-snap-w13'
Set-Location 'A:\tmp\s2snap-w13'
& 'C:\Users\metal\.cargo\bin\cargo.exe' check -p fo3_nif 1> 'A:\tmp\s2-batch-t3-2-check.log' 2>&1
Write-Output "CHECK_EXIT=$LASTEXITCODE"
& 'C:\Users\metal\.cargo\bin\cargo.exe' test -p fo3_nif 1> 'A:\tmp\s2-batch-t3-2-test.log' 2>&1
Write-Output "TEST_EXIT=$LASTEXITCODE"
Write-Output 'BUILD_SCRIPT_DONE'
