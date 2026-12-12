Set-Location A:\Project\openfo3-integrate
git status --porcelain
$h = (Get-FileHash crates\fo3_gamebryo_core\src\lib.rs -Algorithm SHA256).Hash.ToLower(); Write-Output "GBLIB $h"
& C:\Users\metal\.cargo\bin\cargo.exe test --offline -p fo3_physics -p fo3_gamebryo_core -p fo3_render > A:\Project\mg39_test_main.log 2>&1
Write-Output "EXIT=$LASTEXITCODE"
