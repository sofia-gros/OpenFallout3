$ErrorActionPreference = 'Continue'
$repo = 'A:\Project\openfo3-staging26'
if (Test-Path $repo) { Remove-Item -Recurse -Force $repo }
git clone --local --branch port/int-20261205 A:\Project\openfo3-int6 $repo 2>&1 | Select-Object -Last 2
Set-Location $repo
git remote set-url origin https://github.com/sofia-gros/OpenFallout3.git
git config user.name 'fulltest'
git config user.email 'fulltest@local'
git checkout -q -B staging26 417d80bcb03b6c9fce3ddf5c778576a362474e5e
"HEAD=$(git rev-parse HEAD)"
git fetch -q A:\tmp\staging26.bundle 'refs/bundles/*:refs/bundles/*'
"REFS=$((git for-each-ref refs/bundles | Measure-Object).Count)"
"BASE_OK=$(git cat-file -t da77641 2>$null)"
"STATUS=$((git status --porcelain | Measure-Object).Count)"
