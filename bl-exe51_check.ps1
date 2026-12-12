$ErrorActionPreference = 'Continue'
$ids = @('flagged_projectile_new','grenade_projectile_new','timed_trigger','attach_node_transform','body_part_arrays_new','find_target_in_range')
$files = @('mod.rs','a.rs','u.rs','ar.rs','av.rs')
foreach ($root in @('A:\Project\openfo3-int6','A:\Project\openfo3-integrate')) {
  Write-Output "=== ROOT $root"
  $dir = Join-Path $root 'crates\fo3_combat\src\wv_b13'
  $exists = Test-Path $dir
  Write-Output ("WV_B13_DIR exists={0}" -f $exists)
  if ($exists) {
    $items = Get-ChildItem $dir -Filter *.rs
    Write-Output ("WV_B13_COUNT count={0} total_len={1}" -f ($items | Measure-Object).Count, ($items | Measure-Object Length -Sum).Sum)
    foreach ($f in $files) {
      $p = Join-Path $dir $f
      if (Test-Path $p) { Write-Output ("FILE {0} len={1} sha={2}" -f $f, (Get-Item $p).Length, (Get-FileHash $p -Algorithm SHA256).Hash) }
      else { Write-Output ("FILE {0} MISSING" -f $f) }
    }
  }
  $lib = Join-Path $root 'crates\fo3_combat\src\lib.rs'
  if (Test-Path $lib) {
    $hits = Select-String -Path $lib -Pattern 'wv_b13' -SimpleMatch
    Write-Output ("LIB wv_b13_hits={0}" -f ($hits | Measure-Object).Count)
    foreach ($h in $hits) { Write-Output ("  LIBLINE " + $h.Line.Trim()) }
    Write-Output ("LIB len={0} sha={1}" -f (Get-Item $lib).Length, (Get-FileHash $lib -Algorithm SHA256).Hash)
  }
  Set-Location $root
  Write-Output ("HEAD " + (git rev-parse HEAD))
  foreach ($id in $ids) {
    $out = git grep -n $id -- crates 2>$null
    $cnt = ($out | Measure-Object).Count
    Write-Output ("ID {0} gitgrep_hits={1}" -f $id, $cnt)
    foreach ($o in ($out | Select-Object -First 3)) { Write-Output ("  IDLINE " + $o) }
  }
  $out2 = git grep -n 'wv_b13' -- crates 2>$null
  Write-Output ("ID wv_b13 gitgrep_hits={0}" -f ($out2 | Measure-Object).Count)
}
Set-Location A:\Project\openfo3-int6
Write-Output "INT6 STATUS BEGIN"
git status --porcelain
Write-Output "INT6 STATUS END"
$exe = 'A:\Project\openfo3-int6\target\release\fo3_viewer.exe'
if (Test-Path $exe) { Write-Output ("EXE len={0} sha={1}" -f (Get-Item $exe).Length, (Get-FileHash $exe -Algorithm SHA256).Hash) }
