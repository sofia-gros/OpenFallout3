# S2-NEXTWAVE-B028-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B028-DRAFT (STEP 2 draft-first, bundle B028 = 77 rows / 11 files).
- Worktree: ~/workspace/openfallout3/vm-drafts/b028 (git clone --local from vm-drafts/BASE, branch `nextwave-b028-draft`, identity sofia-gros <sofiagros4@gmail.com>). No PC use. Local commit only, no push.
- Commit: **93b41df** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- Extraction: step2-scratch-nextwave-b028/rows.json + traces.txt — the 77 queue rows are exactly the typefamily.tsv bundle=B028 set (verified set-equal). 4 further work rows in the same files are NOT in B028 (G067:206, G067:208, G068:284, G070:44; recorded in extra_not_in_bundle.json) — skipped, not drafted.
- GEN-CLEAR exclusion: typefamily.tsv has no GEN-CLEAR family in B028 (families: HAND, WRAP-2CALL, FWD-CALL1, DTOR-SCALARDEL-A HELD, ACC-CONSTRET HELD). Nothing excluded on that ground.
- Placement: 8 new modules in crates/fo3_gamebryo_core/src/ (b028_collision, b028_prop_a, b028_prop_b, b028_texture, b028_screen, b028_stream, b028_strips, b028_bomb) + lib.rs registration. All files ≤400 lines (max 385). Japanese doc comments; NO decompiler identifiers in port code or comments (grep-verified 0).
- Tests: `cargo test -p fo3_gamebryo_core --lib` (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch): **1055 passed / 0 failed**, of which **42 are new B028 tests** (baseline 1013). Expected values are independent literals from the traces (one test expectation was corrected during the run: the flag-value extra-read interval also covers version 0x0a000102, per the trace). Warnings in touched files: **0** (remaining warnings are pre-existing in geometry.rs / fo3_esm).
- Mode: DRAFT-MAXIMIZATION — no RA call, no PASS self-certification anywhere below.

## Result totals (77 queue rows)
- Implemented: **72**
- Partial (core computation done, named remainder as explicit seam): **2**
- Named holds: **3** (prep-designated held rows)

## Per-row table

### niunionbv_o2_noo1_nooy_variant.cpp (b028_collision)
- G063:45 — implemented — UnionBoundingVolume::equals_unsorted (type 4 gate, size gate, per-element differ → false)
- G063:46 — implemented — dispatch_pairs (i ascending, obj[i] receives (other[i], context))
- G063:54 — implemented — create_shader_object (new + set-value seam event)
- G063:55 — implemented — save_savable_array (base save, count serialize, non-null elements only)
- G063:57 — implemented — load_object_array (base, 4-byte count read, per-item create seam, pointer scan is observation-only, append always)
- G063:58 — implemented — UnionBoundingVolume::add_viewer_strings ("%s = UNION_BV", child prefixes " child %i", alloc lengths prefix+12 / 13)
- G063:216 — implemented — ShaderArrayOwner::default (array (2, 1), entry None)

### nicollisionobject.cpp (b028_collision)
- G067:203 — implemented — CollisionObject::add_viewer_strings (base → type name → extra seam)
- G067:205 — implemented — link_object (base link → scene object = loaded object)
- G067:207 — implemented — link_object_aux (base link → aux call with held field)
- G067:209 — implemented — set_scene_object (assign; peer collision != self → assign event)
- G067:210 — implemented — CollisionObject::new (same assign rule in ctor)
- G067:211 — implemented — write_debug_strings (two append-with-grow entries: type name, m_pkSceneObject)
- G067:212 — implemented — load_binary (base load → reset stream state)

### nicullingproperty.cpp (b028_prop_a)
- G067:87 — implemented — create_culling_singleton (alloc ok → global token, else 0)
- G067:88 — implemented — CullingPropertyState::default (0,0,0; array length/capacity 4, allocated/size 0, data 16 bytes)
- G067:89 — implemented — add_viewer_strings (base → type name → bCulled = flags&1)
- G067:90 — implemented — clone_property (flags & 0xfffe → clone seam → flags copied; alloc fail → None)
- G067:91 — implemented — create_property_free (flags word & 0xfffe; alloc fail → None)
- G067:92 — implemented — release_ref_global (decrement, destroy at 0, clear)
- G067:93 — implemented — load_binary (base → 2-byte flags read)

### nipersistentsrctexturerendererdata.cpp (b028_texture)
- G068:281 — implemented — allocate_mipmap (stride (b+3)&~3, total = faces*stride, len = total + levels*12 + 4, array offsets)
- G068:282 — implemented — free_pixel_data (only when allocated; null order offsets → heights → widths → pixels)
- G068:283 — implemented — link_palette (base link; decref old/delete at 0, assign, incref new)
- G068:285 — implemented — is_equal (kind, base, pixel format, palette, levels/stride, per-level w/h/offset, tail offset, size, faces, palette format, pixel memcmp)
- G068:288 — implemented — save_binary (tool-mode branch: palette size/count + palette bytes vs tail offset + data size + pixel bytes)
- G068:289 — implemented — append_viewer_strings (Width/Height/MipmapLevels/Faces/Total/Face sizes; platform switch 0/3/1/2 positional, default append "UNKNOWN!")
- G068:290 — implemented — load_texture_data (read order, version >= 0x14020006 pad branch, allocate + copies, pixel read, pristine copy when global set)

### niscreenelementsdata.cpp (b028_screen)
- G068:355 — implemented — is_equal (base, 7 quantity fields, polygon memcmp, indexer memcmp)
- G068:357 — implemented — add_polygon (guards → 0xffffffff, triangle 0 → vertices-2, polygon/vertex/index growth with (x/grow + 0.5) rounding, indexer slot scan, fan or offset-added list, dirty notify 1)
- G068:358 — implemented — set_rectangle (4 corners (L,T),(L,B),(R,B),(R,T) z=0, dirty 1, initialized = true)
- G068:359 — implemented — set_rectangle_bounds (texture/vertex-count/set-index guards, 4 UV corners, dirty 8)
- G068:360 — implemented — ScreenElementsData::new (clamps >0?:1, indexer 0xffff fill, normals = negated global point, texture-set low bit, index max/grow ×3)
- G068:361 — implemented — load_binary (field read order as trace)
- G068:362 — implemented — write_to_stream (same order)

### nistream.cpp (b028_stream)
- G069:3 — HOLD — prep-designated held row (family DTOR-SCALARDEL-A, held=HELD). Not drafted.
- G069:4 — HOLD — prep-designated held row (family DTOR-SCALARDEL-A, held=HELD). Not drafted.
- G069:16 — implemented — stream_get_texture (forwarding call)
- G069:54 — implemented — register_object_forward (forward with second argument 0)
- G069:452 — implemented — ThreadRegistry::register_thread (critical section, <16 gate, router init "bhkTaskletThread" flag 1, 0x5000 stack, thread id record, count++)
- G069:453 — implemented — register_thread_global (forward to global registry)
- G069:454 — partial — WorldCreationInfo::new: known assignments landed (b_29 = 0, b_a7 = 0, b_28 = 3); f_54, f_24, vec, b_d1, f_68 come from binary constants whose values are not in the trace — named seams left at 0

### nisingleshadermateriallibrary.cpp (b028_stream)
- G069:329 — implemented — first_shader (walk libraries while desc empty, position resets, return entry 0)
- G069:330 — implemented — ShaderIterator::next_shader (advance to current library, position++, desc count > position → entry, else next library with position 0)
- G069:331 — implemented — shader_name_by_index (base-index accumulation walk)
- G069:332 — implemented — total_materials (no factory → 0; sum of desc counts)
- G069:333 — implemented — destroy_global_material (destroy call with 1 when present, then clear)
- G069:334 — implemented — SingleShaderMaterialLibrary::initialize (add-string seam, base init seam, decref when token != empty token, c = d = 0)
- G069:336 — implemented — material_by_name (handle → find-or-create with 1)

### nitristripsdynamicdata.cpp (b028_strips)
- G069:340 — implemented — TriStripsDynamicData::new (11 base args, active vertices, active triangles)
- G069:342 — implemented — get_strips (strips = 1, lengths/tri refs, sum = field_52 + 2)
- G069:343 — implemented — is_equal_dynamic (base && both active counts)
- G069:345 — implemented — set_short_value (field_52 = v; field_44 != 0 → lengths[0] = v)
- G069:347 — implemented — load_binary (base → active vertices → active triangles)
- G069:348 — implemented — save_binary (base seam → two 2-byte writes, bytes_written accumulates)
- G069:349 — implemented — add_viewer_strings (base → type name → both active counts)

### nivertexcolorproperty.cpp (b028_prop_a)
- G070:11 — implemented — VertexColorProperty::create (flags word 0xec, byte_1a 0; alloc fail → None)
- G070:12 — implemented — is_equal (base && 0x30 bits && bit 8)
- G070:13 — implemented — build_source_string (buffer prefix+0x1a; SOURCE_IGNORE / SOURCE_EMISSIVE / SOURCE_AMB_DIFF / UNKNOWN!!!)
- G070:14 — implemented — build_lighting_string (buffer name+0x1a; LIGHTING_E / LIGHTING_E_A_D / UNKNOWN!!!)
- G070:15 — implemented — clone_or_self (field_0c != 0 → new node + copy seam + field_18 overwrite; else buffer-set seam → self)
- G070:16 — implemented — read_from_stream (version branches; SetBits (0x30 << 4), (0x08 << 3))
- G070:17 — implemented — append_viewer_strings (base → type name → Source Mode from (flags>>4)&3 → Lighting Mode from (flags>>3)&1)

### nizbufferproperty.cpp (b028_prop_b)
- G070:34 — implemented — flags_word_equivalent (bit0 xor, (word>>1) bit0 xor, low-byte diff & 0x3c == 0)
- G070:35 — implemented — flag_property_clone (cloned target present → new (0xf) + copy seam + flags copy; else buffer-set seam → self)
- G070:36 — implemented — read_flag_value (version branches; (v & 0xffc3) | (extra * 4))
- G070:37 — implemented — append_render_state_strings (base → type name → m_bZTest → m_bZWrite → Test Function name table)
- G070:38 — implemented — AlphaPropertyInit::initialize (6, 3, 2, 0, aux seam, token ×2, 0, 0, bytes 1/1/0/0, 0)
- G070:42 — HOLD — prep-designated held row (family ACC-CONSTRET, held=HELD). Not drafted.
- G070:43 — implemented — AlphaPropertyCtor::default (flag1 = 0, flag2 = 0, enabled = 1)

### nipsysbombmodifier.cpp (b028_bomb)
- G072:372 — implemented — clone_modifier (new + copy seam with arg → 7 fields copied in order)
- G072:373 — implemented — process_clone (base → map get self → map get bomb object; found → clone, else original)
- G072:374 — partial — update_particles: particle loop, time gate, decay gate, volume scales (linear / exp) and velocity accumulation landed; the symmetry switch case numbering is not in the trace (modelled 0 = spherical, 1 = radial, 2 = axial in trace block order) and the world-transform composition is an injected seam (target center / bomb axis inputs)
- G072:376 — implemented — load_binary (base → stream prepare → axis → decay → delta → decay type → symmetry type)
- G072:377 — implemented — save_binary (base → link ID → fog tint → coefficients A, B, C, D)
- G072:378 — implemented — append_to_strings (base → type name → Bomb Object name-or-"None" → Bomb Axis → Decay → DeltaV → Decay Type → Symmetry Type; type names are seams)
- G072:479 — implemented — duplicate record of the G072:378 body (unbound re-key); same append_to_strings implementation covers it

## Notes for verification lanes
- All external callees are events or injected inputs; verify event order and field mutations row by row against step2-scratch-nextwave-b028/traces.txt.
- add_polygon texture-growth copy uses the trace's own indexing (set stride = current vertices_used) — flagged for RA to confirm against the canon body.
- G072:479 and G072:378 are the same body recorded twice; one implementation covers both rows.
- No ledger edits, no STEP2-STATUS edits, no flips (draft lane).
