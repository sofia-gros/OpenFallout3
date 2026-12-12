$ErrorActionPreference = "Stop"
$snap = "A:\Project\openfo3-s2-snap-f4m1"
$zip = "A:\tmp\f4m1-snap.zip"
$log = "A:\tmp\f4m1-snap-test.log"
$codeFile = "A:\tmp\f4m1-snap-exit.txt"
if (Test-Path $snap) { Remove-Item -Recurse -Force $snap }
New-Item -ItemType Directory -Force -Path $snap | Out-Null
if (-not (Test-Path "A:\tmp")) { New-Item -ItemType Directory -Force -Path "A:\tmp" | Out-Null }
Set-Location "A:\Project\openfo3-s2-w76"
& git archive --format=zip --output $zip 115bafb7d5b5dc64a565f699d2db9a960131c833
if ($LASTEXITCODE -ne 0) { throw "git archive failed $LASTEXITCODE" }
Expand-Archive -Path $zip -DestinationPath $snap -Force
$now = Get-Date
Get-ChildItem -Path $snap -Recurse -Force | ForEach-Object { $_.LastWriteTime = $now }
$env:CARGO_TARGET_DIR = "A:\Project\openfo3-s2-snap-f4m1\target-snap"
Set-Location $snap
$ErrorActionPreference = "Continue"
& cmd /c '"C:\Users\metal\.cargo\bin\cargo.exe" test -p fo3_esm -p fo3_gamebryo_core > A:\tmp\f4m1-snap-test.log 2>&1'
$code = $LASTEXITCODE
Set-Content -Path $codeFile -Value $code
Write-Output "CARGO_EXIT=$code"
Get-Content $log -Tail 60
