$files = Get-ChildItem -Recurse -Include *.rs 'A:\Project\openfo3-diag\crates\fo3_physics\src'
$files | ForEach-Object { "$($_.FullName) $($_.Length)" }
Write-Output '---STEPMOVE---'
Select-String -Path $files.FullName -Pattern 'fn step_move|struct RapierCharacterController|max_slope|autostep|slide' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
