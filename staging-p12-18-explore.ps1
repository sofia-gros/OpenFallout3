Set-Location 'A:\Project\openfo3-p12-vatscam'
Write-Output '=== crates ==='
Get-ChildItem crates -Directory | Select-Object -ExpandProperty Name
Write-Output '=== fo3_esm src ==='
Get-ChildItem crates\fo3_esm\src -File | Select-Object -ExpandProperty Name
Write-Output '=== grep CAMS/CPTH in repo ==='
Select-String -Path (Get-ChildItem -Recurse -Include *.rs crates).FullName -Pattern 'CAMS|CPTH' | Select-Object -First 10 | ForEach-Object { "$($_.Filename):$($_.LineNumber)" }
Write-Output '=== grep vats camera in viewer/combat ==='
Select-String -Path (Get-ChildItem -Recurse -Include *.rs crates\fo3_viewer\src,crates\fo3_combat\src).FullName -Pattern 'camera' -CaseSensitive:$false | Select-Object -First 30 | ForEach-Object { "$($_.Path.Substring($_.Path.IndexOf('crates'))):$($_.LineNumber): $($_.Line.Trim().Substring(0, [Math]::Min(100, $_.Line.Trim().Length)))" }
