$ErrorActionPreference = 'Continue'
$lock = 'A:\tmp\s2snap-w37.batch-rehome-strict.lock'
$snap = 'A:\tmp\s2snap-w37'
$target = 'A:\tmp\s2t-snap-w37'
$tarfile = 'A:\tmp\s2-batch-rehome-strict.tar'
$logCheck = 'A:\tmp\s2-batch-rehome-strict-check.log'
$logTest = 'A:\tmp\s2-batch-rehome-strict-test.log'
Set-Content -Path $lock -Value 'S2-BATCH-REHOME-STRICT' -Encoding ASCII
if (Test-Path $snap) { Remove-Item -Recurse -Force $snap }
New-Item -ItemType Directory -Force -Path $snap | Out-Null
Set-Location 'A:\Project\openfo3-s2-w37'
git archive -o $tarfile b8c1e9fb35703d0dd70b96fc0571c974a0b74240
Write-Output ('archive exit: ' + $LASTEXITCODE)
tar -xf $tarfile -C $snap
Write-Output ('extract exit: ' + $LASTEXITCODE)
$blob = git hash-object "$snap\crates\fo3_gamebryo_core\src\extra_data.rs"
Write-Output ('extracted extra_data.rs blob: ' + $blob)
if ($blob -ne 'b1184ebb43547c7f12733bd75b0c3800e37cf725') {
  Write-Output 'BLOB MISMATCH - ABORT before cargo'
  Remove-Item -Force $lock -ErrorAction SilentlyContinue
  exit 3
}
$now = Get-Date
Get-ChildItem -Recurse -File $snap | ForEach-Object { $_.LastWriteTime = $now }
Write-Output 'mtimes reset done'
$env:CARGO_TARGET_DIR = $target
$env:CARGO_BUILD_JOBS = '2'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
Set-Location $snap
& $cargo check -p fo3_gamebryo_core *> $logCheck
Write-Output ('check exit: ' + $LASTEXITCODE)
& $cargo test -p fo3_gamebryo_core *> $logTest
Write-Output ('test exit: ' + $LASTEXITCODE)
Remove-Item -Force $lock -ErrorAction SilentlyContinue
Write-Output 'DONE'
