$ErrorActionPreference = 'Continue'
$checks = @(
  @('crates\fo3_gamebryo_core\src\nextwave_b007_b.rs','dispatch_shape'),
  @('crates\fo3_gamebryo_core\src\b001_staging_logic.rs','destroy_by_type')
)
$ids = @('dispatch_shape','destroy_by_type','nextwave_b007_b','b001_staging_logic','wide_path_carries_all_five_operands_in_order','destroy_dispatch')
foreach ($root in @('A:\Project\openfo3-int6','A:\Project\openfo3-integrate')) {
  Write-Output "=== ROOT $root"
  Set-Location $root
  Write-Output ("HEAD " + (git rev-parse HEAD))
  Write-Output ("BRANCH " + (git rev-parse --abbrev-ref HEAD))
  foreach ($c in $checks) {
    $p = Join-Path $root $c[0]
    $ex = Test-Path $p
    if ($ex) { Write-Output ("CHK {0} id={1} exists=True len={2} sha={3}" -f $c[0], $c[1], (Get-Item $p).Length, (Get-FileHash $p -Algorithm SHA256).Hash) }
    else { Write-Output ("CHK {0} id={1} exists=False" -f $c[0], $c[1]) }
  }
  foreach ($id in $ids) {
    $out = git grep -n $id -- crates 2>$null
    $cnt = ($out | Measure-Object).Count
    Write-Output ("ID {0} gitgrep_hits={1}" -f $id, $cnt)
    foreach ($o in ($out | Select-Object -First 4)) { Write-Output ("  IDLINE " + $o) }
  }
  $vout = git grep -n 'dispatch_shape|destroy_by_type|nextwave_b007_b|b001_staging_logic' -- crates/fo3_viewer 2>$null
  Write-Output ("VIEWER-REF gitgrep_hits={0}" -f ($vout | Measure-Object).Count)
}
Set-Location A:\Project\openfo3-int6
Write-Output "INT6 STATUS BEGIN"
git status --porcelain
Write-Output "INT6 STATUS END"
$exe = 'A:\Project\openfo3-int6\target\release\fo3_viewer.exe'
if (Test-Path $exe) { Write-Output ("EXE len={0} sha={1}" -f (Get-Item $exe).Length, (Get-FileHash $exe -Algorithm SHA256).Hash) }
