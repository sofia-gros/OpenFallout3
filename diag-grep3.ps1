$files = Get-ChildItem -Recurse -Include *.rs 'A:\Project\openfo3-diag\crates\fo3_esm\src'
Select-String -Path $files.FullName -Pattern 'read_all_models_map' | ForEach-Object { "$($_.Path):$($_.LineNumber)" }
