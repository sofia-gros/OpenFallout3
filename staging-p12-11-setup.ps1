$ErrorActionPreference = 'Stop'
if (Test-Path 'A:\Project\openfo3-p12-data') { Write-Host 'CLONE DIR ALREADY EXISTS'; exit 2 }
git clone --local --branch port/main 'A:\Project\OpenFallout3' 'A:\Project\openfo3-p12-data'
Set-Location 'A:\Project\openfo3-p12-data'
git remote set-url origin 'https://github.com/sofia-gros/OpenFallout3.git'
git config user.name 'sofia-gros'
git config user.email 'sofiagros4@gmail.com'
git checkout -b port/p12-data-residue
git log -1 --format='%H %s'
git status --porcelain | Measure-Object | ForEach-Object { 'dirty entries: ' + $_.Count }
Write-Host 'SETUP DONE'
