Set-Location 'A:\Project\openfo3-p12-vatscam\crates\fo3_esm\src'
Get-ChildItem -Directory | Select-Object -ExpandProperty Name
if (Test-Path records) { Get-ChildItem records -File | ForEach-Object { "$($_.Name) $((Get-Content $_.FullName | Measure-Object -Line).Lines)" } }
Write-Output '=== master.rs map fns ==='
Select-String -Path master.rs -Pattern 'pub fn read_.*map|pub struct|HashMap' | ForEach-Object { "$($_.LineNumber): $($_.Line.Trim().Substring(0,[Math]::Min(120,$_.Line.Trim().Length)))" } | Select-Object -First 40
Write-Output '=== examples/tests bins ==='
Set-Location 'A:\Project\openfo3-p12-vatscam'
Get-ChildItem crates\fo3_esm -Directory | Select-Object -ExpandProperty Name
if (Test-Path crates\fo3_esm\examples) { Get-ChildItem crates\fo3_esm\examples -File | Select-Object -ExpandProperty Name }
if (Test-Path crates\fo3_esm\tests) { Get-ChildItem crates\fo3_esm\tests -File | Select-Object -ExpandProperty Name }
