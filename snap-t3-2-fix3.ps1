$ErrorActionPreference = 'Stop'
$src = 'A:\Project\openfo3-s2-w13'
$dst = 'A:\tmp\s2snap-w13'
$zip = 'A:\tmp\s2snap-w13.zip'
if (Test-Path $dst) { Remove-Item $dst -Recurse -Force }
if (Test-Path $zip) { Remove-Item $zip -Force }
& git -C $src archive --format=zip -o $zip 8fe09ad56ba6746af11d79ed6f929450c5bc7068
if ($LASTEXITCODE -ne 0) { Write-Output 'ARCHIVE_FAIL'; exit 1 }
Expand-Archive -Path $zip -DestinationPath $dst -Force
$now = Get-Date
Get-ChildItem $dst -Recurse | ForEach-Object { $_.LastWriteTime = $now }
Write-Output ('FILES=' + (Get-ChildItem $dst -Recurse -File).Count)
Write-Output 'SNAP_OK'
