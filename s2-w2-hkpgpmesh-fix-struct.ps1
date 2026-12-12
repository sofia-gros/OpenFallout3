$p = 'A:\Project\openfo3-s2-w24\crates\fo3_physics\src\geometry_mesh.rs'
$lines = Get-Content -LiteralPath $p
$inStruct = $false
for ($i = 0; $i -lt $lines.Count; $i++) {
  if ($lines[$i] -match 'struct ClosestPointResult') { $inStruct = $true }
  if ($inStruct) {
    Write-Output (($i+1).ToString() + ': ' + $lines[$i])
    if ($lines[$i] -match '^\}') { break }
  }
}
