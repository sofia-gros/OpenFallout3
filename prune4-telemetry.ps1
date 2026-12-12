$ErrorActionPreference='SilentlyContinue'
function SizeGB($p){ $s=(Get-ChildItem -LiteralPath $p -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum; if($null -eq $s){$s=0}; [math]::Round($s/1GB,3) }
Write-Output '=== A:\tmp s2t-* and s2snap-* ==='
Get-ChildItem -LiteralPath 'A:\tmp' -Directory -Force | Where-Object { $_.Name -like 's2t-*' -or $_.Name -like 's2snap-*' } | ForEach-Object { Write-Output ("{0}`t{1}" -f $_.FullName, (SizeGB $_.FullName)) }
Write-Output '=== A:\tmp other top dirs >1GB (names only s2*) ==='
Get-ChildItem -LiteralPath 'A:\tmp' -Directory -Force | Where-Object { $_.Name -like 's2*' } | ForEach-Object { }
Write-Output '=== A:\Project openfo3-s2-wNN target dirs ==='
Get-ChildItem -LiteralPath 'A:\Project' -Directory -Force | Where-Object { $_.Name -like 'openfo3-s2-w*' } | ForEach-Object {
  $t = Join-Path $_.FullName 'target'
  if (Test-Path -LiteralPath $t) { Write-Output ("{0}`t{1}" -f $t, (SizeGB $t)) } else { Write-Output ("{0}`tNO_TARGET" -f $_.FullName) }
}
Write-Output '=== cargo/rustc processes ==='
Get-Process cargo,rustc -ErrorAction SilentlyContinue | Select-Object Id,ProcessName,StartTime | Format-Table -AutoSize | Out-String -Width 200
Write-Output 'DONE'
