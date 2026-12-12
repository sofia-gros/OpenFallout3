# S2-NEXTWAVE-B029-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B029-DRAFT (STEP 2 draft-first, bundle B029 = 77 rows / 11 files).
- Worktree: ~/workspace/openfallout3/vm-drafts/b029
  (git clone --local from vm-drafts/BASE, branch `nextwave-b029-draft`,
  identity sofia-gros <sofiagros4@gmail.com>). No PC use. No push.
- Commit: **7f324e6** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- Row extraction: step2-scratch-nextwave-b029/rows.json + traces.txt.
  The 77 queue rows are exactly the typefamily.tsv bundle=B029 set (ledger:line), 7 per file.
  11 further work rows in the same 11 files are NOT in bundle B029 (prep exclusion sets;
  recorded in extra_not_in_bundle.json) — skipped, not drafted.
- GEN-CLEAR exclusion check: all 77 B029 rows are family HAND in typefamily.tsv;
  no GEN-CLEAR rows in this bundle — nothing excluded on that ground. No held rows.
- Execution-risk notice on this lane's own project-output read (SPEC/B012 status):
  recorded; work continued under the owner's standing pre-authorization
  (2026-11-26 rule / AGENTS.md execution-risk rule). That output was read as text only.
- Placement: 7 new modules in crates/fo3_gamebryo_core/src/ (b029_particle_a..g) and
  4 in crates/fo3_physics/src/ (b029_hkvector, b029_bvtree, b029_capsule_triangle,
  b029_multisphere) + lib.rs registration in both crates. All files ≤400 lines.
  Japanese doc comments; NO decompiler identifiers in port code or comments.
- Tests: `cargo test -p fo3_gamebryo_core -p fo3_physics --lib` (flock,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch):
  fo3_gamebryo_core **1042 passed / 0 failed**, fo3_physics **60 passed / 0 failed**,
  of which **49 are new B029 tests** (29 gamebryo + 20 physics).
  Expected values are independent literals from the traces.
  Warnings in touched (b029) files: **0** (pre-existing warnings elsewhere untouched).
- Mode: DRAFT-MAXIMIZATION — no RA call, no PASS self-certification anywhere below.

## Result totals (77 queue rows)
- Implemented: **74**
- Partial (core computation landed, remainder as named seam): **2**
- Named holds: **1**

## Per-row table

### nipsysmodifierctlr.cpp (b029_particle_a)
- G072:239 — implemented — modifier_ctlr_load (base load seam, then serialize target-modifier name)
- G072:241 — implemented — modifier_ctlr_process_clone (clone map; target modifier remapped only when both targets exist)
- G072:245 — implemented — modifier_ctlr_set_target (slot 0x3c cleared, base set-target, FindModifier seam when slot 0x2c set)
- G072:246 — implemented — is_target_particle_system (RTTI chain walk, empty-name token gate, find-by-name seam)
- G072:247 — implemented — modifier_ctlr_load_with_target (base load; relink seam when target slot set)
- G072:248 — implemented — append_modifier_info (grow-then-write appends: type name, "Modifier Name" entry)
- G072:538 — implemented — same body as G072:246 (unbound-body duplicate record; one implementation covers both rows)

### nipsysgravityfieldmodifier.cpp (b029_particle_b)
- G072:295 — implemented — gravity_field_new (original + normalized direction, magnitude/unitize)
- G072:297 — implemented — gravity_field_load (base load, direction load, copy to normalized, unitize)
- G072:298 — implemented — apply_gravity_to_particles (field→psys transform, unitized direction × influence, per-particle dt gate)
- G072:299 — implemented — gravity_field_clone (alloc seam, process-clone seam, direction copied to both fields, unitize)
- G072:301 — implemented — apply_force_to_particles (early-outs, gravity delegation seam, attenuation with f64 x-component)
- G072:517 — implemented — GRAVITY_NAME_TABLE_TOKEN constant (name-table reference token)
- G072:518 — implemented — gravity_append_viewer_strings (base seam + name-table string + "Direction" string appends)

### nipsysemitterctlrdata.cpp (b029_particle_c)
- G072:322 — implemented — emitter_data_equals (identity seam, field compares, compare-table over both key arrays, other-key first)
- G072:323 — implemented — set_key_array1 (free seam, size table by type, empty case zeroes all four fields)
- G072:324 — implemented — set_key_array2 (size table at type+30, empty case keeps request type)
- G072:326 — implemented — emitter_data_load (group read, birth-rate keys, active keys with version-gated type read / step-key default)
- G072:327 — implemented — emitter_data_load_binary (offset-8 count gate, per-iteration visibility count re-read loop)
- G072:328 — implemented — append_birth_rate_keys (type name, counts, LINKEY/BEZKEY/TCBKEY/Unknown switch)
- G072:495 — implemented — EMITTER_DATA_NAME_TABLE_TOKEN constant (name-table reference token)

### nipsyscolormodifier.cpp (b029_particle_d)
- G072:344 — implemented — update_color (null color array early-out, t = X/Y clamped to lo/hi key times, interpolate seam)
- G072:347 — implemented — set_color_data (same-data no-op, dec/inc ref seams, lo/hi key times from first/last key)
- G072:349 — implemented — create_color_modifier (factory)
- G072:350 — implemented — color_modifier_link (base link seam, then set_color_data of streamed object)
- G072:352 — implemented — color_modifier_append_strings (base seam, type name, child virtual append seam)
- G072:484 — implemented — color_modifier_load_binary (base load seam, stream-state reset seam)
- G072:485 — implemented — color_modifier_create_and_init (0x24 alloc seam, zeroed times, init seam, set held color data)

### nipsyssphereemitter.cpp (b029_particle_e)
- G073:25 — implemented — generate_sphere_point (radius/angles from unit-random seam, 512-entry sin/cos tables, rotation applied to position and velocity)
- G073:26 — implemented — sphere_emitter_clone (alloc seam, radius reset, process-clone seam, radius copy)
- G073:27 — implemented — sphere_emitter_create (alloc seam, radius 0)
- G073:29 — implemented — sphere_emitter_load (base load seam, 4-byte radius read)
- G073:30 — implemented — sphere_emitter_append_two_values (type name + "Bound Radius" value appends)
- G073:31 — implemented — sphere_emitter_init (field at 0x54 = 0)
- G073:93 — implemented — sphere_emitter_equals (base-equals seam, cylinder radius compare)

### nipsysturbulencefieldmodifier.cpp (b029_particle_f)
- G073:47 — implemented — apply_random_offset (symmetric-random seam ×3 per particle × influence)
- G073:48 — implemented — apply_within_field (field→psys transform, squared-length <= field strength gate)
- G073:49 — implemented — turbulence_clone (alloc seam, defaults from constants seam, frequency copy, magnitude = default or 1/frequency)
- G073:50 — implemented — turbulence_load (base load seam, frequency read, inverse = default or 1/frequency)
- G073:51 — implemented — update_turbulence (time-window gate, scalar/count/field gates, attenuation-0 delegation seams, attenuated loop with f64 third component)
- G073:52 — implemented — turbulence_append_strings (base seam, type name, "Frequency" value)
- G073:96 — implemented — same body as G073:49 (marker duplicate record; one implementation covers both rows)

### nipsysvortexfieldmodifier.cpp (b029_particle_g)
- G073:80 — implemented — vortex_delta (projection removal, zero check, cross product)
- G073:81 — implemented — vortex_clone (alloc seam, process-clone seam, direction copy)
- G073:82 — implemented — apply_vortex (transform, unitized direction, distance vs squared-limit compare as traced)
- G073:83 — implemented — force_owner_apply (combined transform seam inputs, age = delta − particle age, coefficient scaling per component)
- G073:84 — implemented — vortex_append_name_and_direction (base seam, type name, "Direction" appends)
- G073:85 — implemented — air_field_process_clone (held object remap; unmapped case keeps original id)
- G073:86 — implemented — air_field_apply (magnitude/count/field gates, near/far falloff, age divisor 0.03333330154418945, axis correction branches)

### hkvector4.cpp (b029_hkvector)
- G097:2 — implemented — check_floats_finite / check_vector3_finite (exponent bits == 0x7f800000 scan)
- G097:3 — partial — ground_check_sweep: shape-flag skip set, shape-type filter {9,7,11},
  forward do-while of up to 3 casts with z advance per try, reversed 3-cast pass when no hit.
  Remainder as named seam: start/end point construction from body transforms (raycast input build)
  is the caller's pre-processing seam.
- G097:4 — implemented — subtract_vectors (row transform seam result, source-vector selection with acquire seam called before/after, component subtract)
- G097:5 — HOLD — character step function: the trace depends on ~15 undefined layout fields
  (decoded node types, slot transforms, resource interface vtable) and 6 external functions;
  no core computation can be isolated without inventing the layout. Not faked.
- G097:6 — implemented — transform_point_by_inverse_matrix (delta, unpacklo/hi, movelh, shuffle 0xd4/0xe4 composition)
- G097:7 — implemented — transform_vector_by_rows (vy*row1 + vx*row0 + vz*row2 in trace order)
- G097:8 — implemented — transform_vector_by_matrix_floats (y-row + x-row, then z-row)

### hkpbvtreeagent.cpp (b029_bvtree)
- G167:2 — implemented — dispatch_to_listeners (listener notify loop, then self-destroy flag)
- G167:3 — implemented — notify_entries_with_value (object-gated value notify loop)
- G167:4 — implemented — process_collection_contacts (shape-for-key, filter gate, create/process/cleanup seams with null-agent sentinel)
- G167:5 — implemented — bv_tree_write_to_stream ("BvTreeAgt" header, flag-gated "AgentPtrs" array, "Agent" refs)
- G167:6 — implemented — bv_tree_linear_cast (per-key shape set + dispatcher seam, capacity-flag free rule)
- G167:7 — implemented — bv_tree_get_penetrations (filter gate, dispatcher index (typeA+13)*32 + child type, inverted free rule)
- G167:8 — implemented — bv_tree_linear_cast_thunk (5-argument forward)

### hkpcapsuletriangleagent.cpp (b029_capsule_triangle)
- G173:2 — implemented — dispatch_to_receivers (3-id do-while scan, 0xFFFF skip, self release(1))
- G173:3 — implemented — capsule_triangle_process_entry (profile seams, process seam, negative-distance collector gate)
- G173:4 — implemented — capsule_triangle_penetrations_entry (cache-build seam from vertices, then same gate with collector add)
- G173:5 — implemented — register_capsule_triangle_agent (4 function tokens, bytes 0x10=1 / 0x11=0)
- G173:6 — implemented — capsule_triangle_callback (temp state, swapped argument order)
- G173:7 — implemented — cpu_object_call (call data with bound/descriptor tokens, swapped order)
- G173:8 — implemented — capsule_triangle_get_penetrations (state with FLT_MAX first light parameter, swapped order)

### hkpmultisphereagent.cpp (b029_multisphere)
- G180:2 — implemented — multisphere_callback (temp state, swapped argument order)
- G180:3 — implemented — run_with_collector (collector-from-value seam, swapped order process seam)
- G180:4 — implemented — notify_all (listener loop, finish(1))
- G180:5 — partial — transform_entries_scan: reverse scan, point at base+offset+2 rotated by rows,
  translation recomposed, child call per entry. Remainder as named seam: the w additive constant
  and the collision/context assembly are passed in as seam values.
- G180:6 — implemented — process_spheres (remaining = count−1 down to 0, rotated center + body translation, radius = point w, key = remaining, early-out break)
- G180:7 — implemented — multisphere_collector_entry (collector-from-filter seam, swapped order)
- G180:8 — implemented — multisphere_get_penetrations_call (call data, swapped order)
