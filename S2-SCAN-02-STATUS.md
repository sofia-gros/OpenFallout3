# S2-SCAN-02 STATUS — COMPLETE: sweep for B020 doubled seam-call pattern (scan only, nothing fixed)

Started 2026-12-07 18:59 JST, completed 19:0x JST. No port code modified, no ledger rows flipped.
Owner pre-authorization: standing 2026-11-26 + 2026-12-07 14:57/18:35/18:39. No execution-risk notices were hit during this lane.

## Headline result
**The doubling defect is confined to ONE module: `b020_havok_class.rs` (hkclass.cpp), the 5 rows VV-45 already found (G111:6, 22, 23, 24, 25). No other B020 module carries the pattern — by text tell, by structural signature, or by trace cross-check. Total NEW exposure beyond hkclass: 0 rows. Suspected-but-unconfirmed instances: 0. One apparent second instance (hkmatrix6 G091:15) is CONFIRMED LEGITIMATE against canon.**

## 1. Full B020 module set (assignment step 1)
- Single source: clone ~/workspace/openfallout3/vm-drafts/b020, branch `nextwave-b020-draft`, commit 38dfa1a.
- Modules: fo3_gamebryo_core — b020_shared, b020_main, b020_particle_a, b020_particle_b, b020_particle_c, b020_system (+5 *_tests); fo3_physics — b020_havok, b020_havok_class (+ b020_havok_tests).
- 80 rows / 16 canon files (nisortadjustnode, nitarray_h_unit_o2_variant, nitrishapedynamicdata, nipsysairfieldairfrictionctlr, nipsysgrowfademodifier, nipsysmodifieractivectlr, nipsysmodifierfloatctlr, nipsysradialfieldmodifier, nipsysresetonloopctlr, nipsysupdatectlr, nipsysupdatetask, nifile_console, nimemstream, hkmatrix6, hkclass, hkpboxboxagent).
- Sibling-branch check: filesystem sweep of every ~/workspace/openfallout3/vm-drafts/*/ clone for b020_havok_class.rs found ONLY the b020 clone; lib.rs grep across vm-drafts found b020 modules only there. Copies in vv-45/clone (VV-45's fix 0461700) and the RA-61 re-audit target are derivatives of the same commit, not separate B020 drafts. The wv-res draft of G111:6 is a different lane's work and uses a single call (per VV-45).

## 2. Search methods (assignment step 2)
- (a) Text tells, JP+EN, all b020 non-test sources: `2 度|二度|2 回|twice|called twice|calls twice|two calls|捨てる (discard-second-result)`. Hits ONLY in b020_havok_class.rs (5 doc blocks, lines 19/48/122/180-181/222-225) and b020_havok.rs:27-29 (G091:15, see §4 — legitimate). B020's own status file likewise says "twice as traced" ONLY for G111:6/22/24/25.
- (b) Structural signature: the defect's shape is `let x = seam(args); let _ = seam(args);` — identical call, identical args, second result discarded, no intervening state change. `let _ =` scan of all b020 sources: 9 such sites, ALL in b020_havok_class.rs (lines 30, 58, 142, 200, 203, 241, 247, 254, 256); the only other hit (b020_shared.rs:138) is a test dropping a raw pointer, not a call. A duplicate/near-duplicate statement scan over all modules found no other identical consecutive seam calls (remaining near-dups are branch alternatives, loop iterations, or distinct-field writes).
- (c) Dropped side effects: outside hkclass, no seam result is discarded anywhere in B020 code. Inside hkclass the dropped side effects are exactly those VV-45 catalogued (descriptor store G111:6, output->data assignment G111:22, archive init G111:23).
- Trace cross-check: parsed all 80 B020 ledger traces (scratch rows.json). A call listed in BOTH an ASN assignment and a CALL/RET entry (the double-listing that caused the defect) occurs only in hkclass traces G111:22, 23, 25 (+ the getter-style rows 6/24 VV-45 documented). Other traces' repeated CALL tokens are repeated calls on one receiver with different arguments/fields (string appends, stream reads) — see boundary §4.

## 3. Affected table (assignment step 4)

| Canon file | Chunk:rows | Module / draft function | Doubled call(s) | Status |
|---|---|---|---|---|
| hkclass.cpp | G111:6 | b020_havok_class / init_bit_offset | descriptor lookup ×2 (2nd discarded); descriptor-store side effect dropped | CONFIRMED defect — handled by VV-45 fix + RA-61 re-audit; excluded from new exposure |
| hkclass.cpp | G111:22 | b020_havok_class / get_member_value | resolve ×2, class_descriptor ×2, enum_descriptor ×2, read_signed ×2; output->data assignment dropped | CONFIRMED defect — handled (VV-45/RA-61) |
| hkclass.cpp | G111:23 | b020_havok_class / write_class_to_stream | subtype width lookup_type ×2; archive-init side effect missing (separate element) | CONFIRMED defect — handled (VV-45/RA-61; parent-recursion element remains HOLD there) |
| hkclass.cpp | G111:24 | b020_havok_class / compute_class_signature | parent_of ×2 per step, crc_finish ×2 | CONFIRMED defect — handled (VV-45/RA-61) |
| hkclass.cpp | G111:25 | b020_havok_class / variant_set_data | type lookup_type ×2 | CONFIRMED defect — handled (VV-45/RA-61) |
| hkmatrix6.cpp | G091:15 | b020_havok / matrix6_multiply | kernel seam ×2 per inner iteration — DIFFERENT args/destinations | CONFIRMED LEGITIMATE (canon check §4) — NOT a defect, do not re-audit for this pattern |
| all other 14 canon files | remaining 74 B020 rows | b020_main / _particle_a/b/c / _system / _havok (boxbox) | none found by any method above | NO PATTERN — no re-audit routing needed for this defect |

Counts: CONFIRMED defect rows = 5 (all hkclass, all already in the VV-45→RA-61 pipeline). SUSPECTED rows = 0. New exposure = 0 rows. B020 rows drafted with the pattern that are NOT yet in a fix pipeline = 0.

## 4. Pattern boundary — when doubling is legitimate in canon (assignment step 3)
Sample-checked against f3_decomp bodies; doubling is legitimate iff at least one holds: (i) the two calls take different arguments/destinations, (ii) state changes between them, or (iii) they sit in mutually exclusive branches (once per execution path). The defect is the remaining case: same call, same args, no intervening state change, second result discarded.
- hkmatrix6.cpp (G091:15): canon FUN_00e29470 body (hkmatrix6.cpp:181-183) calls the kernel twice per inner iteration — to `temporary` with (source, currentRight), then to `first` with (source+12, currentRight+24). Draft matches arg-for-arg. The ledger trace's 2× listing here was REAL, unlike hkclass's ASN+CALL double-listing of one call.
- nifile_console.cpp GetFileSize (G075:7): canon calls _ftell ×2 and _fseek ×2 — tell, seek-to-end, tell, seek-back (state changes between). Draft get_file_size matches 1:1.
- nipsysresetonloopctlr.cpp CreateCloneableObject (G073:9): canon calls the clone-processing function in both the success and failure branches — once per path. Draft process_clone calls match (branch-exclusive).
- Sequential same-receiver calls (stream read_u16/load_f32 for successive fields, string-array appends in the G069/G072/G073 append rows) advance a cursor / append distinct entries — legitimate, and the drafts model them singly per field/entry.

## 5. Flipped-row / ledger-integrity check
- Compared all 80 B020 rows' current verdicts in ~/workspace/openfallout3/audit/chunks/ledger-G*.tsv against their draft-time verdicts in step2-scratch-nextwave-b020/rows.json: **0 verdict changes, 0 rows currently 合格**. No flipped row is affected by the pattern; **no ledger-integrity flags**.

## 6. Routing recommendation for the coordinator
- No new re-audit lanes needed for this defect beyond the existing VV-45 fix / RA-61 re-audit of the 5 hkclass rows.
- G091:15 should NOT be flagged for doubled calls in its future verification (its remaining partial items are the kernel body seam and, for G091:36, the add/add4 distinction — unrelated to this pattern).
