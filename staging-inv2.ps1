$ErrorActionPreference = 'SilentlyContinue'
$log = 'A:\Project\openfo3-re\staging\flicker2_inv.log'
Select-String -Path $log -Pattern 'DOOR_SPAWN|TOTAL meshes' | ForEach-Object { $_.Line }
'---TRANSP count---'
(Select-String -Path $log -Pattern '^TRANSP').Count
'---MESH dist<500---'
Select-String -Path $log -Pattern '^MESH dist=(\d+) ' | Where-Object { [int]$_.Matches[0].Groups[1].Value -lt 500 } | ForEach-Object { $_.Line }
