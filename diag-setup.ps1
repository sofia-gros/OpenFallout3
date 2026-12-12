$ErrorActionPreference = 'Continue'
Write-Output "PC_OK $(hostname)"
$canonUrl = git -C 'A:\Project\OpenFallout3' remote get-url origin
Write-Output "CANON_ORIGIN $canonUrl"
if (Test-Path 'A:\Project\openfo3-diag') {
  Write-Output 'DIAG_CLONE_EXISTS'
} else {
  git clone --local --branch port/main 'A:\Project\OpenFallout3' 'A:\Project\openfo3-diag' 2>&1 | ForEach-Object { "$_" }
}
Set-Location 'A:\Project\openfo3-diag'
if ($canonUrl) { git remote set-url origin $canonUrl 2>&1 | ForEach-Object { "$_" } }
git config user.name 'sofia-gros'
git config user.email 'sofiagros4@gmail.com'
git checkout -b port/diag-door-slope 2>&1 | ForEach-Object { "$_" }
git log --oneline -3 2>&1 | ForEach-Object { "$_" }
git status --porcelain 2>&1 | ForEach-Object { "$_" }
Write-Output 'SETUP_DONE'
