$files = Get-ChildItem -Recurse -Include *.rs 'A:\Project\openfo3-diag\crates'
Write-Output '---MARKERFILTER---'
Select-String -Path $files.FullName -Pattern 'fn is_editor_marker_or_effect' | ForEach-Object { "$($_.Path):$($_.LineNumber)" }
Write-Output '---TRANSFORMCTRL---'
Select-String -Path $files.FullName -Pattern 'fn from_transform_controllers' | ForEach-Object { "$($_.Path):$($_.LineNumber)" }
Write-Output '---MODELMAP---'
Select-String -Path $files.FullName -Pattern 'model_map' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
Write-Output '---ANIMSTATIC---'
Select-String -Path $files.FullName -Pattern 'fn add_animated_static' | ForEach-Object { "$($_.Path):$($_.LineNumber)" }
