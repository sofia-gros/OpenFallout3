$ErrorActionPreference='SilentlyContinue'
Get-ChildItem -LiteralPath 'A:\Project' -Directory -Force | Where-Object { $_.Name -match '^openfo3-s2-w\d+$' } | Sort-Object Name | ForEach-Object {
  $st = & git -C $_.FullName status --porcelain 2>$null
  $head = & git -C $_.FullName rev-parse --short HEAD 2>$null
  $n = @($st).Count
  Write-Output ("{0}`tHEAD={1}`tDIRTY={2}" -f $_.Name, $head, $n)
}
Write-Output '=== s2t last write ==='
Get-ChildItem -LiteralPath 'A:\tmp' -Directory -Force | Where-Object { $_.Name -like 's2t-*' -or $_.Name -like 's2snap-*' } | Sort-Object LastWriteTime | ForEach-Object { Write-Output ("{0}`t{1}" -f $_.Name, $_.LastWriteTime.ToString('yyyy-MM-dd HH:mm')) }
Write-Output 'DONE'
