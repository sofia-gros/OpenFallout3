# S2-W2-TESOBJREFR-BIND lane status

- Done 2026-12-05 JST. Worktree A:\Project\openfo3-s2-w23 (port/s2-w23), base 53e3b85 -> commit c76da5b (local only, no push). No builds/tests (verification queue's job).
- Result: **0 closures bound, all 79 closure parameters (30 functions) left in place.** Every closure in crates/fo3_physics/src/refr_runtime.rs was checked against its canon body (ledger-G051 traces in step2-scratch-tesobjrefr/traces.txt as spec; f3_decomp source as primary check). NONE of the 38 canon bodies calls a TESCORE foundation collaborator (TesForm registry lookup, TesFile record/chunk reading, DataHandlerCore). All collaborators are Havok/Gamebryo serialization, physics-world, generic-container, string-formatting or allocator operations, which fo3_esm::form_runtime does not provide. Binding any of them would require inventing semantics, which the brief forbids.
- Only change committed: a 10-line module-header note in refr_runtime.rs recording this audit outcome so a future lane does not re-audit. No code behaviour changed; the TESOBJREFR 38-row verification entry is unaffected.
- Note: form_runtime.rs itself is not yet present in the w23 tree (it lives on w14 @138b8f0 until integration); the audit used the w14 copy of the file for the API surface.

## Dependency outcome
- Cycle check: fo3_esm's Cargo.toml (w23 tree) depends only on byteorder / thiserror / flate2 / encoding_rs — it does NOT depend on fo3_physics, so a fo3_physics -> fo3_esm dependency would NOT create a cycle.
- Dependency NOT added: with zero bindings it would be an unused dependency. If a future canon body in this module ever does call a foundation collaborator, the dependency can be added safely at that point.

## Per-closure disposition (all LEFT, grouped by the precise gap)

### A. Havok packfile serialization stream — gap: form_runtime's TesFile reads ESM record/chunk bytes into owned buffers; it has no packfile-stream, live-object or WriteRef API
- load_world_object: prepare (stream Prepare), load_base, swap_object_endian, clear_data_array (object data-array clear/deallocate)
- save_single_object: compute_kind, endian_fixup, clear_array, write_ref (stream WriteRef of the linked reference), serialize_base, release (handle release)
- load_then_swap_record_word: load_base, virtual_get — canon getter is a `virtual` on the stream/argument object returning a pointer to the LIVE serialized object so the word at offset 0x1a can be byteswapped in place (f3_decomp tesobjectrefr_o2_variant.cpp: virtual GetRec/GetRef/vGet declarations, e.g. lines 4948, 5842, 6436, 6672). TesFile never exposes live object memory.
- swap_save_swap_record_word: get_record (same virtual getter), save_body (the save_single_object body)
- save_then_swap_record_dword: save_base, get_record (same virtual getter)
- load_then_swap_eight_record_words: load_base, get_record (same virtual getter)
- save_wrapped_then_swap_four_words / swap_save_swap_four_words: save_wrapped, get_record (same virtual getter)
- save_constraint_with_pivot_swaps: swap_pivot_b, swap_pivot_a (Havok constraint data pivot vector swaps), save_base (base binary save)
- fill_output_from_source: base_fill (base-class fill body)
- scale_sphere_fields: trailing_call (base-class body called with both arguments)

### B. Havok physics world / shapes / factories — gap: form_runtime provides no physics-world, shape, geometry or factory operations
- MotionObject::apply_offset_vector: load_vector (transform/vector load helper over the linked block + local 9-word block), guard (guard operation bracketing the target application), apply_to_target
- submit_owner_query: build_query, submit (character-proxy query construction + submission)
- fill_argument_transform_block: base_fill (base load body), transform_query (transform query producing 8 floats)
- update_phantom_in_world: update (world UpdatePhantom)
- dispatch_broad_phase_pairs: shape_type_at, table_index, dispatch (world dispatcher type-pair table + callback)
- build_sphere_geometry: create_geometry, apply_geometry, assign_name, submit
- build_shape_from_argument: create_shape, install_shape, release_temp (refcount release / virtual delete), finish
- create_projectile_with_mode: enter_section, allocate, initialize, leave_section (critical-section pair + factory + init)
- destroy_guarded_object_if_flagged: enter_guard (guard scope), destroy_object (object DestroyObject virtual)
- notify_projectile_event: call_slot_35, call_slot_41 (listener vtable slots)
- call_retrieved_target: retrieve, call_target
- construct_rigid_body_wrapper: retain_object, retain_wrapper, clear_source_object, install_object, release_wrapper, remove_object_reference (bhk/Havok refcount + SetHavokObject family)
- reset_peer: reset (peer holder reset body)

### C. Generic keyed containers — gap: NOT the TesForm registry (verified in canon source, see below)
- run_two_phase_lookup: primary_lookup, secondary_fill, export_step
- initialize_task_record: helper_init, secondary_helper (the secondary helper IS the two-phase lookup body itself, called with the target owner's query result)
- Canon evidence: the primary lookup is a linear key-membership scan over a private entry array (f3_decomp src/f3staging/f3blk_008e0000_o2.cpp, the 008e96a0 body: inner Has(k) loop); the secondary fill is a keyed-array scan that REMOVES the matched entry and returns its value (src/f3staging/f3blk_00920000_o2.cpp, the 009317a0 body: scan + RemoveAt); the export step is an entry-array store (same file, 00931740 body). FormGlobals::lookup_form / lookup_form_by_editor_id have different keys (form ID / editor ID), different storage (registry maps) and different semantics (no removal, no export-with-flag). No binding.

### D. Debug / viewer string formatting — gap: form_runtime provides no string-formatting helpers
- collect_world_object_debug_strings: base_debug_info, fill_body_debug
- collect_extended_debug_strings: collect_base, format_bool, format_pointer
- collect_sphere_viewer_strings: collect_base, make_radius_string

### E. Allocator — gap: form_runtime provides no allocator operations (modernization-adjacent, recorded for completeness)
- release_pooled_buffer: deallocate (the global allocator's Deallocate, called on the held buffer)

### Closure-free bodies (nothing to bind)
- swap_bytes_u32 / swap_bytes_u16, FixedWordBuffer::copy_words_clamped, delegate_boolean_query, shared_registry_entry, the four factory functions (create_projectile_object / create_controller_object / create_plain_data_object / create_callback_object), construct_singleton_helper (placement construction in allocator storage; arguments unused in canon).

## Canon citations
- Ledger traces: ~/workspace/openfallout3/step2-scratch-tesobjrefr/traces.txt (all 38 G051 rows).
- f3_decomp/src/fallout_shared/tesobjectrefr_o2_variant.cpp — virtual GetRec/GetRef/vGet declarations at lines 4948, 5842, 6039, 6436, 6672 (stream collaborator identity).
- f3_decomp/src/f3staging/f3blk_008e0000_o2.cpp — 008e96a0 body (key-set Has).
- f3_decomp/src/f3staging/f3blk_00920000_o2.cpp — 009317a0 body (remove-and-return lookup), 00931740 body (entry-array store).
- Foundation API audited: f3_decomp-independent port file crates/fo3_esm/src/form_runtime.rs @ w14 commit 138b8f0 (TesForm/FormGlobals, TesFile, DataHandlerCore public surfaces).
