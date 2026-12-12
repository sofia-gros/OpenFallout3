Set-Location A:\Project\openfo3-integrate
& C:\Users\metal\.cargo\bin\cargo.exe test --offline -p fo3_physics -p fo3_gamebryo_core -p fo3_render > A:\Project\mg39_test_int.log 2>&1
Write-Output "EXIT=$LASTEXITCODE"
Get-Content A:\Project\mg39_test_int.log -Tail 40
