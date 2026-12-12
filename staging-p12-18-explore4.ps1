Set-Location 'A:\Project\openfo3-p12-vatscam'
Write-Output '=== Condition types across crates ==='
Select-String -Path (Get-ChildItem -Recurse -Include *.rs crates).FullName -Pattern 'pub struct (Target)?Condition|pub struct Ctda|pub fn evaluate' | ForEach-Object { "$($_.Path.Substring($_.Path.IndexOf('crates'))):$($_.LineNumber): $($_.Line.Trim().Substring(0,[Math]::Min(110,$_.Line.Trim().Length)))" } | Select-Object -First 20
Write-Output '=== master.rs build/read fns ==='
Select-String -Path crates\fo3_esm\src\master.rs -Pattern 'pub fn |fn build|read_all|for .* in ' | ForEach-Object { "$($_.LineNumber): $($_.Line.Trim().Substring(0,[Math]::Min(110,$_.Line.Trim().Length)))" } | Select-Object -First 50
