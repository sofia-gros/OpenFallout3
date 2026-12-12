# S2-RA-08 STATUS — INDEPENDENT RE-AUDIT of VV-07 fixes (ledger-G022, canon file src/f3staging/f3blk_00840000_o2.cpp)

Lane: RA-08 (independent re-audit; did NOT implement any of these rows).
Target clone: ~/workspace/openfallout3/vm-drafts/vv-07 @ commit 0be81bb (read-only; no edits, no commits by RA-08).
Scope: exactly 13 rows — 008404a0, 00840c40, 00840c70, 00845700, 00845fe0, 00848ed0, 0084a740, 0084be60, 0084d0b0, 008516a0, 008534e0, 008557c0, 0085e250.
Method: element-v1 records built independently from (1) ledger-G022.tsv canon traces and (2) the canon source bodies in f3_decomp/src/f3staging/f3blk_00840000_o2.cpp (both read in full for every row), compared element-by-element against the final port forms in b055_staging_b.rs / b055_staging_d.rs / staging_m46_c.rs @ 0be81bb. Ledger traces and canon source bodies agreed with each other on all 13 rows.

## Per-row verdicts

### 008404a0 — alloc-0x50 factory — PASS
- Canon elements: alloc(0x50); IF(p): CALL base ctor; ASN vtable=derived table; ASN count=0; ASN items=0; ASN other=0; RET p; ELSE RET 0.
- Port (`alloc50_init` / `Alloc50Init`): size=0x50; base_ctor_called; vtable_assigned; count=0; items=0; other=0; None on alloc failure (↔ RET 0). All elements present, canon order in the record. 1:1.

### 00840c40 — refcounted-object ctor (NO prior draft code; new record by VV-07) — PASS
- Canon elements: ASN vtable=base table; ASN refCount=0; CALL global-counter Increment; ASN vtable=derived table; CALL member ctor; RET this.
- Port (`construct_refcounted_record`): vtable_base_set, ref_count_zeroed, counter_op=Increment, vtable_derived_set, member_constructed — all six elements, canon order. 1:1.

### 00840c70 — refcounted-object cleanup — PASS
- Canon elements: ASN vtable=derived; IF(saved global ptr) CALL free(it); ASN saved ptr=0 (UNCONDITIONAL — outside the IF in both ledger trace and canon body); CALL member teardown; ASN vtable=base; CALL global-counter Decrement.
- Port (`cleanup_record`): vtable_derived_set; saved_pointer_freed = had_saved_pointer (conditional, matches IF); saved_pointer_cleared=true unconditionally (matches); member_torn_down; vtable_base_set; counter_op=Decrement. 1:1. VV-07's added elements (derived-vtable first, the free call itself, member teardown, base-vtable last) all confirmed present and correctly ordered/conditioned.

### 00845700 — owner cleanup steps — PASS
- Canon elements: (1) ASN table=derived; (2) WHILE(list.count): item=list.Remove(); IF(item) item->Destroy(); (3) CALL list release; (4) CALL member release; (5) CALL base cleanup.
- Port (`OWNER_CLEANUP_STEPS`): ["set_derived_table", "drain_list_destroy_items", "release_list", "release_member", "base_cleanup"] — element 1 (table assignment) now present and first; elements 2–5 in canon order. Note on granularity: the drain step is a single named step encapsulating the WHILE+IF (loop condition and per-item destroy guard are inside that step's semantics, not separately fielded as in the bool-field records). Element sequence itself is 1:1.

### 00845fe0 — owner release (NO prior draft code; new record by VV-07) — PASS
- Canon elements: ASN table; IF(list) CALL free(list); owned=shared; IF(owned): CALL owned teardown; CALL heap-free(owned); CALL heap-free(tail) (unconditional); CALL base cleanup.
- Port (`owner_release_record(had_list, had_owned)`): table_set; list_freed=had_list; owned_torn_down=had_owned; owned_freed=had_owned; tail_freed=true (unconditional ✓); base_cleanup_called=true. All elements, canon order and conditions. 1:1.

### 00848ed0 — forward part field (staging_m46_c.rs) — PASS
- Canon elements: CALL first(p->field); CALL second(p) — the second callee receives the part itself.
- Port (`forward_part_field`): first(field_value); second(part). Fixed delegate now receives the part token. 1:1.

### 0084a740 — vtable-swap dtor (NO prior draft code; new record by VV-07) — PASS
- Canon elements: ASN *(int*)this = derived vtable; CALL base dtor.
- Port (`dtor_swap_record`): vtable_assigned; base_dtor_called. 1:1.

### 0084be60 — two-word factory (NO prior draft code; new record by VV-07) — PASS
- Canon elements: RET new object = alloc + base ctor + word at +0x58 = 0 + word at +0x5A = 0 (canon body: derived ctor sets both words to 0; base ctor carries no field stores).
- Port (`new_two_word_init`): first_word=0, second_word=0, alloc/base-ctor recorded as the function's seam (same seam pattern as the other factory records in this family). Stored values 1:1.

### 0084d0b0 — skin-partition equality — PASS
- Canon compare order: vertices, triangles, bones, strips, weightsPerVertex (each != → false); CompareBones (seam) nonzero → false; vertexMap memcmp over vertices elements; weightCount = vertices × weightsPerVertex; weights memcmp over weightCount floats; IF strips==0: indices memcmp over triangles×3; ELSE: stripLengths memcmp over strips, then indices memcmp over total-index-count (canon helper result, seam value); boneIndices presence parity (!= → false); IF present: memcmp over weightCount BYTES; RET true.
- Port (`skin_partitions_equal`): identical scalar order and short-circuit order; bones via `bones_equal` seam bool (same documented seam pattern as the buffer-equality precheck elsewhere in this file family); vertex_map sliced to vertices; weights sliced to weight_count; strips==0 branch indices sliced to triangles×3; else branch strip_lengths sliced to strips and indices sliced to total_index_count; bone-indices presence parity via match, present-case sliced to weight_count elements (= bytes, u8). VV-07's slicing fix confirmed: no whole-Vec compares remain. 1:1.

### 008516a0 — assign4 dual store — PASS
- Canon stores: own c8=a, cc=b, d0=c, d4=d(float); peer a0=a(int), ac=d(float), a4=b(int), a8=c(int) — peer store ORDER a, d, b, c.
- Port (`assign4`): own_ints=[a,b,c] stored in order, own_float=d; then peer_ints[0]=a, peer_float=d, peer_ints[1]=b, peer_ints[2]=c — performed in canon order a,d,b,c, integer values kept as i32 (no f32 conversion; peer_float is the only float store, matching canon's float slot). 1:1.

### 008534e0 — child removal record — PASS
- Canon elements: flag=1; IF(index<countA6): IF(index<countBlocks): p=blocks[index]; blocks[index]=0 (UNCONDITIONAL inside the branch); IF(p): used += 0xffff; IF(index == (u16)(countBlocks−1)): countBlocks−=1; then child fetch (declared seam); IF(lastChild > −1 && (lastChild >= countA6 || !children[lastChild])): lastChild=−1; then refcounted out-param transfer (declared seam).
- Port (`child_removal_record`): flag_set=true; nested guards index<count_primary && index<count_blocks; block_removed=true unconditionally inside the branch (VV-07 fix (i) confirmed — NOT conditioned on block presence); used_decremented=block_present (only the decrement is conditional ✓); count_decremented iff index==count_blocks−1 ✓; last_child_invalidated iff last_child>−1 && (last_child>=count_primary || !child_present_at_last) — compares against count_primary (canon countA6), NOT array length (VV-07 fix (ii) confirmed). Seams (child fetch, out-transfer) are the record's declared seams, as scoped by the original draft. 1:1 within the record's declared scope.

### 008557c0 — cleanup object (NO prior draft code; new record by VV-07) — PASS
- Canon elements: ASN table=base-cleanup table; CALL base cleanup.
- Port (`cleanup_object_record`): table_assigned; base_cleanup_called. 1:1.

### 0085e250 — alloc-0x54 factory — PASS
- Canon elements: alloc(0x54); IF(ptr): CALL base ctor; ASN ptr[0]=vtable; ASN u16 at +0x50=0; ASN u16 at +0x52=0; RET ptr; ELSE RET 0.
- Port (`alloc54_init` / `Alloc54Init`): size=0x54; base_ctor_called; vtable_assigned; word_at_50=0; word_at_52=0; None on failure (↔ RET 0). VV-07's added base-ctor and vtable elements confirmed. 1:1.

## Cross-checks
- Decompiler-identifier scan of the touched port files (b055_staging_b.rs, b055_staging_d.rs, staging_m46_c.rs): 0 hits for the forbidden identifier prefixes.
- VV-07's targeted tests (vv07_fixed_records, vv07_child_removal_and_assign4, vv07_skin_partition_slicing in b055_tests.rs) assert the corrected behaviours, including: slot clear with absent block (block_removed && !used_decremented), last-child invalidation driven by the primary count, sliced compares ignoring out-of-length elements, assign4 integer preservation.

## Scoped test run (RA-08, own run)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, PATH=rustup toolchain 1.99.1 bin, CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=<clone>/.ra08-target (private; deleted after the run — verified gone, clone working tree clean afterwards).
- Result: **cargo test -p fo3_gamebryo_core: 1033 passed / 0 failed** (plus 0 doc-tests). Independently reproduces VV-07's reported 1033/0.

## Summary
- PASS: 13 / 13 — all flip-gate conditions met for these rows (element-level re-audit record = this file, scoped test green on RA-08's own run, auditor ≠ implementer).
- MISMATCH: 0. Named holds: 0.
- The five no-draft rows (00840c40, 00845fe0, 0084a740, 0084be60, 008557c0) were scrutinised element-by-element against both the ledger traces and the canon source bodies; each new record carries exactly the canon elements in canon order with canon conditions.
