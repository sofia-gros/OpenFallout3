$ErrorActionPreference = 'Continue'
Set-Location 'A:\tmp\s2snap-w55'
$cmd = 'set "CARGO_BUILD_JOBS=2" && set "CARGO_TARGET_DIR=A:\tmp\s2t-snap-w55" && C:\Users\metal\.cargo\bin\cargo.exe test -p fo3_gamebryo_core > A:\tmp\s2snap-w55-test.log 2>&1'
& cmd /c $cmd
Write-Output "CARGO_EXIT=$LASTEXITCODE"
Select-String -Path 'A:\tmp\s2snap-w55-test.log' -Pattern 'test result:' | ForEach-Object { $_.Line }
