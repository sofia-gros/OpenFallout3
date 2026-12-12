Set-Location 'A:\Project\openfo3-s2-w24'
git archive --format=tar -o A:\tmp\s2w24-3fd33d5.tar HEAD
$h = Get-FileHash -Algorithm SHA256 -LiteralPath 'A:\tmp\s2w24-3fd33d5.tar'
Write-Output $h.Hash
