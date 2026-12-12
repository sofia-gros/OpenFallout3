$files = Get-ChildItem -Recurse -Include *.rs 'A:\Project\openfo3-diag\crates'
Select-String -Path $files.FullName -Pattern 'TeleportDoor|XTEL|find_cell_containing_refr' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
Write-Output '---FOCUS---'
Select-String -Path $files.FullName -Pattern 'focused_interactable\s*=' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
