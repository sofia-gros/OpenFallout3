$ErrorActionPreference = 'Continue'
$dst = 'A:\Project\openfo3-p12-surface'
if (Test-Path $dst) { Write-Output 'EXISTS' } else {
  git clone --local --branch port/main A:\Project\OpenFallout3 $dst
  Write-Output "clone-exit=$LASTEXITCODE"
}
Set-Location $dst
git remote set-url origin https://github.com/sofia-gros/openfallout3.git
git config user.name 'sofia-gros'
git config user.email 'sofiagros4@gmail.com'
git checkout -b port/p12-renderer-surface
Write-Output "checkout-exit=$LASTEXITCODE"
git log --oneline -3
git status --porcelain | Select-Object -First 5
Write-Output 'SETUP-DONE'
