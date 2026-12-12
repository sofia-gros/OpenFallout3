$ErrorActionPreference = 'SilentlyContinue'
$log = 'A:\Project\openfo3-re\staging\flicker2_inv.log'
Select-String -Path $log -Pattern 'DOOR_SPAWN|TOTAL|TRANSP' | ForEach-Object { $_.Line }
