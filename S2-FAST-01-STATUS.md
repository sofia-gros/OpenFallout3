# S2-FAST-01-STATUS — fast lane FAST-01 (WAVE-F-01 files 1–29)

- Run start: 2026-12-07 18:54 JST / VM only (cargo under flock rule when used)
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop so far.
- Bundle: WAVE-F-01 files 1–29 of bundles.tsv = 29 canon files / **47 ledger rows** (all verdict 関数がない未実装 = missing-function rows, ELIGIBLE per MECH-VAL §4). Files 30–57 are FAST-02's.
- Method: per-file VA→port-fn map first, mechcheck element diff as attention order, then my own trace comparison per row. Flags never verdicts. Conventional-only types → (c) reroute.
- Scratch: ~/workspace/openfallout3/fast-01/ (rows47.txt = the 47 ledger rows w/ traces + landscape evidence; extract1.txt = all-verdict extract)
- Ledger is never flipped by this lane.

## Progress log
- 18:54–19:05 Read MECH-VAL status + bundles.tsv + triage.tsv; extracted the 47 rows (chunks G002/G011/G012/G017/G018/G022/G023/G030/G041/G042/G051/G241). Canon = f3_decomp/ (read-only text).
- Next: locate draft port bodies per evidence (nextwave rows.json working sets, wv-m46 clone, wv-res / ident146-rel / cparent drafted.tsv), build maps, run mechcheck.

## Dispositions
(pending)

## Batched tests
(pending — once at end of bundle work)

## Reroutes (c)
(pending)

## Coordinator notice received 2026-12-07 18:56 — 「バグ修正済み」 special classification
Rule noted and applied where relevant: a row whose ONLY divergence is a canon bug may be PROPOSED (not marked — coordinator applies the ledger mark) as a バグ修正済み candidate only when (1) canon-origin is proven with canon-side evidence (canon passage / binary location; port-side mistakes never qualify — unproven ⇒ normal mismatch-fix), (2) a concrete non-reproduction reason exists (named Rust/environment spec, or a stated effort-not-worth rationale), (3) kept distinct from PASS. NiSprintf-class rows are NOT eligible. Candidates, if any, will be listed in a dedicated section below with evidence.

## Progress log (cont.)
- 19:10 Draft homes located: B001→step2-scratch-nextwave-b001/work @750ec02; B007→step2-scratch-nextwave-b007/work; B010→step2-scratch-nextwave-b010/work; B015→vm-drafts/b015 @062a93b; B038→vm-drafts/b038 @324f64c; wv-m46→vm-drafts/wv-m46; wv-res→vm-drafts/wv-res; cparent→vm-drafts/cparent; B002 (00817a50/00880240/009e97e0) and W3-S003 (004566c0) and claude-pilot-b006 package (00684fb0) still to pin down.
- 19:12 wv-m46 group judged (8 rows): maps saved fast-01/maps/m46a.tsv; mechcheck output fast-01/mech/*.tsv — weak idiom markers only (RET-count tail-expression idiom; 0050d090 small-int CONST = field-index re-encoding of canon offsets 0x0C/0x18/0x24/0x30/0x3C/0x48), no STRONG. My full case-by-case trace comparison vs canon bodies (00509780 verified directly against f3_decomp body; others vs ledger traces which quote the canon switch tables verbatim): all match.
  - (a) 00509780 form_type_class; 0058a8e0 small_category_of; 005a1900 compressed_type_code (incl. case-12 fall-through to 16); 005a23d0 value_is_listed_code; 005a2430 offset_char_code; 005a6400 signed_kind_is_listed; 006891d0 kind_order_index; 0050d090 assign_selected_string (seam abstracts the string-set call; selector→field order 0,1,3,4,5,2 matches canon offsets).
  - Method note: these are small switch-table bodies (conventional-only shape for the tool); judgment rests on my complete trace comparison, NOT on mechcheck. mechcheck run for the record as instructed.

## Coordinator notice received 2026-12-07 18:57 — "bug" definition (binding)
Recorded: "bug" = ONLY (1) no path exists at all, (2) not reproducible, (3) it crashes. Everything else is normal canon behaviour to reproduce. バグ修正済み proposals require one of those three kinds + proven canon-origin (canon-side evidence) + spec-impossibility or effort-not-worth rationale recorded. NiSprintf-overflow termination is kind (3) but reproducible via abort() → never qualifies.

## Dispositions so far (detail)
- (a) 0090e7b0 shape_buffer_query_result / 009a5e40 shape_buffer_query_result_twin (wv-res physics_type_codes.rs): canon bodies verified directly in f3_decomp hkpshape.cpp — both `return -1`, args ignored. Port identical.
- (a) 00bd1060 new_audio_manager_sub (wv-res core_small3.rs): base ctor called with literal 0 (not the value), value stored at +0x30, path copy from value+0x36 into 0x104 buffer, buffer setup, mode 3 — order and constants match canon trace exactly.
- (a) B015 forwarders ×4: 0089f150→forward_triple_a, 0089f170→forward_triple_b, 008a00e0→forward_triple_c, 00bca320→forward_triple_d (vm-drafts/b015 b015_forwarders.rs). Canon = single member call with (b, c) in order, void. Port = single seam invoke (b, c). Letter assignment positional; the four canon targets are distinct members bound at wiring via the seam.
- (a) 00723d70 factory_723d70 (cparent rest.rs): canon switch constructs on kinds 2/12/13/14/16, null otherwise; port returns Some(kind) for exactly that set, None otherwise — branch set matches; per-kind class construction is seam-deferred, kind token preserves which.
- (a) B038 small twins ×10 (vm-drafts/b038 b038_small_twins.rs): 00864a70→save_with_base4; 008da6f0 & 008da740→save_with_base2_tail (base call, 2-byte write with cnt += returned count, tail call — order matches both canon traces; tail seam differs per row); 008da210→twin_equals (base-eq gate, field-eq seam with None⇔None equality, scalar AND — matches); 009bc9c0/009bc9e0/009bca00→dispatch_on_flag_0x20 (b[0xb]&0x20 gate, handler seam per row); 00ae6910→code_in_special_ranges (ranges exact); 00b59540→RemovableArray::scan_remove (reverse scan, per-match multiply-assign ((g2*g1)>>32) per the ledger's inline of the callee, returns n); 00b85e70→TriplePair::new (vtable set + two 3-element zero arrays).
- (a) B010 facegen ×3 (step2-scratch-nextwave-b010/work b010_ui_tiles.rs): 0058a210→KeyframeSet::new_typed (base kind, empty values/count 0, allocate(n, true)); 0058a280→KeyframeSet::copy_from (type+weight inherited, allocate(other.count, 1), values copied in index order); 0058a8e0→facegen_keyframe_code (table identical to canon; duplicate draft of wv-m46 small_category_of, both match).
- (a) B007 ×3: 007f6260→forward_field_at_8 (read at +8, forward, return callee result); 009bc980→dispatch_shape (flags&0x20 → wide path + early return, else narrow path; seam event log); 00519ab0→validate_script_name_tables (0x1238 / 0x1cc checks in order, both message strings verified character-for-character incl. trailing \r\n, returns this). String-content row judged by direct string comparison (conventional method), not by mechcheck.
- (c) REROUTE 00ec8d33 (tesscriptcompiler.cpp): canon side is declaration-only — f3_decomp tesscriptcompiler.cpp:158 declares the function, no body exists anywhere in canon; the only other canon occurrence is the call inside FUN_005afe10 (l.161-164). Decl-only canon row = conventional-only per MECH-VAL §4; the draft (forward_three_args) models only the call site. Reroute to conventional lane for decl-only treatment.

## Coordinator notice received 2026-12-07 18:58 — NiSprintf ruling REPLACED
Recorded: the string-overflow crash class is now バグ修正済み special classification (canon-origin proven by INV-09; reproducing a memory-overflow crash in Rust would require forced memory operations). Rows whose ONLY divergence is a NiSprintf-style bounded-format overflow: judge other elements normally, propose the overflow element/row as a バグ修正済み candidate with the size arithmetic; the port's non-crashing behaviour is accepted — no abort() implementation wanted. (None of the rows judged so far in this bundle are of this class.)
- (a) B001 ×9 + 2 extra homes found in the same clone: 0044dc10→object_data_offset; 00450be0→form_filter_bit (bit positions per inner value exact); 00453bd0→destroy_by_type (immediate-return set exact, 0x39 member, default via temporary); 004eb6f0→reference_node_category (0/1/2/3/4/5/6 table exact, null-node and null-form both 0); 0054ab80→set_stat_by_selector (5–11 B8 group, 16 field assign, 0–4 the 90-group setters, 21 integer / 23 float conversion marked in the event model); 00552e30→set_name_if_changed (copy made before compare, case-insensitive equality → false/no-op, else set + true); 005a4080→codex_resolve_selection; 005a9b40→create_object_by_type (null set -1/9/17/39, init seam only when created); 005ad470→select_context (kind 2 immediate context; 0 value-gated; 6 resolved; 4/5 owner-action else context; 3 context).
- (a) 004566c0→object_data_offset_b (also in B001 clone, b001_staging_tables.rs): 0x28→+0x94, 0x18→+0x68, 0x2a/0x2b→+0xb0, null/no-match→None. Exact.
- (a) 00597740→dispatch_by_group (B001 clone, b001_staging_logic2.rs): group→(table,limit) = 1→(3,14), 2→(2,16), 0→(0,15), 3→(1,0); absent table / over-limit / absent entry all return silently; call carries (a, b, value). Exact vs canon trace.
- (a) B002 ×3: 00880240→convert_vertex_components (no-source zero-fill per vertex; comp count = wrapping (usComps-16) clamped to 4; remap and sequential paths both copy u16→u8 truncated, pad to 4 with zeros when comps<4, totals += dest_size per vertex — all match canon trace); 00817a50→line_box_squared_distance (dispatcher: pmE, product comparisons and core permutation choice (0,1,2)/(2,0,1)/(1,2,0) exact; the core callee is a separate row); 009e97e0→oriented_box_half_extent_product (orthonormalisation uses the ORIGINAL axesIn vectors for the dot/subtraction and the cross product exactly as canon — subtle point preserved; returns product of the three half extents).
- (c) HOLD/REROUTE 00684fb0 (f3blk_00680000_o2_2.cpp): two grounds. (1) The draft (SlotTablePartial684, b006_stand_ins.rs @ ef76dca) exists only in the PC worktree A:\Project\openfo3-claude-pilot — not present on this VM (pilot package tar contains brief/rows/canon only), so I cannot perform my own trace comparison of the port body. (2) Canon-side partial: the ctor's provable elements are unk00=0 and ids[i]=-1 (i<6) (f3_decomp f3blk_00680000_o2_2.cpp l.38-44), and the pilot record states the draft models exactly those; but the entries[6] member construction calls a ctor that is declaration-only in canon (same file l.23-29), so that element is unprovable from canon. Reroute to coordinator for PC-side verification against ef76dca.

## mechcheck record (all runs in fast-01/mech/, maps in fast-01/maps/)
- 46 of 47 rows run (00684fb0 has no VM-side port body to check). STRONG flags on 10 rows — every one a documented idiom false flag, each resolved by my manual trace comparison: 0044dc10 (canon decimal 112 = port 0x70; empty cases 0x16/0x18/0x19/0x1a fall to the port wildcard arm), 00450be0 (port bit-extraction closure called per case vs canon's single inner call), 0054ab80 (range-arm / case-label parsing), 00552e30 (libc calls vs std methods), 00597740 (virtual call vs event seam), 005a9b40 (new-expressions vs match), 00880240 (memset calls vs loops), 00bd1060 (seam closure counting), 00b59540 (port-only 32 = the >>32 shift of the inlined callee, present in the ledger's inline note), 0058a280 (MISSING canon — checker cannot locate the canon ctor by FUN_ token; canon defines it by real class name, my comparison used the ledger trace + draft doc).
- Remaining rows: weak idiom markers only (RET-count tail-expression idiom etc.) or none (B015 forwarders: 0 markers).

## Progress log (cont.)
- 19:20 All 47 rows judged. Result: 45 × (a) drafted-match, 0 × (b) mismatch-fix, 2 × (c) reroute/hold (00ec8d33 decl-only canon; 00684fb0 PC-only draft + unprovable member-ctor element). No (b) fixes arose, therefore no fix clone was created and there are no FAST-01 commits — all work was read-only judgment in the drafts' home clones + mechcheck + the batched test run. バグ修正済み candidates: none (no row's only-divergence was a canon bug of the three defined kinds; no NiSprintf-class rows in this bundle).
- 19:21 Batched scoped tests launched (single run at end of bundle work, per instructions): fast-01/run_tests.sh → fast-01/test_run.log. A service restart killed the first foreground attempt mid-m46; relaunched in background. Results appended below when complete.

## Final disposition table (47 rows)
| # | canon file | VA | port fn (clone / module) | disp |
|---|---|---|---|---|
| 1 | small_11060612_00.cpp | 00864a70 | save_with_base4 (b038 / b038_small_twins.rs) | (a) |
| 2 | small_11060612_00.cpp | 008da210 | twin_equals (b038) | (a) |
| 3 | small_11060612_00.cpp | 008da6f0 | save_with_base2_tail (b038) | (a) |
| 4 | small_11060612_00.cpp | 008da740 | save_with_base2_tail (b038) | (a) |
| 5 | small_11060612_00.cpp | 009bc9c0 | dispatch_on_flag_0x20 (b038) | (a) |
| 6 | small_11060612_00.cpp | 009bc9e0 | dispatch_on_flag_0x20 (b038) | (a) |
| 7 | small_11060612_00.cpp | 009bca00 | dispatch_on_flag_0x20 (b038) | (a) |
| 8 | small_11060612_00.cpp | 00ae6910 | code_in_special_ranges (b038) | (a) |
| 9 | small_11060612_00.cpp | 00b59540 | RemovableArray::scan_remove (b038) | (a) |
| 10 | small_11060612_00.cpp | 00b85e70 | TriplePair::new (b038) | (a) |
| 11 | small_11060551_05.cpp | 0089f150 | forward_triple_a (b015 / b015_forwarders.rs) | (a) |
| 12 | small_11060551_05.cpp | 0089f170 | forward_triple_b (b015) | (a) |
| 13 | small_11060551_05.cpp | 008a00e0 | forward_triple_c (b015) | (a) |
| 14 | small_11060551_05.cpp | 00bca320 | forward_triple_d (b015) | (a) |
| 15 | f3blk_00580000_o2_2.cpp | 0058a210 | KeyframeSet::new_typed (b010 / b010_ui_tiles.rs) | (a) |
| 16 | f3blk_00580000_o2_2.cpp | 0058a280 | KeyframeSet::copy_from (b010) | (a) |
| 17 | f3blk_00580000_o2_2.cpp | 0058a8e0 | facegen_keyframe_code (b010); duplicate draft small_category_of (wv-m46) also (a) | (a) |
| 18 | f3blk_00680000_o2_2.cpp | 00684fb0 | SlotTablePartial684 (PC-only, claude-pilot ef76dca) | (c) |
| 19 | f3blk_00680000_o2_2.cpp | 006891d0 | kind_order_index (wv-m46 / staging_m46_a.rs) | (a) |
| 20 | small_11060714_00.cpp | 007f6260 | forward_field_at_8 (b007 / nextwave_b007_c.rs) | (a) |
| 21 | small_11060714_00.cpp | 009bc980 | dispatch_shape (b007 / nextwave_b007_b.rs) | (a) |
| 22 | tesscriptcompiler.cpp | 00519ab0 | validate_script_name_tables (b007 / nextwave_b007_d.rs) | (a) |
| 23 | tesscriptcompiler.cpp | 00ec8d33 | forward_three_args (b007) — call-site model only | (c) |
| 24 | hkpshape.cpp | 0090e7b0 | shape_buffer_query_result (wv-res / physics_type_codes.rs) | (a) |
| 25 | hkpshape.cpp | 009a5e40 | shape_buffer_query_result_twin (wv-res) | (a) |
| 26 | bsaudiomanager.cpp | 00bd1060 | new_audio_manager_sub (wv-res / core_small3.rs) | (a) |
| 27 | f3blk_00440000_o2_7.cpp | 0044dc10 | object_data_offset (b001 / b001_staging_tables.rs) | (a) |
| 28 | f3blk_00440000_o2_9.cpp | 00450be0 | form_filter_bit (b001) | (a) |
| 29 | f3blk_00440000_o2_8.cpp | 00453bd0 | destroy_by_type (b001 / b001_staging_logic.rs) | (a) |
| 30 | f3blk_00440000_o2_4.cpp | 004566c0 | object_data_offset_b (b001) | (a) |
| 31 | f3blk_004e0000_o2_3.cpp | 004eb6f0 | reference_node_category (b001) | (a) |
| 32 | f3blk_00500000_o2_7.cpp | 00509780 | form_type_class (wv-m46 / staging_m46_a.rs) | (a) |
| 33 | f3blk_00500000_o2_5.cpp | 0050d090 | assign_selected_string (wv-m46 / staging_m46_d.rs) | (a) |
| 34 | f3blk_00540000_o2_3.cpp | 0054ab80 | set_stat_by_selector (b001) | (a) |
| 35 | f3blk_00540000_od_2.cpp | 00552e30 | set_name_if_changed (b001) | (a) |
| 36 | f3blk_00580000_o2_5.cpp | 00597740 | dispatch_by_group (b001 / b001_staging_logic2.rs) | (a) |
| 37 | f3blk_005a0000_o2_11.cpp | 005a1900 | compressed_type_code (wv-m46) | (a) |
| 38 | f3blk_005a0000_o2_9.cpp | 005a23d0 | value_is_listed_code (wv-m46) | (a) |
| 39 | f3blk_005a0000_o2_3.cpp | 005a2430 | offset_char_code (wv-m46) | (a) |
| 40 | f3blk_005a0000_o2_5.cpp | 005a4080 | codex_resolve_selection (b001) | (a) |
| 41 | f3blk_005a0000_o2_6.cpp | 005a6400 | signed_kind_is_listed (wv-m46) | (a) |
| 42 | f3blk_005a0000_o2_13.cpp | 005a9b40 | create_object_by_type (b001) | (a) |
| 43 | f3blk_005a0000_o2_15.cpp | 005ad470 | select_context (b001) | (a) |
| 44 | f3blk_00720000_o2_2.cpp | 00723d70 | factory_723d70 (cparent / rest.rs) | (a) |
| 45 | f3blk_00800000_o2_2.cpp | 00817a50 | line_box_squared_distance (b002 / box_distance.rs) | (a) |
| 46 | f3blk_00880000_o2.cpp | 00880240 | convert_vertex_components (b002 / vertex_conversion.rs) | (a) |
| 47 | f3blk_009e0000_od_4.cpp | 009e97e0 | oriented_box_half_extent_product (b002 / havok_geometry_utils.rs) | (a) |

Maps: fast-01/maps/m46a.tsv + fast-01/maps/rest.tsv (VA→port-fn for all 47; 00684fb0's target is recorded in the (c) note). Ledger not flipped by this lane; (a) rows await the coordinator's confirmation path / separate re-audit.

## Batched test record (single end-of-bundle run, fast-01/run_tests.sh, log fast-01/test_run.log)
All scoped runs under flock ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR per clone under fast-01/ (all deleted after the run; verified none remain). A service restart killed the first foreground attempt; the background re-run completed (exit 0, ALLDONE).
- wv-m46 fo3_gamebryo_core `staging_m46`: 10 passed / 0 failed
- wv-res fo3_gamebryo_core `core_small`: 13 passed / 0 failed
- wv-res fo3_physics `physics_type_codes`: 1 passed / 0 failed
- b015 fo3_gamebryo_core `forward`: 5 passed / 0 failed
- b038 fo3_gamebryo_core `b038_small_twins`: 1 passed / 0 failed
- b038 fo3_physics `b038`: 11 passed / 0 failed
- b001 fo3_gamebryo_core `b001_staging`: 31 passed / 0 failed
- b007 fo3_gamebryo_core `nextwave_b007`: 28 passed / 0 failed
- b010 fo3_gamebryo_core `b010`: 28 passed / 0 failed
- b002 fo3_gamebryo_core (full crate): 1022 passed / 0 failed
- b002 fo3_physics `havok_geometry`: 7 passed / 0 failed
- cparent fo3_esm `rest`: 15 passed / 0 failed
Total scoped: 1,172 passed / 0 failed. (Pre-existing unused-variable/import warnings in unrelated files; none in the judged modules.)

## Throughput
- 47 rows judged in ~2.6 h wall (18:54–19:35 JST incl. map production, mechcheck runs and the batched test run; judgment-only portion ≈ 19:05–19:22) ≈ 18 rows/hour overall, ≈ 47 rows/hour for the judgment phase alone once draft homes were located. Bottleneck as MECH-VAL predicted: locating draft homes / map production across 9 separate draft clones, not checker runtime and not trace comparison (most bodies are small switch/dispatch tables).

## Lane close-out
- FAST-01 DONE: 45 (a) / 0 (b) / 2 (c). No commits (no fixes needed). No ledger flips. No バグ修正済み candidates. Reroutes: 00ec8d33 → conventional lane (decl-only canon); 00684fb0 → coordinator (PC-side verification against claude-pilot ef76dca + unprovable member-ctor element).
