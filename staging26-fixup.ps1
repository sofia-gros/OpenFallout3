$ErrorActionPreference = 'Continue'
$repo = 'A:\Project\openfo3-staging26'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$srcdir = Join-Path $repo 'crates\fo3_physics\src'
# Net effect of snapshot fixup1+2+3: b085 array Vec4/ZERO4 namespaced into b085_types
$types = "// b085 crate-root items, namespaced during staging26 consolidation:`r`n// B085 modules use an indexable array Vec4; the crate root Vec4 is the b046 struct re-export.`r`npub type Vec4 = [f32; 4];`r`npub const ZERO4: Vec4 = [0.0, 0.0, 0.0, 0.0];`r`n"
[System.IO.File]::WriteAllText((Join-Path $srcdir 'b085_types.rs'), $types, $utf8)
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
$lib = Join-Path $srcdir 'lib.rs'
[System.IO.File]::AppendAllText($lib, "`r`npub mod b085_types;`r`n", $utf8)
# b107 esm crate-root items (snapshot fixup1, kept as-is there)
$p2 = Join-Path $repo 'crates\fo3_esm\src\lib.rs'
[System.IO.File]::AppendAllText($p2, "`r`npub type Event = &'static str;`r`npub fn push(events: &mut Vec<Event>, e: Event) { events.push(e); }`r`n", $utf8)
Set-Location $repo
& git add -A
& git commit -q -m 'STAGING26 fixup: namespace b085 Vec4/ZERO4 into b085_types; add b107 Event/push at fo3_esm root (snapshot fixup net effect) (draft-state, unverified)'
& git log --oneline -1
& git status --porcelain | Measure-Object | Select-Object -ExpandProperty Count
& git diff --shortstat 417d80b HEAD
