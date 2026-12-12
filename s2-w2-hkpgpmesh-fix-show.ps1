$p = 'A:\Project\openfo3-s2-w24\crates\fo3_physics\src\geometry_mesh.rs'
$lines = Get-Content -LiteralPath $p
for ($i = 1880; $i -lt 1990 -and $i -lt $lines.Count; $i++) {
  Write-Output (($i+1).ToString() + ': ' + $lines[$i])
}
