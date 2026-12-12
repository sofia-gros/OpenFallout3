$ErrorActionPreference = 'SilentlyContinue'
$root = 'A:\Project\openfo3-flicker2\crates'
Get-ChildItem -Path $root -Recurse -Include *.rs | Select-String -Pattern 'DCWorld08' -List | ForEach-Object { $_.Path }
'---STREAMTEST---'
Get-ChildItem -Path $root -Recurse -Include *.rs | Select-String -Pattern 'fn .*stream|load_worldspace|fn load_scene' -List | ForEach-Object { $_.Path }
