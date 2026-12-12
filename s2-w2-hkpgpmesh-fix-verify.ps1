Set-Location 'A:\Project\openfo3-s2-w24'
git show HEAD:crates/fo3_physics/src/geometry_mesh.rs > A:\tmp\gm-committed.rs
$h1 = (Get-FileHash -Algorithm SHA256 -LiteralPath 'A:\tmp\gm-committed.rs').Hash
$h2 = (Get-FileHash -Algorithm SHA256 -LiteralPath 'A:\Project\openfo3-s2-w24\crates\fo3_physics\src\geometry_mesh.rs').Hash
Write-Output ("blob-file: " + $h1)
Write-Output ("worktree : " + $h2)
git log --oneline -2
git status --porcelain
