$ErrorActionPreference = 'Stop'
$dst = 'A:\Project\openfo3-p12-anim'
if (Test-Path $dst) { Write-Host "EXISTS: $dst"; exit 2 }
git clone --local --branch port/main 'A:\Project\OpenFallout3' $dst
Set-Location $dst
git remote set-url origin 'https://github.com/sofia-gros/OpenFallout3.git'
git config user.name 'sofia-gros'
git config user.email 'sofiagros4@gmail.com'
git checkout -b port/p12-animation
git log --oneline -1
git status --porcelain
Write-Host 'SETUP-DONE'
