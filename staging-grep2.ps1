$ErrorActionPreference = 'SilentlyContinue'
$root = 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src'
'---SPAWN---'
Get-ChildItem -Path $root -Recurse -Include *.rs | Select-String -Pattern 'spawn|initial.*pos|player_start' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" } | Select-Object -First 40
'---TARGET---'
Get-ChildItem -Path $root -Recurse -Include *.rs | Select-String -Pattern 'WorldGrids' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" } | Select-Object -First 30
