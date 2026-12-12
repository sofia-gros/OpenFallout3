Set-Location 'A:\Project\openfo3-p12-vatscam'
git status --porcelain
Write-Output '=== diff stat ==='
git diff --stat | Select-Object -Last 12
