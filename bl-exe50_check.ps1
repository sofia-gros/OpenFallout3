$ErrorActionPreference = 'Continue'
$checks = @(
  @('crates\fo3_gamebryo_core\src\dynamic_effect_load.rs','load_dynamic_effect'),
  @('crates\fo3_physics\src\havok_geometry_utils.rs','weld_triangle_vertices'),
  @('crates\fo3_gamebryo_core\src\wb1_a.rs','hotkey_wheel_present'),
  @('crates\fo3_gamebryo_core\src\core_small2.rs','save_load_name_forward'),
  @('crates\fo3_gamebryo_core\src\core_small2.rs','decal_value_lookup'),
  @('crates\fo3_gamebryo_core\src\wb2_a.rs','worldspace_cell_key'),
  @('crates\fo3_physics\src\wb1_b.rs','script_world_move'),
  @('crates\fo3_gamebryo_core\src\nb6_c.rs','effect_item_is_hostile'),
  @('crates\fo3_gamebryo_core\src\wb2_a.rs','sky_entry_store'),
  @('crates\fo3_physics\src\wb2_c.rs','align_scene_accumulate'),
  @('crates\fo3_physics\src\wb1_b.rs','broadphase_allocator_pair'),
  @('crates\fo3_physics\src\nb5_i.rs','create_target_agent'),
  @('crates\fo3_physics\src\nb6_d.rs','match_test'),
  @('crates\fo3_physics\src\wb2_e.rs','closest_ray_hit_collect'),
  @('crates\fo3_physics\src\wb2_e.rs','hit_fraction'),
  @('crates\fo3_physics\src\wb3_f.rs','shape_type_registration'),
  @('crates\fo3_physics\src\wb3_g.rs','build_jacobian_contact'),
  @('crates\fo3_physics\src\wb2_f.rs','callback_target_dispatch'),
  @('crates\fo3_physics\src\physics_agents6.rs','ConstraintFilterOwner'),
  @('crates\fo3_physics\src\wb3_i.rs','integrate_motion_job'),
  @('crates\fo3_physics\src\wb4_f.rs','edge_map_manifold_check')
)
foreach ($root in @('A:\Project\openfo3-int6','A:\Project\openfo3-integrate')) {
  Write-Output "=== ROOT $root"
  foreach ($c in $checks) {
    $p = Join-Path $root $c[0]
    $exists = Test-Path $p
    $cnt = -1; $hash = '-'; $len = -1
    if ($exists) {
      $cnt = (Select-String -Path $p -Pattern $c[1] -SimpleMatch -AllMatches | ForEach-Object { $_.Matches.Count } | Measure-Object -Sum).Sum
      if ($null -eq $cnt) { $cnt = 0 }
      $hash = (Get-FileHash $p -Algorithm SHA256).Hash.Substring(0,12)
      $len = (Get-Item $p).Length
    }
    Write-Output ("CHK {0} id={1} exists={2} count={3} len={4} sha={5}" -f $c[0], $c[1], $exists, $cnt, $len, $hash)
  }
  # lib.rs registration lines for the new modules
  foreach ($lib in @('crates\fo3_gamebryo_core\src\lib.rs','crates\fo3_physics\src\lib.rs','crates\fo3_render\src\lib.rs')) {
    $lp = Join-Path $root $lib
    if (Test-Path $lp) {
      $hits = Select-String -Path $lp -Pattern 'dynamic_effect_load|havok_geometry_utils|core_small2|wb2_a|nb6_c|wb2_c|nb5_i|nb6_d|wb3_f|wb3_g|wb2_f|wb3_i|physics_agents6' -AllMatches
      Write-Output ("LIB {0} reghits={1}" -f $lib, ($hits | Measure-Object).Count)
      foreach ($h in $hits) { Write-Output ("  LIBLINE " + $h.Line.Trim()) }
    }
  }
}
# int6 state
Set-Location A:\Project\openfo3-int6
Write-Output ("INT6 HEAD " + (git rev-parse HEAD))
Write-Output "INT6 STATUS BEGIN"
git status --porcelain
Write-Output "INT6 STATUS END"
$exe = 'A:\Project\openfo3-int6\target\release\fo3_viewer.exe'
if (Test-Path $exe) {
  Write-Output ("EXE len={0} sha={1}" -f (Get-Item $exe).Length, (Get-FileHash $exe -Algorithm SHA256).Hash)
}
# viewer references (single scoped directory only)
$hits = Get-ChildItem 'A:\Project\openfo3-int6\crates\fo3_viewer\src' -Filter *.rs | Select-String -Pattern 'dynamic_effect_load|havok_geometry_utils|core_small2|nb6_c|wb2_a|wb2_c|nb5_i|nb6_d|wb3_f|wb3_g|wb2_f|wb3_i|physics_agents6|hotkey_wheel_present|sky_entry_store' -AllMatches
Write-Output ("VIEWER refhits={0}" -f ($hits | Measure-Object).Count)
foreach ($h in $hits) { Write-Output ("  VREF " + $h.Filename + ':' + $h.LineNumber + ' ' + $h.Line.Trim()) }
