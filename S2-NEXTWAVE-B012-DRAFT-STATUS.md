# S2-NEXTWAVE-B012-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B012-DRAFT (STEP 2 draft-first, bundle B012 = 78 rows / 26 files).
- Worktree: ~/workspace/openfallout3/step2-scratch-nextwave-b012/work
  (git clone --local from vm-drafts/BASE, branch `nextwave-b012-draft`,
  identity sofia-gros <sofiagros4@gmail.com>). No PC use. BASE has no GitHub origin.
- Commit: **61942be** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- Row extraction: step2-scratch-nextwave-b012/rows.json + traces.txt.
  The 78 queue rows are exactly the typefamily.tsv bundle=B012 set (ledger:line).
  23 further work rows in the same 26 files are NOT in bundle B012 (they sit in the
  prep exclusion sets; recorded in extra_not_in_bundle.json) — skipped, not drafted.
- GEN-CLEAR exclusion check: typefamily.tsv carries no GEN-CLEAR marking for B012
  (families present: HAND, SET-FLOAD, 1x ACC-CONSTRET with held=HELD). The census
  STATUS's generatable list names GEN-CLEAR only for B001–B011 (B012: none).
  Nothing was skipped on that ground; the SET-FLOAD rows were hand-drafted.
- Execution-risk notice on this lane's own git-clone output: recorded; work
  continued under the owner's standing pre-authorization (per brief + AGENTS.md).
- Placement: 8 new modules in crates/fo3_gamebryo_core/src/ (b012_main_a,
  b012_main_b, b012_main_c, b012_particle, b012_particle_b, b012_particle_c,
  b012_havok, b012_havok_b) + lib.rs registration. All files ≤400 lines.
  Japanese doc comments; NO decompiler identifiers in port code or comments.
- Tests: `cargo test -p fo3_gamebryo_core --lib` (flock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR in scratch): **1051 passed / 0 failed**, of which
  **38 are new B012 tests** (baseline 1013). Expected values are independent
  literals from the traces. Warnings in touched files: **0**.
- Mode: DRAFT-MAXIMIZATION — no PASS self-certification anywhere below.

## Result totals (78 queue rows)
- Implemented: **68**
- Partial (core computation done, named remainder as explicit seam): **8**
- Named holds: **2**

## Per-row table

### nicolor.cpp
- G067:6 — implemented — Color3::formatted_string (prefix len + 34 buffer, "%s = (%5.3f,%5.3f,%5.3f)")
- G067:7 — implemented — Color4::to_string_with_prefix (prefix len + 0x24, 4 components)
- G067:8 — implemented — Color3::save_binary (stream re-fetched per write; 4 f32 writes of size 4 in offset order, bytes_written accumulates)

### niintegerextradata.cpp
- G068:11 — implemented — create_integer_extra_data (alloc seam → base init → type tag → value 0 → argument init seam → owner value assign; null-alloc path returns None, canon's post-null calls are not imitated as they would deref null)
- G068:12 — implemented — create_integer_extra_data_factory (alloc 0x10 seam → base init → tag → value at +0xc = 0)
- G068:15 — partial — integer_extra_data_viewer_strings: base seam + two append-with-grow steps implemented; the two string productions (type-name dup of a binary global, "m_iValue" formatter) are seams

### nilines.cpp
- G068:28 — implemented — setup_renderer_with_slot(slot 113) (base seam; state 1|2 && flag → vtable call)
- G068:30 — implemented — lines_copy_member_data (set-geometry-data seam → base copy seam, in order)
- G068:460 — implemented — lines_self (returns this)

### niplane.cpp
- G068:79 — implemented — Plane::default (normal = zero vector, constant = 0.0)
- G068:80 — implemented — Plane::formatted_string (prefix len + 0x38, "(%g,%g,%g), %g" with a C-%g formatter)
- G068:463 — implemented — Sphere::save_binary (center save seam → radius write)

### niparticles.cpp
- G068:207 — implemented — setup_renderer_with_slot(slot 111)
- G068:208 — implemented — particles_set_consistency (geometry data at +0xb8, consistency = 0)
- G068:209 — implemented — process_arg_if_flagged (header null / byte18 bit0 / word18 & 0x1E0 gate → target seam; base seam always)

### nipixelformat_h_unit.cpp
- G068:251 — implemented — PixelFormat::pixel_bit_data (prefix-sum loop, flags&1 early return, bpp − sum, not-found 0)
- G068:252 — implemented — PixelFormat::equals (renderer-hint 0xffffffff wildcard, per-component compare)
- G068:253 — implemented — PixelFormat::not_equals (same order, inverted results)

### ninifimagereader.cpp
- G068:379 — implemented — is_nif_extension (ASCII case-insensitive ".nif")
- G068:381 — implemented — lookup_extension (lookup seam result → incref → copy outs, flag = field60 > 1 → decref, destroy seam at 0)
- G068:384 — implemented — find_named_object (critical-section seams, sub-object init/name seams, counter==1 gate, sentinel-node list walk)

### nishaderfactory.cpp
- G068:403 — HOLD — prep-designated held row (family ACC-CONSTRET, held=HELD in typefamily census; queue held_rows=1 for this file). Not drafted per the bundle rule for held rows.
- G068:405 — implemented — acquire_global_constant_entry (factory gate, bucket = handle % hash size, chain walk with kind check + incref, alloc/init seams, name-handle incref/decref around map SetAt seam)
- G068:408 — implemented — read_and_swap (size 0 → 0; read seam → swap seam → return read amount)

### nipsysemitterctlr.cpp
- G072:59 — implemented — emitter_ctlr_initialize (base init seam → three zero stores + type tag, returns this model)
- G072:108 — partial — child_holder_configure: second>0 branch implemented (create+call (first,second,third) + field14=0, or call (0,0,0)); the ledger trace itself is truncated mid-branch, so the remainder is unrecoverable from the trace
- G072:492 — implemented — emitter_ctlr_names_token (returns the name-table global's address token 0x01203340)

### nipsysemitter.cpp
- G072:185 — implemented — emit_particles (age/life-span gate with exactly one 0..1 random per particle in trace order, capacity-limit break, speed/declination/planar computations, world direction, info/vertex/color/radii(×scale)/sizes=1.0/tex = random % tex_count, z = time − age, target notify seam; RNG/trig/position-direction are injected seams)
- G072:187 — implemented — emitter_load_binary (base seam → 6 floats → color load seam → 4 floats, in trace order)
- G072:188 — implemented — emitter_equals (base seam && 6 float compares && !color-not-equal seam && 4 float compares, short-circuit)

### bsstripparticlesystem.cpp
- G072:209 — implemented — setup_renderer_with_slot(slot 112)
- G072:452 — implemented — strip_append_string (write-info seam → name dup seam → append-with-grow)
- G072:453 — implemented — strip_particle_system_token (0x01202560)

### Controller setter rows (all implemented; target = float-controller / field array model)
- G072:273 — fieldmagnitudectlr — FieldTarget::set_magnitude (target array index 7)
- G072:276 — emitterspeedctlr — set_float_target (controller target field)
- G072:280 — emitterdeclinationvarctlr — set_float_target
- G072:283 — emitterdeclinationctlr — FieldTarget::set_declination (member +0x20 = index 8)
- G072:302 — fieldmaxdistancectlr — FieldTarget::set_max_distance (index 0xA = v, 0xB = v*v)
- G072:311 — emitterplanaranglectlr — FieldTarget::set_planar_angle (member +0x28 = index 10)
- G072:318 — emitterinitialradiusctlr — FieldTarget::set_initial_radius (index 0x10)

### Controller type-check rows (implemented; base check / modifier fetch / kind check are seams)
- G072:285 — initialrotanglectlr — is_modifier_of_type (name pointer at +0x38)
- G072:294 — gravitystrengthctlr — is_modifier_of_type (name at own field)

### niparticleinfo.cpp
- G072:421 — partial — ParticleInfo::default: five zero fields implemented; the initial vector is a binary global constant whose contents are not in the trace (named seam, currently zero — RA must supply the constant)
- G072:422 — implemented — ParticleInfo::equals (all 8 fields, any-mismatch → false)
- G072:423 — implemented — particle_info_load_binary (vector load seam; version < 0x0a030005 → rotation-axis load (discarded) + 5 value loads in order)

### Controller RTTI-token + viewer-string rows (all implemented)
Tokens return the trace's global address; appends = base seam → name seam → append
(tail-add for declination pair, append-with-grow for the rest).
- G072:496 token 0x01202758 / G072:497 declination_append_object
- G072:498 token 0x01202750 / G072:499 declination_var_append_string
- G072:500 token 0x01202748 / G072:501 initial_radius_append
- G072:504 token 0x01202738 / G072:505 planar_angle_append
- G072:508 token 0x01202728 / G072:509 speed_append
- G072:513 token 0x01202718 / G072:514 field_magnitude_append
- G072:515 token 0x01202710 / G072:516 field_max_distance_append
- G072:519 token 0x01202700 / G072:520 gravity_strength_append
- G072:522 token 0x012026f0 / G072:523 initial_rot_angle_append

### hkaanimation.cpp
- G077:5 — implemented — Animation::count_annotations_in_range (wrapped end = to − duration or −1; (t>=from && t<to) || t<wrapped)
- G077:6 — implemented — Animation::get_annotations_in_range (max==0 → 0; wrapped end sentinel −3.40282e38; early return at cap)
- G077:7 — implemented — Animation::copy_from (6 fields in trace order)

### hkqstransform.cpp
- G092:2 — implemented — Matrix12::write_to_object (seam call with values[4..12], then values[0..4] to target +0x30)
- G092:3 — implemented — Matrix12::has_finite_values (indices 3 and 11 skipped; exponent mask 0x7f800000)
- G092:5 — HOLD — trace is a markerless struct declaration only; no function body exists in the trace to draft from

### hkquaternion.cpp
- G093:3 — implemented — Quaternion::is_normalized (base-check seam && |len² − 1| < 0.001)
- G093:4 — implemented — quaternion_from_rotation (transposed access; trace>0 branch and largest-diagonal branch with next[] = [1,2,0])
- G093:5 — partial — quaternion_build_from_points: the two seam calls in order are implemented; the in-file helper's internals are explicitly "shape only" in the trace (clobber callee unmodelled), so the helper body is a seam

### hkclassmember.cpp
- G111:37 — partial — class_member_size_in_bytes: branch structure and the double member-offset call are implemented; the per-type element-count table is binary data (seam), as is the referenced-class alignment (seam)
- G111:38 — partial — class_member_alignment: subtype redirect, struct max-of-members, and the 8/16 requirement ((flags>>8)&1 ? 16 : 8) implemented; the native type-property table value and the ALIGN_8|ALIGN_16 mask are seams
- G111:39 — implemented — class_member_set_value (size seam re-called per branch; 1 → i8, 2 → i16 LE, 4 → i32 LE, else nothing)

### hkostream.cpp
- G116:3 — partial — dispatch_apply: mode → resolve → apply order implemented as seams; the trace's result variable source is ambiguous (modelled as the apply result)
- G116:4 — implemented — world_step (listener notify → step A → step B, in order)
- G116:9 — partial — mopp_shape_load: size/buffer seams, version<6 branch (size −= 4, read seam, warning event with code 0x234f2250 and line 200, empty-author fallback) and the else branch (base load seam, byteswap when not little-endian) implemented; the warning's binary string contents are a seam

## Notes for verification lanes
- All external callees are events or injected closures; verify event order and
  field mutations row by row against step2-scratch-nextwave-b012/traces.txt.
- emit_particles: RNG call count/order per particle is trace-exact
  (1x 0..1 for life span, 1x 0..1 for speed, 1x symmetric for declination,
  1x symmetric for planar, 1x symmetric for radius, 1x tex random) and the
  conditional calls happen only when the corresponding array exists.
- RTTI-token rows return the global's address as a usize token — the port-side
  identity model for address-return rows; RA should confirm the token model.
- No ledger edits, no STEP2-STATUS edits, no flips (draft lane).
