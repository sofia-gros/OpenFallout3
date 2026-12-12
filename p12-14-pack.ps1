$ErrorActionPreference = 'Continue'
Set-Location 'A:\Project\openfo3-p12-surface'
$out = 'A:\Project\openfo3-re\staging\p12-14-src.tgz'
if (Test-Path $out) { Remove-Item $out }
tar.exe -czf $out crates Cargo.toml
Write-Output "tar-exit=$LASTEXITCODE"
Get-Item $out | ForEach-Object { Write-Output ($_.Name + ' ' + $_.Length) }
Write-Output 'PACK-DONE'
