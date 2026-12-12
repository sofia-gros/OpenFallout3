$base = 'A:\tmp\fulltest-cycle26'
$repo = 'A:\Project\openfo3-staging26'
if (-not (Test-Path $base)) { New-Item -ItemType Directory -Path $base | Out-Null }
$status = Join-Path $base 'status.txt'
"START $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" | Out-File -Encoding ascii $status
$now = Get-Date
Get-ChildItem -Recurse -Force $repo -Exclude target | Where-Object { $_.FullName -notlike '*\target\*' } | ForEach-Object { try { $_.LastWriteTime = $now } catch {} }
"MTIME_RESET $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" | Out-File -Encoding ascii -Append $status
cmd /c "cd /d A:\Project\openfo3-staging26&&set CARGO_BUILD_JOBS=6&&set CARGO_TARGET_DIR=A:\Project\openfo3-staging26\target&&C:\Users\metal\.cargo\bin\cargo.exe build --offline --all-targets > A:\tmp\fulltest-cycle26\build.log 2>&1"
"BUILD_EXIT=$LASTEXITCODE $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" | Out-File -Encoding ascii -Append $status
cmd /c "cd /d A:\Project\openfo3-staging26&&set CARGO_BUILD_JOBS=6&&set CARGO_TARGET_DIR=A:\Project\openfo3-staging26\target&&C:\Users\metal\.cargo\bin\cargo.exe test --offline --no-fail-fast > A:\tmp\fulltest-cycle26\test.log 2>&1"
"TEST_EXIT=$LASTEXITCODE $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" | Out-File -Encoding ascii -Append $status
"DONE $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" | Out-File -Encoding ascii -Append $status
