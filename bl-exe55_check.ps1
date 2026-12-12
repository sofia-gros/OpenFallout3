$ErrorActionPreference = 'Continue'
$files = @('nw_b111_core.rs','nw_b111_extra.rs','nw_b111_tests.rs')
$ids = @('nw_b111_core','nw_b111_extra','nw_b111_tests','b111_00644100_angle_degrees','b111_00645920_compare_distance','angle_644100_factor_precision_f32','angle_644100_pi_addend_is_float_pi_widened','compare_distance_645920_f32_rounding')
foreach ($root in @('A:\Project\openfo3-int6','A:\Project\openfo3-integrate')) {
  Write-Output "=== ROOT $root"
  Set-Location $root
  Write-Output ("HEAD " + (git rev-parse HEAD))
  Write-Output ("BRANCH " + (git rev-parse --abbrev-ref HEAD))
  Write-Output ("LOG1 " + (git log --oneline -1))
  foreach ($f in $files) {
    $p = Join-Path $root ("crates\fo3_ui\src\" + $f)
    if (Test-Path $p) { Write-Output ("CHK {0} exists=True len={1} sha={2}" -f $f, (Get-Item $p).Length, (Get-FileHash $p -Algorithm SHA256).Hash) }
    else { Write-Output ("CHK {0} exists=False" -f $f) }
  }
  $lib = Join-Path $root 'crates\fo3_ui\src\lib.rs'
  if (Test-Path $lib) { Write-Output ("LIB sha={0}" -f (Get-FileHash $lib -Algorithm SHA256).Hash) }
  foreach ($id in $ids) {
    $out = git grep -n $id -- crates 2>$null
    $cnt = ($out | Measure-Object).Count
    Write-Output ("ID {0} gitgrep_hits={1}" -f $id, $cnt)
    foreach ($o in ($out | Select-Object -First 8)) { Write-Output ("  IDLINE " + $o) }
  }
  $all = git grep -l 'nw_b111' -- crates 2>$null
  Write-Output "ALLFILES-BEGIN"
  foreach ($o in $all) { Write-Output ("  FILE " + $o) }
  Write-Output "ALLFILES-END"
  $vout = git grep -n 'nw_b111|b111_0064|b111_0065' -- crates/fo3_viewer 2>$null
  Write-Output ("VIEWER-REF gitgrep_hits={0}" -f ($vout | Measure-Object).Count)
  Write-Output "STATUS-BEGIN"
  git status --porcelain
  Write-Output "STATUS-END"
}
Set-Location A:\Project\openfo3-int6
$exe = 'A:\Project\openfo3-int6\target\release\fo3_viewer.exe'
if (Test-Path $exe) { Write-Output ("EXE len={0} sha={1}" -f (Get-Item $exe).Length, (Get-FileHash $exe -Algorithm SHA256).Hash) }
$prev = 'A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe'
if (Test-Path $prev) { Write-Output ("PREV len={0} sha={1}" -f (Get-Item $prev).Length, (Get-FileHash $prev -Algorithm SHA256).Hash) }
Set-Location A:\Project\openfo3-integrate
Write-Output ("INTEGRATE-LOG " + (git log --oneline -3 | Out-String))
git branch -a 2>$null | Select-Object -First 10
Write-Output ("MAIN-HEAD " + (git rev-parse main))
Write-Output ("MAIN-LOG1 " + (git log --oneline -1 main))
Set-Location A:\Project\openfo3-int6
