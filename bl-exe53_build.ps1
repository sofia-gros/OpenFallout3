$ErrorActionPreference = 'Continue'
$dir = 'A:\Project\openfo3-int6\target\release'
$exe = Join-Path $dir 'fo3_viewer.exe'
$prev = Join-Path $dir 'fo3_viewer_prev.exe'
Copy-Item $exe $prev -Force
Write-Output ("PREV len={0} sha={1}" -f (Get-Item $prev).Length, (Get-FileHash $prev -Algorithm SHA256).Hash)
Set-Location A:\Project\openfo3-int6
Write-Output ("HEAD " + (git rev-parse HEAD))
& C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer 2>&1 | Select-Object -Last 5
Write-Output ("EXE len={0} sha={1}" -f (Get-Item $exe).Length, (Get-FileHash $exe -Algorithm SHA256).Hash)
Write-Output ("PREV-AFTER len={0} sha={1}" -f (Get-Item $prev).Length, (Get-FileHash $prev -Algorithm SHA256).Hash)
Write-Output ("HEAD-AFTER " + (git rev-parse HEAD))
Write-Output ("TRACKED-DIFF " + ((git diff --name-only HEAD) -join ','))
