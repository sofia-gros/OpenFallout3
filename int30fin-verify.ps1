# INT-30-FIN structural check: resolved minus H_block must equal a6f2b4e version (ASCII only)
$ErrorActionPreference = 'Stop'
$resolvedPath = 'A:\Project\openfo3-int6\crates\fo3_gamebryo_core\src\extra_data.rs'
$bespokePath = 'A:\tmp\int30fin-bespoke.txt'
function Get-Lines([string]$p) {
  $t = [System.IO.File]::ReadAllText($p)
  $t = $t -replace "`r`n", "`n"
  if ($t.EndsWith("`n")) { $t = $t.Substring(0, $t.Length - 1) }
  return $t -split "`n"
}
$r = Get-Lines $resolvedPath
$b = Get-Lines $bespokePath
Write-Output ("resolved=" + $r.Count + " bespoke=" + $b.Count)
# H_block in resolved: lines 12194..12314 (1-based) -> indices 12193..12313
$minus = @()
$minus += $r[0..12192]
$minus += $r[12314..($r.Count-1)]
Write-Output ("minusH=" + $minus.Count)
if ($minus.Count -ne $b.Count) { Write-Output 'COUNT_MISMATCH'; exit 1 }
$diff = 0
for ($i = 0; $i -lt $b.Count; $i++) {
  if ($minus[$i] -ne $b[$i]) { $diff++; if ($diff -le 5) { Write-Output ("first diff at line " + ($i+1) + ": minus='" + $minus[$i] + "' bespoke='" + $b[$i] + "'") } }
}
Write-Output ("line_diffs=" + $diff)
if ($diff -eq 0) { Write-Output 'MINUS_H_EQUALS_BESPOKE' }
# Also verify H_block equals HEAD version tail (last 121 lines of head file)
$h = Get-Lines 'A:\tmp\int30fin-head.txt'
$hblock = $r[12193..12313]
$htail = $h[($h.Count-121)..($h.Count-1)]
$hdiff = 0
for ($i = 0; $i -lt 121; $i++) { if ($hblock[$i] -ne $htail[$i]) { $hdiff++ } }
Write-Output ("hblock_vs_head_tail_diffs=" + $hdiff)
if ($hdiff -eq 0) { Write-Output 'H_BLOCK_EQUALS_HEAD_TAIL' }
