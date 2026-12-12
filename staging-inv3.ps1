$ErrorActionPreference = 'SilentlyContinue'
$log = 'A:\Project\openfo3-re\staging\flicker2_inv.log'
Select-String -Path $log -Pattern '^MESH' | ForEach-Object { $_.Line } | Where-Object {
  $_ -match 'Vec3\((-?\d+\.?\d*), (-?\d+\.?\d*),' -and [double]$Matches[2] -lt -31500 -and [double]$Matches[2] -gt -34500
} | Select-Object -First 25
