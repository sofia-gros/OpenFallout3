$ErrorActionPreference = 'Continue'
$commit = '1fa95135fe3e877c58d22fb0b0d47e92208b86ba'
$snap = 'A:\tmp\s2snap-w05'
$target = 'A:\tmp\s2t-snap-w05'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$env:CARGO_TARGET_DIR = $target
$env:CARGO_BUILD_JOBS = '3'
if (Test-Path $snap) { Remove-Item $snap -Recurse -Force }
New-Item -ItemType Directory -Path $snap -Force | Out-Null
Set-Location 'A:\Project\openfo3-s2-w05'
& git archive $commit --format=tar --output=A:\tmp\batch-ca53-snap.tar
if ($LASTEXITCODE -ne 0) { Set-Content A:\tmp\batch-ca53-done.txt "ARCHIVE_FAIL $LASTEXITCODE"; exit 1 }
& tar.exe -xf A:\tmp\batch-ca53-snap.tar -C $snap
if ($LASTEXITCODE -ne 0) { Set-Content A:\tmp\batch-ca53-done.txt "EXTRACT_FAIL $LASTEXITCODE"; exit 1 }
$now = Get-Date
Get-ChildItem $snap -Recurse -Force | ForEach-Object { $_.LastWriteTime = $now }
Get-ChildItem $snap -Force | ForEach-Object { $_.LastWriteTime = $now }
Set-Location $snap
& $cargo check -p fo3_ui *> A:\tmp\batch-ca53-check.log
$checkExit = $LASTEXITCODE
Add-Content A:\tmp\batch-ca53-check.log "CHECK_EXIT=$checkExit"
if ($checkExit -ne 0) { Set-Content A:\tmp\batch-ca53-done.txt "CHECK_FAIL $checkExit"; exit 2 }
& $cargo test -p fo3_ui *> A:\tmp\batch-ca53-test.log
$testExit = $LASTEXITCODE
Add-Content A:\tmp\batch-ca53-test.log "TEST_EXIT=$testExit"
Set-Content A:\tmp\batch-ca53-done.txt "DONE test_exit=$testExit"
