$base = 'A:\Project\openfo3-p12-hud\'
$files = @(
  'crates\fo3_esm\src\lib.rs',
  'crates\fo3_viewer\src\hud\state.rs',
  'crates\fo3_viewer\src\hud\markers.rs',
  'crates\fo3_viewer\src\hud\mod.rs',
  'crates\fo3_viewer\src\app\hud_render.rs',
  'crates\fo3_viewer\src\app\mod.rs',
  'crates\fo3_viewer\src\app\init.rs',
  'crates\fo3_viewer\src\app\state.rs',
  'crates\fo3_viewer\src\app\update.rs',
  'crates\fo3_viewer\src\app\render.rs',
  'crates\fo3_viewer\src\hud_tests.rs',
  'crates\fo3_viewer\src\pipboy.rs',
  'crates\fo3_viewer\src\window_input.rs',
  'crates\fo3_viewer\src\main.rs',
  'crates\fo3_viewer\src\ui\mod.rs',
  'crates\fo3_viewer\src\loader\mod.rs',
  'crates\fo3_viewer\src\loader\cell.rs',
  'crates\fo3_viewer\src\action\door.rs'
)
foreach ($f in $files) {
  $h = Get-FileHash -Algorithm SHA256 -Path ($base + $f)
  Write-Output ($h.Hash.ToLower() + '  ' + $f.Replace('\','/'))
}
