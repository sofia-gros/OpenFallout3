# S2-VV-07 STATUS — verification of src/f3staging/f3blk_00840000_o2.cpp (ledger-G022)

Lane: VV-07 (fresh verification lane). Clone: ~/workspace/openfallout3/vm-drafts/vv-07
(local clone of vm-drafts/b055 @ e6a089b, branch nextwave-b055-draft; origin re-pointed to GitHub URL, git identity sofia-gros <sofiagros4@gmail.com>, never push).
For the WV-M46 drafts, staging_m46_c.rs / staging_m46_d.rs were copied into this clone from vm-drafts/wv-m46 @ b8e073f and registered in fo3_gamebryo_core/src/lib.rs (verification-clone only change).

Scope: 19 queue rows (関数がない未実装): 008404a0, 00840c40, 00840c70, 008448e0, 00845700, 00845ee0, 00845fe0, 00848ed0, 0084a740, 0084be60, 0084d0b0, 008516a0, 00851a60, 00851a70, 008534e0, 008557a0, 008557c0, 0085bd20, 0085e250.
Out of scope (left as-is): 3 合格 rows (00846060, 008553d0, 0085bd60), 11 現代化層 rows.

## Evidence chain (found)
- Census (step2-verify-coord/file_landscape.json) for this file: target 19, all "drafted"; evidences = step2-scratch-nextwave-b055/rows.json + step2-scratch-wv-m46/drafted.tsv (staging_m46_c.rs / staging_m46_d.rs) + step2-scratch-wv-m46/landed.tsv.
- B055 lane (S2-NEXTWAVE-B055-DRAFT-STATUS.md, clone vm-drafts/b055 @ e6a089b): drafted 18 of the 19 rows in crates/fo3_gamebryo_core/src/b055_staging_b.rs (G022 lines 351-355, 357, 359, 361, 363-365, 367-369, 373, 374, 378, 383). Its own per-row labels: 実装 6 / 部分 12.
- WV-M46 lane (step2-scratch-wv-m46/drafted.tsv): 00845ee0→staging_m46_d.rs `compared_buffer_equals`; also substantive drafts for 00848ed0 / 00851a60 / 00851a70 / 008557a0 in staging_m46_c.rs (duplicates of B055's partial claims for those rows; verified against the M46 code, which is the real code).
- 008557c0 also appears in step2-scratch-wv-m46/landed.tsv via S2-RA-F4-M5B-STATUS.md.

## Per-row element verdicts (element-v1, canon trace vs draft code)

### (a) Matched as drafted — flip-ready (6)
- 008448e0 — draft `convert_pixels_bgr` (b055_staging_b.rs). Canon: IF green==0xFF00 → IF red==0xFF0000 {IF height<=0 RET; y-loop × x-loop: dst[0]=src[2],dst[1]=src[1],dst[2]=src[0], src+=3} ELIF red==0xFF {memcpy w*h*3} else nothing. Draft: identical mask order, height==0 early return, per-pixel [2],[1],[0] writes with s+=3/d+=3, width==0 inner loop runs 0 times (canon width>0 guard equivalent), red==0xFF branch copies width*height*3 bytes. MATCH.
- 00845ee0 — draft `compared_buffer_equals` (staging_m46_d.rs, WV-M46). Canon: IF(!base_eq(other)) false; IF(count!=other.count) false; IF(memcmp(data,other.data,count*2)) false; true. Draft: precheck seam bool first, count compare, u16 slice compare over count elements (=count*2 bytes), same order/short-circuit. MATCH.
- 00851a60 — draft `run_then_forward` (staging_m46_c.rs, WV-M46). Canon: CALL FUN_00851980(); CALL FUN_0083f630(arg). Draft: pre(); forward(arg). MATCH (callee identity is the closure seam).
- 00851a70 — same draft. Canon: CALL FUN_00851980(); CALL FUN_0083f670(arg). MATCH.
- 008557a0 — draft `new_value_zero_record` (staging_m46_c.rs, WV-M46). Canon ctor: value=0 (base has no field stores). Draft returns 0. MATCH.
- 0085bd20 — draft `registry_remove` (b055_staging_b.rs). Canon: n=count; for i<n: IF(arr[i]==p){ n-=1; count=n; arr[i]=arr[n]; RET } (the (int)i>=0 guard is vacuous). Draft: same scan order, same swap-with-last + truncate, returns found flag (return value is an addition; registry state trace identical). MATCH.

### (b) Differed — fixed by VV-07 from canon trace only (13) — awaiting independent re-audit
- 008404a0 — draft `alloc50_init`: had size 0x50, count/items/other=0, None↔RET 0; MISSING canon elements CALL base ctor (008557a0) and ASN vtable=&DAT_00e231b4. Fixed: Alloc50Init gains base_ctor_called / vtable_assigned recorded in canon order.
- 00840c40 — draft was only the `GlobalCounterOp::Increment` enum variant (no function). Canon: ASN vtable=base; ASN refCount=0; CALL InterlockedIncrement(global); ASN vtable=derived; CALL member ctor; RET this. Fixed: new `construct_refcounted_record` returning all six elements in order.
- 00840c70 — draft `cleanup_record`: had saved-pointer presence, cleared flag, counter Decrement; MISSING ASN vtable=derived (first), the free call itself, CALL member teardown, ASN vtable=base. Fixed: CleanupRecord gains vtable_derived_set / saved_pointer_freed / member_torn_down / vtable_base_set.
- 00845700 — draft `OWNER_CLEANUP_STEPS` (4 step names) matched canon elements 2-5 (drain+destroy loop, list release, member release, base cleanup) but MISSED element 1 ASN table=&DAT_00e232cc. Fixed: "set_derived_table" prepended.
- 00845fe0 — NO draft code exists (B055 status claimed 部分・シーム only). Canon: ASN table; IF(list) free(list); owned=shared; IF(owned){ owned teardown; heap-free(owned) }; heap-free(tail); CALL base cleanup (008557c0). Fixed: new `owner_release_record(had_list, had_owned)` recording all elements in order.
- 00848ed0 — draft `forward_part_field` (staging_m46_c.rs, WV-M46): first(field_value); second() — canon's second call receives p itself (CALL FUN_0082d9f0(p)); the draft passed nothing. Fixed: second delegate now receives the part token.
- 0084a740 — NO draft code exists. Canon: ASN *(int*)this=&vtable; CALL base dtor FUN_00825830(). Fixed: new `dtor_swap_record` recording both elements in order.
- 0084be60 — NO draft code exists. Canon: RET new D84be60() (alloc + base ctor + w58=0, w5a=0). Fixed: new `new_two_word_init` returning both zeroed words with alloc/base-ctor recorded.
- 0084d0b0 — draft `skin_partitions_equal`: scalar check order and all compares matched EXCEPT vertex_map and strip_lengths were compared as whole Vecs while canon memcmp compares only vertices1C (resp. strips22) elements. Fixed: both sliced to the canon lengths. (CompareBones stays the documented seam bool, same pattern as 00845ee0's precheck.)
- 008516a0 — draft `assign4`: peer stores were returned as [f32;4] via `as` numeric conversion of the int values (wrong stored values) and store order a,b,c,d instead of canon a,d,b,c. Canon: own c8=a,cc=b,d0=c,d4=d; peer a0=a, ac=d, a4=b, a8=c. Fixed: peer kept as ([i32;3], f32) with stores performed in canon order.
- 008534e0 — draft `child_removal_record`: (i) block_removed was set = block_present, but canon clears blocks[index]=0 unconditionally inside the branch (only the used-count decrement is conditional on p); (ii) last-child invalidation compared against children_len, canon compares m_iLastChildB0 >= m_countA6 (count_primary). Fixed both. (Child fetch + refcount transfer remain the record's declared seams, as in the B055 scoping.)
- 008557c0 — NO draft code exists. Canon: ASN table=DAT_00e24c1c; CALL FUN_00831f90(). Fixed: new `cleanup_object_record` recording both elements in order.
- 0085e250 — draft `alloc54_init`: had size 0x54, words at +0x50/+0x52 = 0, None↔RET 0; MISSING CALL ctor (00840400) and ASN esi_val[0]=&vtable. Fixed: Alloc54Init gains base_ctor_called / vtable_assigned.

### (c) Named holds
- None. Every differing row was decidable from the canon trace.

## Fixes applied (in vv-07 clone)
- crates/fo3_gamebryo_core/src/b055_staging_b.rs: Alloc50Init / CleanupRecord / Alloc54Init field completions; OWNER_CLEANUP_STEPS first step; skin_partitions_equal slicing; assign4 rewrite; child_removal_record two corrections; new construct_refcounted_record, owner_release_record, dtor_swap_record, new_two_word_init, cleanup_object_record.
- crates/fo3_gamebryo_core/src/staging_m46_c.rs (copy from wv-m46): forward_part_field second delegate now receives the part.
- lib.rs: registered staging_m46_c / staging_m46_d modules (copied from wv-m46) so the M46 drafts compile and test in this clone.

## Test record
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, PATH=rustup 1.99.1 toolchain, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=<clone>/.vv07-target (private, deleted after the run).
- cargo test -p fo3_gamebryo_core: **1033 passed / 0 failed** (full crate suite, includes the copied staging_m46_c/d internal tests and b055_tests). New VV-07 tests verified by name: vv07_fixed_records, vv07_child_removal_and_assign4, vv07_skin_partition_slicing — all ok.
- One compile error during the run (GlobalCounterOp import after the module split) was fixed and the suite re-ran green; the split into b055_staging_d.rs keeps every touched file under the repo 400-line rule (staging_b 273 lines, staging_d 157 lines).
- No decompiler identifiers (FUN_/DAT_/Cls_) in any touched file (grep count 0).

## Commit
- vv-07 clone commit **0be81bb** (local only, never pushed). Working tree clean.

## Summary for coordinator
- (a) matched as drafted, flip-ready: 6 rows — 008448e0, 00845ee0, 00851a60, 00851a70, 008557a0, 0085bd20.
- (b) fixed by VV-07, awaiting independent re-audit (NOT flip-ready on my word): 13 rows — 008404a0, 00840c40, 00840c70, 00845700, 00845fe0, 00848ed0, 0084a740, 0084be60, 0084d0b0, 008516a0, 008534e0, 008557c0, 0085e250.
- (c) named holds: none.
- Note: five of the (b) rows (00840c40, 00845fe0, 0084a740, 0084be60, 008557c0) had no draft code at all despite the census "drafted" label — only B055 status-text claims / a shared enum variant. Their implementations in this clone are new records written by VV-07 from the canon trace.
