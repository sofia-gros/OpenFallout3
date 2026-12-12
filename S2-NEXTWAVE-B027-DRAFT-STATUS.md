# S2-NEXTWAVE-B027-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B027-DRAFT (STEP 2 draft-maximization, bundle B027 = 77 rows / 11 files, all src/gamebryo2.2/corelibs/nianimation/).
- Worktree: ~/workspace/openfallout3/vm-drafts/b027 (git clone --local from vm-drafts/BASE, branch `nextwave-b027-draft`, identity sofia-gros <sofiagros4@gmail.com>). No PC use. Local commit only, no push.
- Commit: **b9e093e** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- Row extraction: step2-scratch-nextwave-b027/{extract_rows.py, rows.json, traces.txt}. Bundle rows = typefamily.tsv bundle=B027 set (ledger:line), per B012 precedent: 77 rows, all family HAND, none held.
- GEN-CLEAR exclusion: typefamily.tsv has NO GEN-CLEAR rows for B027 → nothing excluded on that ground (GEN lane owns none of this bundle).
- 14 further work-verdict ledger rows exist in the same 11 files but are NOT in bundle B027 (prep exclusion sets; e.g. the G072 SaveBinary rows for niblendpoint3interpolator) — skipped, not drafted.
- Placement: 9 new modules in crates/fo3_gamebryo_core/src/ (b027_anim_common, b027_blend_float, b027_blend_bool_point3, b027_color_uv_data, b027_lookik_bspline, b027_floatkey, b027_quat_transform, b027_lookat, b027_point3_ctlr) + lib.rs registration. All files ≤400 lines (89–355). Japanese doc comments; NO decompiler identifiers in port code or comments.
- Tests: `cargo test -p fo3_gamebryo_core --lib` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch; RUSTUP_HOME/CARGO_HOME = workspace .rustup-vm/.cargo-vm): **1058 passed / 0 failed**, of which **45 are new B027 tests** (baseline 1013). Expected values are independent literals hand-computed from the traces. Warnings in touched files: **0** (remaining warnings are pre-existing in geometry.rs / bs_simple_array_dtors.rs / fo3_esm).
- Lock contention note: the shared flock was queued behind ~30 other nextwave lanes; each cargo run waited several minutes for the lock. No functional impact.
- Mode: DRAFT-MAXIMIZATION — no RA call, no PASS self-certification anywhere below.

## Result totals (77 queue rows)
- Implemented: **71**
- Partial (core computation landed, remainder as named seams): **6**
- Named holds: **0**

## Per-row table

### nicolordata.cpp (b027_color_uv_data::ColorKeyData)
- G060:133 — implemented — fill_derived_values (key array out → slot-state update seam with channel count 3 → array back)
- G060:135 — implemented — create_object (zero-initialised instance on alloc success)
- G060:136 — implemented — is_equal (base seam → count → type → key size → per-key compare dispatch by stride offset, short-circuit)
- G060:137 — implemented — set_color_keys (shared KeySet replace: old-type delete dispatch, stride table, empty-state reset)
- G060:138 — implemented — build_and_set_data (create seam → count>0 gate → build seam (channel 3) → set seam → result assign)
- G060:140 — implemented — load_from_stream (base seam → count → type read → per-type key load dispatch)
- G060:141 — implemented — append_viewer_strings (base seam → class name → "m_uiNumKeys" formatted)

### niblendfloatinterpolator.cpp (b027_blend_float)
- G060:161 — implemented — BlendFloatInterpolator::new (base args stored, value = invalid sentinel)
- G060:163 — implemented — create_object (alloc seam)
- G060:165 — implemented — create_clone (construct → copy-members seam → value overwritten last)
- G060:166 — implemented — update_accumulated_transform (flag bit0 time swap, sentinel-time reject, success/failure value handling)
- G060:167 — implemented — update_single_interpolator (weight-sum starts 1.0, failed items subtract weight, divide, invalid when none valid)
- G060:168 — implemented — update dispatch (count 1 → accumulated; >0 → normalize seam + single; last time always recorded)
- G060:171 — implemented — append_viewer_strings (base seam → class name → float value formatted)

### bslookiknote.cpp (b027_lookik_bspline)
- G060:207 — implemented — LookIkNote::is_equal (base seam && distance scale && state)
- G060:208 — implemented — LookIkNote::create_object (fields 0.0 / 2 / 0.0 / none)
- G060:209 — implemented — InterpNote::create_clone (copy seam → end + user data copied)
- G060:210 — implemented — LookIkKeyHandler::parse_key (full trace: prefix, space gate, 4-char float chunk, Start→mode 1 / Stop→mode 2)
- G060:211 — implemented — LookIkNote::load_binary (base read seam → two field save seams in order)
- G060:212 — implemented — LookIkNote::save_binary (base save seam → two field save seams in order)
- G060:213 — implemented — append_viewer_strings (base seam → numeric field → state-name switch 1/2/default)

### nibsplinepoint3interpolator.cpp (b027_lookik_bspline::BSplinePoint3Interpolator)
- G060:255 — implemented — channel_value (channel != 0 → 0xFFFF, else handle)
- G060:256 — implemented — set_point3_control_handle (channel 0 only)
- G060:257 — implemented — copy_unknown_fields (base copy seam → 4 extra fields + handle)
- G060:258 — implemented — new_with_handle (base construct seam → handle stored)
- G060:259 — implemented — sample_bspline (same-time cache, handle != 0xFFFF gate, normalised time sample seam, last value/time update)
- G060:260 — implemented — create_clone (handle starts invalid → base copy seam → fields + handle copied)
- G060:261 — implemented — create_object (handle = 0xFFFF)

### niblendpoint3interpolator.cpp (b027_blend_bool_point3::BlendPoint3Interpolator)
- G060:374 — implemented — new (default point + invalid flag)
- G060:376 — implemented — create_object (alloc seam)
- G060:377 — implemented — create_clone (construct with default point → copy seam → value + valid flag copied)
- G060:378 — implemented — update_accumulated_transform (same sentinel rules as float version)
- G060:379 — implemented — update_single_interpolator (zero start, weighted sum, failed items subtract weight, inverse-weight scale, invalid when none valid)
- G060:380 — implemented — update dispatch (count 1 → accumulated; >0 → normalize seam + blend; last time recorded)
- G060:383 — implemented — append_viewer_strings (base seam → class name → point formatted)

### niblendboolinterpolator.cpp (b027_blend_bool_point3::BlendBoolInterpolator)
- G060:393 — implemented — new (bool value byte = invalid sentinel; sentinel value itself is a named seam constant — trace names only the global byte, RA must confirm its value)
- G060:395 — implemented — create_object (alloc seam)
- G060:397 — implemented — create_clone (construct → copy seam → bool value copied last)
- G060:398 — implemented — update_single_path (flag bit0 time swap from last-time field, sentinel reject, failure sets output false + sentinel)
- G060:399 — implemented — update_accumulated (weighted true-count / total weight, < 0.5 → false, no modification → sentinel + false)
- G060:400 — implemented — update dispatch (count 1 → single path; >0 → normalize seam + accumulated; last time recorded)
- G060:403 — implemented — append_viewer_strings (base seam → class name → bool value formatted)

### nifloatkey.cpp (b027_floatkey)
- G061:37 — implemented — read_float_from_stream (4-byte read seam, position += read count)
- G061:61 — implemented — interpolate_key (count 1 / sentinel time → first value; last-index resume + backward reset; linear scan; typed interp dispatch seam; last-index writeback)
- G061:62 — implemented — get_value_at_time (empty → invalid sentinel; clamp to first/last key values; else interpolate)
- G061:63 — partial — register_float_key_ops: slot 0 fully traced and implemented (guard flag, null slots, function-name slots, key size 8, returns 1/0); remaining type slots are not in this row's trace — table models slot 0 only, extension is a named seam for the RA phase
- G061:64 — implemented — holder_load_float (base sink seam → 4-byte read)
- G061:65 — implemented — write_float_to_stream (base callback seam → 4-byte write, position += written)
- G061:66 — implemented — float_keys_equal (record-equal seam → two extra float fields)

### nilookatcontroller.cpp (b027_lookat)
- G061:348 — implemented — link_object (base link seam → loaded object assigned)
- G061:351 — partial — LookAtController::update: full math landed (world position via parent, distance² < 0.001 → identity, normalise, up-vector branch on at.z, orthogonalise, flip, axis column switch); the two up-vector globals and the parent-rotation final multiply are named seams (representative axes (0,1,0)/(0,0,1) used for the globals — RA must confirm the global vectors)
- G061:352 — implemented — lookup_and_link_item (manager lookup seams, held-ref resolution with fallback to the held ref itself)
- G061:353 — implemented — clone_controller_fields (construct → base copy seam → field copies → bit/field copy seams returned)
- G061:354 — implemented — create_morph_data (allocation token only, as traced)
- G061:355 — implemented — base_only_load (this row's trace is exactly the base load call)
- G061:356 — implemented — stream_write_fields (base seam → handler write of 2 bytes with counter accumulation → ref link write seam)

### nifloatsextradatapoint3controller.cpp (b027_point3_ctlr)
- G061:59 — partial — render_vertices_core: core landed (texture-set clamp, layout seam offsets, position/attribute/normal/color/UV copy loops in trace order, weight-sum validation with the exact warning format, ARGB packing); buffer allocation/lock/unlock and the layout computation itself are named seams (layout passed in as VertexLayout)
- G061:376 — implemented — build_and_dispatch_vec12 (3 consecutive values → point → sink construct on alloc success, else 0)
- G061:378 — implemented — create_clone (create init → copy seam → index copied; note the trace calls the copy even on the null path — not imitated, would deref null; recorded here)
- G061:379 — implemented — create_object (index -1, empty ID token, alloc-failure → None)
- G061:380 — implemented — destroy (member string freed unless sentinel → cleanup seam → flag bit0 frees memory)
- G061:381 — implemented — update_controller (master-time swap, time-gate early return, interpolator success → 3 values written back)
- G061:382 — implemented — load_binary (base seam → 3 floats read in order)

### niquattransform.cpp (b027_quat_transform)
- G062:35 — implemented — Quaternion::multiply (component formulas copied in trace assignment order; hand-verified in tests)
- G062:42 — implemented — Quaternion::set_zero (all four components 0)
- G062:44 — partial — QuatTransform::inverse: scale reciprocal / invalid propagation and translate path landed; quaternion conjugate and matrix conversion are named seams
- G062:45 — partial — compose_with_matrix: scale product (also used to scale translation), quaternion product + normalise seam, matrix-rotated translation landed; rotation-matrix production is a named seam
- G062:46 — implemented — compose_simple (scale product in traced operand order, product + normalise seam, plain translation addition, invalid propagation)
- G062:47 — implemented — save_binary (base seam → control point save seam → current value save seam)
- G062:49 — implemented — append_viewer_strings (class name → valid-only translate/rotate/scale in order)

### niuvdata.cpp (b027_color_uv_data::UvKeyData + common KeySet)
- G062:109 — implemented — destroy (4 key sets in order, per-set delete dispatch by its own request type, then base destroy seam)
- G062:111 — implemented — KeySet::replace_keys used as the first set's setter (delete old by old type, stride table, empty reset with type 0)
- G062:112 — implemented — second set's setter via replace_keys (this trace writes the set at the second slot offsets with its own size byte — same rule, applied to v_offset in tests)
- G062:113 — implemented — third set's setter via replace_keys (same rule)
- G062:114 — implemented — fourth set's setter via replace_keys (same rule)
- G062:115 — implemented — load_binary (base seam → per-set count/type/size-byte/create/fill/replace in U-off, V-off, U-tile, V-tile order)
- G062:116 — implemented — save_binary (base seam → per-set count write, stride write + typed save dispatch when count > 0)

## Notes for the verification phase
- BOOL_INVALID_SENTINEL (b027_blend_bool_point3) is a placeholder seam constant: the trace references the global byte without its value.
- LookAt up-vector globals are represented by (0,1,0) / (0,0,1) seam values; the final parent-rotation multiply is an injected seam.
- G061:378 (point3 controller clone): canon calls the member copy even when allocation failed (null deref path) — not imitated; treated as outside defined behaviour, same handling as prior lanes.
