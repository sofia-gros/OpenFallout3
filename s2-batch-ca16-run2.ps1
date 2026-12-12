$now = Get-Date
Get-ChildItem -Recurse -File 'A:\tmp\s2snap-w05' | ForEach-Object { $_.LastWriteTime = $now }
$env:CARGO_BUILD_JOBS = '3'
$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-snap-w05'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
Set-Location 'A:\tmp\s2snap-w05'
& $cargo check -p fo3_ui > 'A:\tmp\s2-batch-ca16-check2.log' 2>&1
Write-Output "CHECK_EXIT=$LASTEXITCODE"
& $cargo test -p fo3_ui > 'A:\tmp\s2-batch-ca16-test2.log' 2>&1
Write-Output "TEST_EXIT=$LASTEXITCODE"
