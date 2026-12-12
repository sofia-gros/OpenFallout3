$ErrorActionPreference = 'SilentlyContinue'
$root = 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src'
'---dir_light_dir assignments---'
Get-ChildItem -Path $root -Recurse -Include *.rs | Select-String -Pattern 'dir_light_dir' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
'---controller camera sync---'
Select-String -Path "$root\controller.rs" -Pattern 'camera\.|eye_position|focal|walk|Walk' | ForEach-Object { "$($_.LineNumber): $($_.Line.Trim())" }
