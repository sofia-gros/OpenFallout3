Set-Location 'A:\Project\openfo3-p12-vatscam\crates\fo3_esm\src'
Get-ChildItem -File | ForEach-Object { "$($_.Name) $((Get-Content $_.FullName | Measure-Object -Line).Lines)" }
Write-Output '=== VATS in viewer ==='
Set-Location 'A:\Project\openfo3-p12-vatscam'
Select-String -Path (Get-ChildItem -Recurse -Include *.rs crates\fo3_viewer\src).FullName -Pattern 'vats|Vats|VATS' | Select-Object -First 25 | ForEach-Object { "$($_.Path.Substring($_.Path.IndexOf('crates'))):$($_.LineNumber): $($_.Line.Trim().Substring(0, [Math]::Min(110, $_.Line.Trim().Length)))" }
Write-Output '=== fo3_combat files ==='
Get-ChildItem crates\fo3_combat\src -File | Select-Object -ExpandProperty Name
Write-Output '=== viewer src dirs ==='
Get-ChildItem crates\fo3_viewer\src -Directory | Select-Object -ExpandProperty Name
