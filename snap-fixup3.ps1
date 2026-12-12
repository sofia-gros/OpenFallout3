$ErrorActionPreference = 'Stop'
$repo = 'A:\Project\openfo3-snap-20261206'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$srcdir = Join-Path $repo 'crates\fo3_physics\src'
# 1) new b085_types module holding the array-flavoured Vec4/ZERO4 that b085 expects at crate root
$types = "// b085 crate-root items, namespaced during snapshot consolidation:`r`n// B085 modules use an indexable array Vec4; the crate root Vec4 is the b046 struct re-export.`r`npub type Vec4 = [f32; 4];`r`npub const ZERO4: Vec4 = [0.0, 0.0, 0.0, 0.0];`r`n"
[System.IO.File]::WriteAllText((Join-Path $srcdir 'b085_types.rs'), $types, $utf8)
# 2) repoint b085 imports
foreach ($f in @('b085_defaults.rs','b085_geom.rs','b085_phys.rs')) {
  $p = Join-Path $srcdir $f
  $t = [System.IO.File]::ReadAllText($p, [System.Text.Encoding]::UTF8)
  $t = $t.Replace('use crate::{Vec4, ZERO4};', 'use crate::b085_types::{Vec4, ZERO4};')
  [System.IO.File]::WriteAllText($p, $t, $utf8)
}
foreach ($f in @('b085_pairs.rs','b085_serial.rs')) {
  $p = Join-Path $srcdir $f
  $t = [System.IO.File]::ReadAllText($p, [System.Text.Encoding]::UTF8)
  $t = $t.Replace('use crate::Vec4;', 'use crate::b085_types::Vec4;')
  [System.IO.File]::WriteAllText($p, $t, $utf8)
}
# 3) lib.rs: drop appended root ZERO4 const, register b085_types
$lib = Join-Path $srcdir 'lib.rs'
$lt = [System.IO.File]::ReadAllText($lib, [System.Text.Encoding]::UTF8)
$lt = $lt.Replace('pub const ZERO4: Vec4 = [0.0, 0.0, 0.0, 0.0];', '')
[System.IO.File]::WriteAllText($lib, $lt, $utf8)
[System.IO.File]::AppendAllText($lib, "`r`npub mod b085_types;`r`n", $utf8)
Set-Location $repo
& git add -A
& git commit -q -m 'SNAP fixup3: namespace b085 Vec4/ZERO4 into b085_types (crate-root Vec4 name collision with b046 struct re-export; path rewrite only) (draft-state, unverified)'
& git log --oneline -1
