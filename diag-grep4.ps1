$v = Get-ChildItem -Recurse -Include *.rs 'A:\Project\openfo3-diag\crates\fo3_viewer\src'
$e = Get-ChildItem -Recurse -Include *.rs 'A:\Project\openfo3-diag\crates\fo3_esm\src'
$s = Get-ChildItem -Recurse -Include *.rs 'A:\Project\openfo3-diag\crates\fo3_script\src'
Write-Output '---LOCKPICK in viewer---'
Select-String -Path $v.FullName -Pattern 'lockpick|Lockpick|pick_lock' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
Write-Output '---is_unlocked---'
Select-String -Path ($v.FullName + $s.FullName) -Pattern 'fn is_unlocked|unlocked' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
Write-Output '---read_all_models_map---'
Select-String -Path $e.FullName -Pattern 'fn read_all_models_map' | ForEach-Object { "$($_.Path):$($_.LineNumber)" }
