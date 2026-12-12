$env:CARGO_BUILD_JOBS = "2"
$env:CARGO_TARGET_DIR = "A:\tmp\s2t-w37"
Set-Location "A:\Project\openfo3-s2-w37"
& "C:\Users\metal\.cargo\bin\cargo.exe" check -p fo3_gamebryo_core 2>&1 | Select-Object -Last 5
Write-Output "CHECK_EXIT=$LASTEXITCODE"
& "C:\Users\metal\.cargo\bin\cargo.exe" test -p fo3_gamebryo_core 2>&1 | Select-String "test result|running \d+ tests" | ForEach-Object { $_.Line }
Write-Output "TEST_EXIT=$LASTEXITCODE"
