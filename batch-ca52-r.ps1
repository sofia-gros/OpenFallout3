$ErrorActionPreference = 'Continue'
$commit = '58b3cb8aff2fcee599ae16dab0c4d018162d625b'
$snap = 'A:\tmp\s2snap-w05'
$target = 'A:\tmp\s2t-snap-w05'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$env:CARGO_TARGET_DIR = $target
$env:CARGO_BUILD_JOBS = '3'
if (Test-Path $snap) { Remove-Item $snap -Recurse -Force }
New-Item -ItemType Directory -Path $snap -Force | Out-Null
Set-Location 'A:\Project\openfo3-s2-w05'
& git archive $commit --format=tar --output=A:\tmp\batch-ca52-r-snap.tar
if ($LASTEXITCODE -ne 0) { Set-Content A:\tmp\batch-ca52-r-done.txt "ARCHIVE_FAIL $LASTEXITCODE"; exit 1 }
& tar.exe -xf A:\tmp\batch-ca52-r-snap.tar -C $snap
if ($LASTEXITCODE -ne 0) { Set-Content A:\tmp\batch-ca52-r-done.txt "EXTRACT_FAIL $LASTEXITCODE"; exit 1 }
$now = Get-Date
Get-ChildItem $snap -Recurse -Force | ForEach-Object { $_.LastWriteTime = $now }
Get-ChildItem $snap -Force | ForEach-Object { $_.LastWriteTime = $now }
Set-Location $snap
& $cargo check -p fo3_ui *> A:\tmp\batch-ca52-r-check.log
$checkExit = $LASTEXITCODE
Add-Content A:\tmp\batch-ca52-r-check.log "CHECK_EXIT=$checkExit"
if ($checkExit -ne 0) { Set-Content A:\tmp\batch-ca52-r-done.txt "CHECK_FAIL $checkExit"; exit 2 }
& $cargo test -p fo3_ui *> A:\tmp\batch-ca52-r-test.log
$testExit = $LASTEXITCODE
Add-Content A:\tmp\batch-ca52-r-test.log "TEST_EXIT=$testExit"
Set-Content A:\tmp\batch-ca52-r-done.txt "DONE test_exit=$testExit"
