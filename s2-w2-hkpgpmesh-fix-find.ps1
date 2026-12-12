$p = 'A:\Project\openfo3-s2-w24\crates\fo3_physics\src\geometry_mesh.rs'
$lines = Get-Content -LiteralPath $p
for ($i = 0; $i -lt $lines.Count; $i++) {
  if ($lines[$i] -match 'query_closest_result') {
    Write-Output ("MATCH line " + ($i+1) + ": " + $lines[$i].Trim())
  }
}
