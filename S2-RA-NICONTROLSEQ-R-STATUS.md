# S2-RA-NICONTROLSEQ-R status — scoped re-audit of NICONTROLSEQ-FIX1 @ 927b629 (w19, port/s2-w19)

- Lane: S2-RA-NICONTROLSEQ-R (VM re-audit only, NEW PROTOCOL — no builds/tests run in this lane; compile verification rests on the coordinator's CK/batch lanes).
- Scope: ONLY the elements changed by commit 927b629 (1 file, crates/fo3_render/src/controller_sequence.rs, +19/−5, 3 hunks; diff retrieved from PC and confirmed exactly those 3 hunks). The rest of the original S2-V-NICONTROLSEQ re-audit stands.
- Binary arbitration done independently on the VM copy of Fallout3.exe (~/workspace/openfallout3/playercam-work/Fallout3.exe), disassembled with capstone + cross-checked with objdump. Disassembly saved in step2-scratch-ra-nicontrolseq-r/disasm.txt.

## Verdict: **PASS** (scoped to the FIX1-changed elements), with 2 flagged value-level observations on pre-existing, FIX1-unchanged elements (see below — rows 008ac9e0 / 008aee80 should NOT be flipped on the fix lane's ctor/transition claims).

## Item 1 — CrossFadeTo (008aef80): PASS, binary-verified by offsets/behaviour

Independent disassembly of 0x008aef80 (destination in esi):
- 0x8aefd7 `fstp [esi+0x1C]` weight; 0x8aefda `[esi+0x58]=0` partner; state `[esi+0x44]=5` (duration>0 branch, 0x8aeff7) / `=1` (else branch, 0x8af02f); 0x8af01f `fst [esi+0x4C]` start = −FLT_MAX (duration>0) / 0x8af053 `fstp [esi+0x4C]` start = 0.0 (else); 0x8af026 `fstp [esi+0x50]` end = duration (duration>0 branch only); after the branch merge 0x8af05c `fst [esi+0x48]` sequence_offset = −FLT_MAX, 0x8af05f `fstp [esi+0x34]` = −FLT_MAX; self `[edi+0x44]=6` at 0x8af066.
- The −FLT_MAX value is the f32 constant at 0x00DB7260 (file bytes ff ff 7f ff = −3.4028234663852886e+38), loaded at 0x8af019 / 0x8af056 and flowing to BOTH 0x48 and 0x34. The port's NEGATIVE_FLT_MAX = -3.402823466e+38 matches exactly.
- **There is NO store to offset 0x38 anywhere in CrossFadeTo** (full function scanned 0x8aef80–0x8af095). The fix lane's binary-arbitration claim is confirmed in every particular, and the f3_decomp partial-struct name (WeightAdjustedLastTime @ 0x38) is indeed attached to the wrong slot — judged by offsets, as instructed.
- Port cross_fade_to (927b629) now does `dest.last_time.set(NEGATIVE_FLT_MAX)` and no longer touches the destination's accumulated_time; all other destination stores (weight 0x1C, partner 0x58, state 5/1, start 0x4C, end 0x50 duration>0-only, offset 0x48 after the branch) match the binary element-for-element, in the same branch structure and merge order. PASS.

### Field mapping independently confirmed (0x34 = last_time, 0x38 = accumulated_time)
- ComputeScaledTime 0x008aa930: reads `[esi+0x38]` as the accumulator seed, sentinel-compares `[esi+0x34]` against the f64 −FLT_MAX at 0x00DB7268 (bytes decode to −3.4028234663852886e+38 as double), delta = time − [0x34]; on update writes `[esi+0x38]` = accumulated, `[esi+0x34]` = time, `[esi+0x3C]` = scaled. The port's accumulated_time IS canon's 0x38 field and last_time IS the 0x34 field — exactly as the fix lane stated.
- Deactivate 0x008aede0: at 0x8aee24–0x8aee40, if [0x34] != sentinel: `[0x48] = [0x38]/[0x28] − [0x34] + [0x48]` — the port's deactivate (accumulated_time/frequency − last_time + sequence_offset, guarded by last_time != NEGATIVE_FLT_MAX) matches.
- StartSequence tail: 0x8aedce `fstp [esi+0x34]` with −FLT_MAX (0x00DB7260) on the FPU stack — the port's start_sequence last_time.set(NEGATIVE_FLT_MAX) matches.

### Full-file access audit for the two fields (offsets)
Every read/write of the two port fields (line numbers at 927b629) lands on the canon-correct offset:
- ctor (946/947): last_time → 0x34, accumulated_time → 0x38 (offset-correct; value note below).
- compute_scaled_time (986–1020): accumulated get/set → 0x38, last_time sentinel/delta/set(time) → 0x34. Matches binary 0x008aa930.
- deactivate (1176–1178): accumulated/frequency − last_time → 0x38/0x34. Matches binary 0x008aede0.
- start_sequence (1239): last_time set → 0x34. Matches binary 0x8aedce.
- cross_fade_to (1278): dest.last_time set → 0x34. THE FIX — matches binary 0x8af05f.
- transition_to_target (1317): last_time set → 0x34 (offset-correct; value note below).
- update (1450): partner last_time read (compare only) → 0x34 role.
No access in the file writes the sentinel (or any value) to the wrong one of the two fields. Offset audit: PASS.

### Flagged observations — value-level, on FIX1-UNCHANGED elements (not part of the PASS above; coordinator decision needed)
1. **Ctor init of accumulated_time (row 008ac9e0).** The fix lane's status claimed the port's `accumulated_time = 0.0` init is correct because "fInvalid file-image value is 0.0f". The binary ctor 0x008ac9e0 contradicts this: at 0x8aca2c it loads the f32 at 0x00DB7260 (−FLT_MAX) once and stores it to 0x30, 0x34, **0x38**, 0x3C, 0x48, 0x4C, 0x50, 0x54 — i.e. canon initialises the 0x38 field to −FLT_MAX, not 0.0. (The ledger-G061 ctor trace names this shared value fInvalid = DAT_01015F5C, whose .data file image is indeed 0.0 — but the binary instruction operand is 0x00DB7260, and the binary is the arbiter.) By the same ctor evidence the port's scaled_time init (0.0 vs canon 0x3C = −FLT_MAX) and end_time init (0.0 vs canon 0x50 = −FLT_MAX) also differ; those two fields are outside this lane's two-field scope and are noted only as adjacent fallout of the same evidence. Behaviour impact: a ComputeScaledTime call with update=false before any update=true call seeds the accumulator from 0x38. Recommend a follow-up fix lane for the ctor inits; do not flip row 008ac9e0 on the fix lane's claim.
2. **transition_to_target last_time value (row 008aee80).** Port line 1317 sets last_time = 0.0 (following the ledger trace's `m_fLastTime = DAT_01015F5C` and the original audit's spot-check PASS). The binary 0x008aee80 stores to 0x34 at 0x8aef18 the value loaded at 0x8aef11 from 0x00DB7260 = −FLT_MAX (objdump-confirmed: `flds 0xdb7260; fstps 0x34(%esi)`); the instruction never references 0x01015F5C. This element was NOT changed by FIX1 and the original re-audit stands per the brief, but the binary evidence contradicts the ledger attribution — flagged so the coordinator does not flip row 008aee80 on the old spot-check alone.

## Item 2 — ItemStreamSource restructuring: PASS

- Diff hunk confirmed: the dyn trait `ItemStreamSource` now exposes only non-generic methods (version, remaining_object_count, read_bytes, and the new non-generic core `read_object(&mut self) -> Option<Rc<dyn Any>>`); the generic `read_object_as<T: RefCounted>` moved to the new extension trait `ItemStreamSourceExt`, blanket-implemented `impl<S: ItemStreamSource + ?Sized> ItemStreamSourceExt for S {}` — so it also applies to `dyn ItemStreamSource`, which is the type used at the load_from_stream call site.
- load_from_stream's body is NOT in the FIX1 diff (byte-identical to 5790555): same three typed reads in order (interpolator, controller, version < 0x0A01006F third read + 2-byte discard), same assign-ref semantics, same remaining-count > 0 → 1-byte priority read. The element behaviour audited PASS as row 008ad910 in the original re-audit is unchanged.
- Semantics of the new read_object_as: `read_object().and_then(|o| o.downcast::<T>().ok())` — a type mismatch yields None, matching the documented contract; `RefCounted: Any` (controller_sequence.rs:59) and `use std::any::Any` (line 11) are present, so the downcast path is well-formed at the type level (actual compilation is the CK/batch lane's job under the new protocol — none run here).
- No implementors/call sites elsewhere: `git grep ItemStreamSource` over the whole w19 tree returns hits only inside controller_sequence.rs (verified from PC), and the trait is not re-exported from lib.rs — so no implementor or call site changed semantics. The pre-fix generic method had no in-tree implementors, so no existing behaviour was altered by the move.

## Naming check on the fix diff
Added lines of 927b629 contain zero FUN_/DAT_/Cls_/GlobalObjectO2 tokens and zero hex-address identifiers; new names (read_object, ItemStreamSourceExt) are descriptive, comments are Japanese descriptive text. PASS.

## Verdict
**PASS** — both FIX1 items are element-correct against the binary: (1) CrossFadeTo's destination sentinel now lands on offset 0x34 (last_time), with no write to offset 0x38, and every access to the two time fields in the file is on the canon-correct offset; (2) the ItemStreamSource dyn restructuring preserves load_from_stream's behaviour element-for-element with no implementor/call-site impact. Rows for nicontrollersequence.cpp flip on this PASS plus the coordinator's batch build/test. Two flagged value-level observations (ctor 008ac9e0 accumulated init; transition helper 008aee80 last_time value) concern FIX1-unchanged elements and are routed to the coordinator above — they do not block the FIX1 verdict but those two rows should not be flipped on the earlier claims.
S2-RA-NICONTROLSEQ-R done.
