$dst = 'A:\Project\openfo3-p12-vatscam'
if (-not (Test-Path "$dst\.git")) {
    git clone --local --branch port/main 'A:\Project\OpenFallout3' $dst
}
Set-Location $dst
git remote set-url origin https://github.com/sofia-gros/openfo3-newengine.git
git config user.name 'sofia-gros'
git config user.email 'sofiagros4@gmail.com'
$branch = git branch --show-current
if ($branch -ne 'port/p12-vats-camera') { git checkout -b port/p12-vats-camera }
Write-Output "BRANCH: $(git branch --show-current)"
Write-Output "TIP: $(git log --oneline -1)"
Write-Output "DIRTY: $((git status --porcelain | Measure-Object).Count)"
