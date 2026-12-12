$ErrorActionPreference='Continue'
# Safety: refuse if cargo/rustc running
$procs = Get-Process cargo,rustc -ErrorAction SilentlyContinue
if ($procs) { Write-Output 'ABORT: cargo/rustc running'; exit 1 }
$targets = @()
# all snapshot sources and snapshot targets in A:\tmp
Get-ChildItem -LiteralPath 'A:\tmp' -Directory -Force | Where-Object { $_.Name -like 's2snap-*' -or $_.Name -like 's2t-snap-*' } | ForEach-Object { $targets += $_.FullName }
# int targets (NOT int6)
foreach ($n in @('s2t-int16','s2t-int17','s2t-int18','s2t-int27')) { $p = "A:\tmp\$n"; if (Test-Path -LiteralPath $p) { $targets += $p } }
# worktree private targets
$wn = @('w01','w03','w04','w05','w06','w07','w09','w10','w11','w12','w13','w14','w15','w17','w20','w22','w23','w27','w28','w29-fixmismatch','w30','w31','w32','w35','w36','w37','w38','w39','w40','w41','w42','w43','w44','w45','w46','w47','w48','w49','w50','w51','w52')
foreach ($n in $wn) { $p = "A:\tmp\s2t-$n"; if (Test-Path -LiteralPath $p) { $targets += $p } }
# project target dirs
foreach ($n in @('w25','w27','w41','w57')) { $p = "A:\Project\openfo3-s2-$n\target"; if (Test-Path -LiteralPath $p) { $targets += $p } }
$total = 0.0
foreach ($t in $targets) {
  # scope guard: only allowed roots
  if (-not ($t.StartsWith('A:\tmp\s2') -or $t.StartsWith('A:\Project\openfo3-s2-w'))) { Write-Output ("SKIP-GUARD`t{0}" -f $t); continue }
  $s = (Get-ChildItem -LiteralPath $t -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
  if ($null -eq $s) { $s = 0 }
  $gb = [math]::Round($s/1GB,3)
  Remove-Item -LiteralPath $t -Recurse -Force -ErrorAction SilentlyContinue
  if (Test-Path -LiteralPath $t) { Write-Output ("FAILED`t{0}`t{1}" -f $t, $gb) } else { Write-Output ("DELETED`t{0}`t{1}" -f $t, $gb); $total += $gb }
}
Write-Output ("TOTAL_FREED_GB`t{0}" -f [math]::Round($total,3))
Get-PSDrive A,C | ForEach-Object { Write-Output ("DRIVE`t{0}`t{1}" -f $_.Name, [math]::Round($_.Free/1GB,2)) }
Write-Output 'DONE'
