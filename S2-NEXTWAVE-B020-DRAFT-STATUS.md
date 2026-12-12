# S2-NEXTWAVE-B020-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B020-DRAFT (STEP2 draft-maximization, bundle B020 = 80 rows / 16 canon files).
- Scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b020/ (rows.json + traces.txt; 80/80 queue rows extracted from typefamily.tsv bundle=B020 set, traces pulled from the ledger chunks).
- Work clone: ~/workspace/openfallout3/vm-drafts/b020 (git clone --local from vm-drafts/BASE, branch `nextwave-b020-draft`, identity sofia-gros <sofiagros4@gmail.com>). No PC use. Local commit only, no push.
- Commit: **38dfa1a** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- GEN-CLEAR exclusion: typefamily.tsv B020 rows are all family=HAND with held empty — no GEN-CLEAR rows in this bundle, nothing excluded on that ground. No held rows either.
- Placement: fo3_gamebryo_core: `b020_shared`, `b020_main`, `b020_particle_a`, `b020_particle_b`, `b020_particle_c`, `b020_system` (+ per-module `*_tests` files); fo3_physics: `b020_havok`, `b020_havok_class` (+ tests). All files ≤400 lines. Japanese doc comments; NO decompiler identifiers in port code or comments (verified by grep).
- Tests: full scoped run `cargo test -p fo3_gamebryo_core -p fo3_physics --lib` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, toolchain 1.99.1): **fo3_gamebryo_core 1053 passed / 0 failed; fo3_physics 48 passed / 0 failed**, of which **48 are new B020 tests**. Expected values are independent literals from the traces. Warnings in touched (b020) files: **0** (pre-existing warnings in untouched files remain).
- Mode: DRAFT-MAXIMIZATION — no RA call, no PASS self-certification anywhere below.

## Result totals (80 queue rows)
- Implemented: **75**
- Partial (core computation landed, named remainder as explicit seam/input): **5**
- Named holds: **0**

## Per-row table

### nisortadjustnode.cpp (b020_main)
- G069:395 — implemented — update_item_flags (hide = adjust_code != 1; start count → process seam → end count; set/clear 0x40 over the new range)
- G069:396 — implemented — clone_sort_node (alloc seam → copy-member seam → adjust_code copy)
- G069:397 — implemented — load_child_list (read seam; version < 0x14000004 → get-loaded seam)
- G069:398 — implemented — load_sort_adjust_node (base seam → 4-byte mode → >=2 clamps to 0 → legacy seam on old version)
- G069:399 — implemented — write_node_to_stream (base write seam → adjust-code write seam)

### nitarray_h_unit_o2_variant.cpp (b020_main)
- G069:15 — implemented — register_two_named_entries (add first entry, count, add second entry built with that count, return count)
- G069:40 — implemented — char_ptr_array_add (null → -1; empty-slot reuse with counter; grow by grow_by at capacity; append returns old count)
- G069:434 — implemented — append_constraint_viewer_strings (optional Type entry, "0x%8X" entity A/B entries, priority entry)
- G069:437 — partial — append_work_data_constraint_strings: base seam, threshold (default 0.0) and broken-flag (default false) entries and the inner-shell notify/save/destroy(1) sequence are implemented; the growth behaviour of the grow-append placement itself is not modelled in the shared string-array model (named seam for RA)
- G069:438 — implemented — append_angle_constraint_strings (five f32 entries at byte offsets 0xa0/0xb0/0xb4/0x88/0x8c, each with count/capacity re-read and grow-to count+growth)

### nitrishapedynamicdata.cpp (b020_main)
- G069:237 — implemented — get_strip_info (strips = field 0x5a, strip lengths = none, tri list = field 0x48, sum = strips × 3)
- G069:238 — implemented — tri_shape_dynamic_equals (base-equals seam && field 0x58 && field 0x5a, short-circuit)
- G069:241 — implemented — load_tri_shape_dynamic (base seam → u16 active vertices → u16 active triangles)
- G069:242 — implemented — copy_active_counts (base-copy seam → other-stream reads into 0x58, 0x5a in order)
- G069:243 — implemented — append_active_counts (tri-list-info seam → name entry → two named u16 entries)

### nipsysairfieldairfrictionctlr.cpp (b020_particle_a)
- G072:403 — implemented — has_modifier_after (particle-system gate → first modifier → next-chain walk for the target token 0x012027a8)
- G072:405 — implemented — set_air_friction (clamp to [0.0, 1.0] in trace order, then store)
- G072:469 — implemented — forward_two_int_check (direct delegate transfer)
- G072:470 — implemented — air_friction_name_token (0x012027b8)
- G072:471 — implemented — append_air_friction_strings (base seam → name entry with grow-then-set_at)

### nipsysgrowfademodifier.cpp (b020_particle_a)
- G072:287 — implemented — compute_particle_scales (grow/fade coefficients, min ratio, range = 1 − initial scale; the scale floor is an external constant in the trace and is taken as an input — RA flag)
- G072:288 — implemented — clone_grow_fade (alloc seam → copy seam → five field copies; alloc-failure path in canon dereferences null = undefined behaviour, recorded as out of scope and not imitated)
- G072:290 — implemented — load_grow_fade (base seam → f32/u16/f32/u16/f32 in trace order via source seam)
- G072:291 — implemented — append_grow_fade_strings (base seam → name entry → five named entries in order)
- G072:521 — implemented — grow_fade_name_token (0x012026f8)

### nipsysmodifieractivectlr.cpp (b020_particle_a)
- G072:28 — implemented — construct_modifier_active_controller (base-construct seam → vtable token 0x010c0d2c)
- G072:268 — implemented — get_active_byte (byte at offset 0x14)
- G072:269 — implemented — set_active_byte (apply seam only when the current byte differs)
- G072:441 — implemented — create_from_bool_query (query seam → alloc seam (0x18) → construct seam; alloc failure → none)
- G072:442 — implemented — replace_owned_object (base seam → version >= 0x0a010068 early return → source seam → refcount swap)

### nipsysmodifierfloatctlr.cpp (b020_particle_b)
- G072:446 — implemented — link_float_controller (base seam → version < 0x0a010068 only: loaded-object seam → interpolator construct → refcount swap)
- G072:447 — implemented — update_float_controller (flag 0x20 → controller time = external time constant taken as input (RA flag); else advance seam → always-update gate → evaluate → target-set seam)
- G072:539 — implemented — float_ctlr_name_token (0x012026d8)
- G072:540 — implemented — set_interpolator_float_value (null → cast none; value fetch always; set only when cast succeeded)
- G072:541 — implemented — append_float_ctlr_strings (base seam → name entry with grow-then-set_at)

### nipsysradialfieldmodifier.cpp (b020_particle_b)
- G072:252 — implemented — update_radial_field (delta translation seam value; per-particle dt != 0 gate; position cursor advances only inside the gate; value += (pos − delta) × dt × influence)
- G072:253 — implemented — load_radial_field (base seam → 4-byte bound radius)
- G072:254 — implemented — save_radial_field (base seam → type-field write seam)
- G072:256 — implemented — append_radial_field_strings (base seam → name entry → "RadialType" entry)
- G072:424 — implemented — radial_field_defaults (six zero fields, vtable token 0x010c0b5c)

### nipsysresetonloopctlr.cpp (b020_particle_b)
- G073:8 — implemented — is_reset_target_of_type (no target → false; RTTI chain walk for token 0x01202538)
- G073:9 — implemented — create_reset_cloneable (alloc 0x38 seam → base ctor → time field = −FLT_MAX → vtable 0x010be8e4 → process-clone seam; failure path still calls process-clone with none, as traced)
- G073:10 — implemented — update_reset_on_loop (flags &= 0xfff9; target + base-update==0 gate; sentinel reset, notify when current > start, current = start)
- G073:90 — implemented — reset_on_loop_name_token (0x012026a8)
- G073:91 — implemented — append_reset_on_loop_strings (base seam → name entry with grow-then-set_at)

### nipsysupdatectlr.cpp (b020_particle_c)
- G073:54 — implemented — time_controller_default (frequency 1.0, lo = +FLT_MAX, other times = −FLT_MAX, flags = (0 & 0xff6c) | 0x4c)
- G073:56 — implemented — create_update_controller_clone (alloc 0x34 seam → base ctor → zero fields → vtable 0x010be6b4; process-clone seam always called)
- G073:57 — implemented — update_spawned_controller (flags (f & 0xfffd) | 4, last = −FLT_MAX, first-kind-match list walk, threshold gate with item flags & 6, base-update seam, fields zeroed, owner seam when unhandled; the aux field's initial token value is not numeric in the trace and is taken as an input — RA flag)
- G073:58 — implemented — set_target_and_link (set-target seam → tail walk → self check → tail/owner link seams → held-link refcount release and clear)
- G073:98 — implemented — append_update_ctlr_strings (base seam → name entry with grow-then-set_at)

### nipsysupdatetask.cpp (b020_particle_c)
- G073:62 — implemented — assign_ref_and_value (refcount swap only when the reference differs; value always stored)
- G073:63 — implemented — release_system_and_dispatch (system + not-disabled gate → update seam with task time → refcount release → clear; dispatch seam always)
- G073:65 — implemented — destroy_manager (count = 0, instance deleted via seam, current = default)
- G073:66 — implemented — return_task_to_pool (held refcount decrement, release seam at 0, clear; critical-section seams around pool-add seam; returns true)
- G073:67 — implemented — pop_task (critical section; empty → append-records seam and capacity ×2, count refilled by the seam's additions as modelled; swap-remove of pool head)

### nifile_console.cpp (b020_system)
- G075:5 — implemented — file_stream_new (base seam → open-mode kind by mode 0/1/other → open seam → good flag → buffer alloc only when opened and buf_size > 0)
- G075:6 — implemented — file_stream_flush (read mode clears read size; write path short-write → good = false, return false; pos = 0)
- G075:7 — implemented — get_file_size (tell → negative → 0; seek end, tell, seek back; negative length → 0)
- G075:11 — implemented — file_stream_seek (good gate; in-buffer relative seek fast path; read-mode offset correction; flush → seek seam → total/stream flags from tell)
- G075:13 — implemented — read_line (byte-at-a-time, CR skipped, LF or short read stops, NUL terminated, returns total bytes read)

### nimemstream.cpp (b020_system)
- G074:40 — implemented — mem_stream_seek_relative (pos + delta in [0, capacity) only)
- G074:42 — implemented — mem_stream_write (read-only → 0; grow ×2 or to length+need; copy at pos; length extends; returns count)
- G074:43 — implemented — mem_stream_read (count clamped to length − pos; copy; pos advances)
- G074:44 — implemented — mem_stream_read_swapped (length 0 → 0; clamped copy; swap seam called with the original length and both args; returns copied)
- G074:45 — implemented — mem_stream_set_swap_mode (swap flag pair set/cleared together)

### hkmatrix6.cpp (b020_havok)
- G091:14 — implemented — matrix6_set_from_transposed (block copy with [0][1]/[1][0] exchanged)
- G091:15 — partial — matrix6_multiply: the 2×2 loop structure, cursor advances (+12/+24), second-kernel write and 12-component addition are implemented; the multiply kernel itself is a named seam (its body is a separate canon function not in this row's trace)
- G091:36 — partial — vector_block6_add: all six groups are added component-wise; the trace distinguishes plain add (first three groups) from add4 (last three) and that distinction is collapsed into one component addition — named for RA
- G091:37 — implemented — vectors12_subtract (grouped then individual, all component-wise subtraction)
- G091:38 — implemented — matrix6_transform_vectors (broadcast order y, x, z per trace; out[0] = b + a, out[1] = e + d)

### hkclass.cpp (b020_havok_class)
- G111:6 — implemented — init_bit_offset (lookup called twice as traced; present → base + bit offset, absent → 0)
- G111:22 — implemented — get_member_value (resolve seam twice, non-zero early return; type 0x14 class-descriptor path; type 0x18 enum path with descriptor + signed read, each called twice as traced; fallback set-data seam)
- G111:23 — partial — write_class_to_stream: full member-loop logic (0x18/0x1f width xor, 0x400 alt-type swap to 0x13, enum/name/type/subtype/alt/array-size/flags write order, counts and finish) is implemented; the recursive parent-class walk is modelled as a precomputed parent_chain list written in order (named seam for RA)
- G111:24 — implemented — compute_class_signature (write-to-crc seam per class, local flag stops recursion, parent fetched twice per step as traced, finish fetched twice, second value returned)
- G111:25 — implemented — variant_set_data (type lookup twice; element count <= 0x40 → set type, copy count bytes, return 0; else return 1)

### hkpboxboxagent.cpp (b020_havok)
- G171:2 — implemented — register_box_box_agent (flags zeroed, function set built, register seam called with (funcs, 2, 2))
- G171:3 — implemented — dispatch_entries_and_delete (per-entry target seam calls in order, then deleted flag)
- G171:4 — implemented — create_box_agent_or_fallback (two limit checks against factor × constant — the constant is an external value in the trace and is taken as an input (RA flag); alloc (0x50, 0x1f) seam → size 0x50, flag 1, arg token, vtable 0x00e7f32c → sub-construct seam; fallback seam on either limit)
- G171:7 — partial — agent function fill: represented inside register_box_box_agent's function-set construction with both flags zeroed; three of the four function tokens are named only (no address values) in the trace, so the tokens are taken as inputs (named seam for RA)
- G171:8 — implemented — register_static_collision_agent (is_flipped = false, is_predictive = true, register seam with (funcs, 1, 1))

## Flags for the RA / verification lanes
- External constants taken as inputs (values not in the traces): grow/fade scale floor (G072:287), float-controller global time value (G072:447), spawned-controller aux-field initial value (G073:57), box-agent factor constant (G171:4), three box-agent function tokens (G171:7).
- G091:36 add vs add4 distinction and G091:15 multiply kernel body need canon confirmation.
- G111:23 parent-chain recursion is modelled as an ordered list; nesting/recursion equivalence is for RA.
- Pop-task refill (G073:67): the record-append step's effect on the available count is modelled as refilling to the pool length.
