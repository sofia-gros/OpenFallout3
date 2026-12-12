Set-Location A:\Project\openfo3-integrate
$pat = 'parse_lighting_info|load_dynamic_effect|vector_arrays_equal|hotkey_wheel_present|save_load_name_forward|decal_value_lookup|effect_item_is_hostile|worldspace_cell_key|sky_entry_store|script_world_move|align_scene_accumulate|broadphase_allocator_pair|closest_ray_hit_collect|integrate_motion_job|initialize_world|shape_type_registration|contact_info_collect|callback_target_dispatch|edge_map_manifold_check|motion_state_construct|invoke_slot_handler|make_resource'
git grep -n -E $pat -- crates | Out-File -Encoding ascii A:\Project\mg39_grep.txt
Get-Content A:\Project\mg39_grep.txt
