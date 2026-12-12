$ErrorActionPreference = 'Continue'
$checks = @(
  @('crates\fo3_gamebryo_core\src\core_small3.rs','actor_controller_update'),
  @('crates\fo3_gamebryo_core\src\b001_staging_tables.rs','form_type_field_value'),
  @('crates\fo3_gamebryo_core\src\staging_m46_d.rs','staging_m46_d'),
  @('crates\fo3_gamebryo_core\src\staging_m46_a.rs','small_category_of'),
  @('crates\fo3_gamebryo_core\src\b001_staging_logic.rs','remove_all_default_extra'),
  @('crates\fo3_gamebryo_core\src\b010_ui_tiles.rs','init_tile_3d'),
  @('crates\fo3_gamebryo_core\src\b001_staging_logic2.rs','codex_resolve_selection'),
  @('crates\fo3_gamebryo_core\src\b006_stand_ins.rs','read_record_353'),
  @('crates\fo3_gamebryo_core\src\box_distance.rs','line_box_squared_distance'),
  @('crates\fo3_gamebryo_core\src\vertex_conversion.rs','convert_vertex_components'),
  @('crates\fo3_gamebryo_core\src\viewer_string_appends.rs','copy_viewer_string'),
  @('crates\fo3_gamebryo_core\src\b015_forwarders.rs','forward_byte_copy'),
  @('crates\fo3_gamebryo_core\src\b038_small_twins.rs','save_with_base4'),
  @('crates\fo3_gamebryo_core\src\wv_m47\m01_scalar.rs','compare_float_descending'),
  @('crates\fo3_physics\src\havok_geometry_utils.rs','weld_triangle_vertices'),
  @('crates\fo3_physics\src\wb1_e.rs','wb1_e'),
  @('crates\fo3_physics\src\physics_type_codes.rs','shape_container_code_for')
)
$mods = @('core_small3','b001_staging_tables','staging_m46_d','staging_m46_a','b001_staging_logic','b010_ui_tiles','b001_staging_logic2','b006_stand_ins','box_distance','vertex_conversion','viewer_string_appends','b015_forwarders','b038_small_twins','wv_m47','havok_geometry_utils','wb1_e','physics_type_codes')
foreach ($root in @('A:\Project\openfo3-int6','A:\Project\openfo3-integrate')) {
  Write-Output "=== ROOT $root"
  Set-Location $root
  Write-Output ("HEAD " + (git rev-parse HEAD))
  foreach ($c in $checks) {
    $p = Join-Path $root $c[0]
    $ex = Test-Path $p
    if ($ex) { Write-Output ("CHK {0} id={1} exists=True len={2} sha={3}" -f $c[0], $c[1], (Get-Item $p).Length, (Get-FileHash $p -Algorithm SHA256).Hash.Substring(0,12)) }
    else { Write-Output ("CHK {0} id={1} exists=False" -f $c[0], $c[1]) }
  }
  foreach ($librel in @('crates\fo3_gamebryo_core\src\lib.rs','crates\fo3_physics\src\lib.rs')) {
    $lib = Join-Path $root $librel
    $reg = 0
    foreach ($m in $mods) { $h = Select-String -Path $lib -Pattern $m -SimpleMatch; if ($h) { $reg += ($h | Measure-Object).Count } }
    Write-Output ("LIB {0} reghits={1}" -f $librel, $reg)
  }
  foreach ($c in $checks) {
    $out = git grep -n $c[1] -- crates 2>$null
    $cnt = ($out | Measure-Object).Count
    Write-Output ("ID {0} gitgrep_hits={1}" -f $c[1], $cnt)
    foreach ($o in ($out | Select-Object -First 2)) { Write-Output ("  IDLINE " + $o) }
  }
  $vout = git grep -n 'core_small3|b038_small_twins|wv_m47|physics_type_codes' -- crates/fo3_viewer 2>$null
  Write-Output ("VIEWER-REF gitgrep_hits={0}" -f ($vout | Measure-Object).Count)
}
Set-Location A:\Project\openfo3-int6
Write-Output "INT6 STATUS BEGIN"
git status --porcelain
Write-Output "INT6 STATUS END"
$exe = 'A:\Project\openfo3-int6\target\release\fo3_viewer.exe'
if (Test-Path $exe) { Write-Output ("EXE len={0} sha={1}" -f (Get-Item $exe).Length, (Get-FileHash $exe -Algorithm SHA256).Hash) }
