# Show line ranges of a file (ASCII only)
param(
  [Parameter(Mandatory=$true)][string]$Path,
  [Parameter(Mandatory=$true)][int]$From,
  [Parameter(Mandatory=$true)][int]$To
)
$lines = Get-Content -LiteralPath $Path
for ($i = $From; $i -le $To -and $i -le $lines.Count; $i++) {
  Write-Output ("{0}: {1}" -f $i, $lines[$i-1])
}
Write-Output ("TOTAL_LINES=" + $lines.Count)
