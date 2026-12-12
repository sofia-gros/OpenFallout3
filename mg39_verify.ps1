Set-Location A:\Project\openfo3-integrate
git status --porcelain
$files = @(
'crates/fo3_physics/src/wb2_c.rs','crates/fo3_physics/src/wb3_i.rs','crates/fo3_physics/src/nb5_i.rs','crates/fo3_physics/src/wb3_f.rs','crates/fo3_physics/src/wb3_g.rs','crates/fo3_physics/src/wb2_f.rs','crates/fo3_physics/src/physics_agents6.rs','crates/fo3_physics/src/nb6_d.rs','crates/fo3_physics/src/wb1_b.rs','crates/fo3_physics/src/wb2_e.rs','crates/fo3_physics/src/havok_geometry_utils.rs','crates/fo3_physics/src/havok_vector_math.rs','crates/fo3_physics/src/lib.rs',
'crates/fo3_gamebryo_core/src/core_small2.rs','crates/fo3_gamebryo_core/src/wb2_a.rs','crates/fo3_gamebryo_core/src/nb6_c.rs','crates/fo3_gamebryo_core/src/dynamic_effect_load.rs','crates/fo3_gamebryo_core/src/lib.rs',
'crates/fo3_render/src/lighting_info.rs','crates/fo3_render/src/lib.rs')
foreach ($f in $files) { $h = (Get-FileHash $f -Algorithm SHA256).Hash.ToLower(); Write-Output "$h  $f" }
