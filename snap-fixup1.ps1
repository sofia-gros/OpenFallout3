$ErrorActionPreference = 'Stop'
$repo = 'A:\Project\openfo3-snap-20261206'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$p1 = Join-Path $repo 'crates\fo3_physics\src\lib.rs'
[System.IO.File]::AppendAllText($p1, "`r`npub type Vec4 = [f32; 4];`r`npub const ZERO4: Vec4 = [0.0, 0.0, 0.0, 0.0];`r`n", $utf8)
$p2 = Join-Path $repo 'crates\fo3_esm\src\lib.rs'
[System.IO.File]::AppendAllText($p2, "`r`npub type Event = &'static str;`r`npub fn push(events: &mut Vec<Event>, e: Event) { events.push(e); }`r`n", $utf8)
Set-Location $repo
& git add -A
& git commit -q -m 'SNAP fixup: crate-root items missed by registration filter (b085 Vec4/ZERO4, b107 Event/push) (draft-state, unverified)'
& git log --oneline | Measure-Object | Select-Object -ExpandProperty Count
& git status --porcelain | Measure-Object | Select-Object -ExpandProperty Count
