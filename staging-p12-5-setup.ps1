Set-Location A:\Project
git clone --local --branch port/main A:\Project\OpenFallout3 A:\Project\openfo3-p12-arb
Set-Location A:\Project\openfo3-p12-arb
git remote set-url origin https://github.com/sofia-gros/openfo3-newengine.git
git config user.name "sofia-gros"
git config user.email "sofiagros4@gmail.com"
git checkout -b port/p12-arbitration
git log --oneline -3
git status --porcelain
