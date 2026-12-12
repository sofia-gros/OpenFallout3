$ErrorActionPreference = 'SilentlyContinue'
$root = 'A:\Project\openfo3-flicker2\crates\fo3_render\src'
'---scene/mod.rs size---'
(Get-Content -Path "$root\scene\mod.rs").Count
'---fn index scene---'
Select-String -Path "$root\scene\mod.rs" -Pattern 'fn |alpha_sort|is_transparent' | ForEach-Object { "$($_.LineNumber): $($_.Line.Trim())" }
