$ErrorActionPreference = 'Stop'
$repo = 'A:\Project\openfo3-snap-20261206'
$p1 = Join-Path $repo 'crates\fo3_physics\src\lib.rs'
$txt = [System.IO.File]::ReadAllText($p1, [System.Text.Encoding]::UTF8)
$needle = 'pub type Vec4 = [f32; 4];'
$idx = $txt.LastIndexOf($needle)
if ($idx -lt 0) { throw 'needle not found' }
$txt = $txt.Remove($idx, $needle.Length)
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($p1, $txt, $utf8)
Set-Location $repo
& git add -A
& git commit -q -m 'SNAP fixup2: drop duplicate crate-root Vec4 alias (b046 pub-use already provides it; b085 ZERO4 kept) (draft-state, unverified)'
& git log --oneline -1
