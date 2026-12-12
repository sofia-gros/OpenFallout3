$ErrorActionPreference = 'Continue'
Set-Location 'A:\Project\openfo3-p12-surface'
Write-Output '== crates =='
Get-ChildItem crates -Directory | ForEach-Object { $_.Name }
Write-Output '== fo3_render/src =='
Get-ChildItem crates\fo3_render\src -Recurse -File | ForEach-Object { $_.FullName.Replace('A:\Project\openfo3-p12-surface\','') + ' ' + $_.Length }
Write-Output '== fo3_render/tests =='
Get-ChildItem crates\fo3_render\tests -File -ErrorAction SilentlyContinue | ForEach-Object { $_.Name + ' ' + $_.Length }
Write-Output '== fo3_viewer/src =='
Get-ChildItem crates\fo3_viewer\src -Recurse -File | ForEach-Object { $_.FullName.Replace('A:\Project\openfo3-p12-surface\','') + ' ' + $_.Length }
Write-Output '== fo3_esm records (env/effects) =='
Get-ChildItem crates\fo3_esm\src\records -File | Where-Object { $_.Name -match 'weather|climate|water|region|grass|efsh|cell|world|land|ltex' } | ForEach-Object { $_.Name + ' ' + $_.Length }
Write-Output 'SURVEY-DONE'
