# INT-30-FIN name-list helpers (ASCII only)
param(
  [Parameter(Mandatory=$true)][string]$Mode,
  [string]$A,
  [string]$B,
  [string]$Out
)
function Get-Names([string]$Path) {
  $names = @()
  foreach ($line in Get-Content -LiteralPath $Path) {
    if ($line -match '^(.+): test$') { $names += $Matches[1] }
  }
  return $names
}
if ($Mode -eq 'extract') {
  $n = Get-Names $A
  [System.IO.File]::WriteAllLines($Out, ($n | Sort-Object))
  Write-Output ("count=" + $n.Count)
} elseif ($Mode -eq 'compare') {
  $na = Get-Names $A
  $nb = Get-Names $B
  $lost = @($na | Where-Object { $nb -notcontains $_ })
  $added = @($nb | Where-Object { $na -notcontains $_ })
  Write-Output ("base=" + $na.Count + " new=" + $nb.Count + " lost=" + $lost.Count + " added=" + $added.Count)
  Write-Output "--- LOST ---"
  $lost | ForEach-Object { Write-Output $_ }
  Write-Output "--- ADDED ---"
  $added | Sort-Object | ForEach-Object { Write-Output $_ }
  Write-Output "--- END ---"
}
