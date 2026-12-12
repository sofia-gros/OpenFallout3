$ErrorActionPreference = 'Continue'
$lock = 'A:\tmp\s2-batch-setters-core.lock'
Set-Content -Path $lock -Value 'S2-BATCH-SETTERS-CORE' -Encoding ASCII
$tip = 'b87c2ab65b36a2e1841fbdcb1421454ca41aad21'
$snap = 'A:\tmp\s2snap-w52'
$tar = 'A:\tmp\s2snap-w52-core.tar'
Set-Location 'A:\Project\openfo3-s2-w52'
& git -c core.autocrlf=false archive -o $tar $tip
Write-Output ('ARCHIVE_EXIT ' + $LASTEXITCODE)
if (Test-Path $snap) { Remove-Item $snap -Recurse -Force }
New-Item -ItemType Directory -Path $snap | Out-Null
& tar -xf $tar -C $snap
Write-Output ('EXTRACT_EXIT ' + $LASTEXITCODE)
$now = Get-Date
Get-ChildItem $snap -Recurse -Force | ForEach-Object { $_.LastWriteTime = $now }
Write-Output 'MTIMES_RESET'
$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-snap-w52'
$env:CARGO_BUILD_JOBS = '2'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
Set-Location $snap
& $cargo test -p fo3_gamebryo_core > 'A:\tmp\s2-core-gamebryo.log' 2>&1
Write-Output ('TEST_GAMEBRYO_EXIT ' + $LASTEXITCODE)
& $cargo test -p fo3_physics > 'A:\tmp\s2-core-physics.log' 2>&1
Write-Output ('TEST_PHYSICS_EXIT ' + $LASTEXITCODE)
& $cargo test -p fo3_navigation > 'A:\tmp\s2-core-navigation.log' 2>&1
Write-Output ('TEST_NAV_EXIT ' + $LASTEXITCODE)
Remove-Item $lock -Force
Write-Output 'DONE'
