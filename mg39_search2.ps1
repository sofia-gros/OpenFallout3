Set-Location A:\Project\openfo3-integrate
git grep -n -E 'LtIntegrate|StIntegrateMotions|align_scene|shape_type_registration|contact_info|integrate_motion|motion_state|slot_handler|worldspace_cell|sky_entry|decal_value|save_load_name|effect_item_is_hostile|vector_arrays|parse_lighting|apply_mask|callback_target|initialize_world' -- crates | Out-File -Encoding ascii A:\Project\mg39_grep2.txt
Get-Content A:\Project\mg39_grep2.txt
