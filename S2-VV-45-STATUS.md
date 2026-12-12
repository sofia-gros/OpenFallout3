# S2-VV-45 STATUS — verification lane VV-45, canon src/havok/common/base/reflection/hkclass.cpp

Started: 2026-12-07 18:33 JST. Role: verify-while-integrating (手順⑦の②), wave-2 fresh audit. Never flip the ledger.
Owner pre-authorization: standing 2026-11-26 + 2026-12-07 14:57 「進めてよい」 (git/build/test on this project's own worktrees pre-authorized).

## Scope: 5 ledger rows (chunk ledger-G111.tsv), all drafted, none flipped
- G111:6  — VA 0093d5b0 — InitBitOffset (member bit-offset init)
- G111:22 — VA 009b0910 — get member value (FUN_00d47350)
- G111:23 — VA 009b09b0 — ClassRec::WriteToStream
- G111:24 — VA 009b0bb0 — ComputeSignature
- G111:25 — VA 009b0c00 — hkVariant SetData
(All other hkclass.cpp rows in G111 are classified 現代化層 and are NOT in this lane's 5-row scope.)

## Draft location (evidence)
- Primary draft: lane S2-NEXTWAVE-B020-DRAFT, module `b020_havok_class` in crate fo3_physics,
  work clone ~/workspace/openfallout3/vm-drafts/b020, branch `nextwave-b020-draft`, commit 38dfa1a
  (per S2-NEXTWAVE-B020-DRAFT-STATUS.md). B020 self-report: G111:6 implemented, G111:22 implemented,
  G111:23 PARTIAL (parent-chain recursion modelled as precomputed list — named seam), G111:24 implemented,
  G111:25 implemented.
- Duplicate draft of G111:6 also exists in step2-scratch-wv-res (module physics_agents10, drafted.tsv line for VA 0093d5b0). Noted; B020 is the landscape-designated draft for the full file set.

## Progress
- [x] RULES.md read. Ledger chunk G111 rows extracted (traces in hand).
- [x] Draft located (above).
- [x] Clone made: ~/workspace/openfallout3/vv-45/clone (git clone --local from vm-drafts/b020, branch nextwave-b020-draft @ 38dfa1a; origin re-pointed to github.com/sofia-gros/OpenFallout3; identity set). Canon bodies read in f3_decomp/src/havok/common/base/reflection/hkclass.cpp.
- [x] Fixes applied in clone (below), scoped tests run, local commit made. Target dir deleted after testing. NO push, NO ledger flip (re-audit lane confirms (b) fixes; coordinator owns flips).

## Fixes applied (commit 0461700 on branch nextwave-b020-draft in ~/workspace/openfallout3/vv-45/clone, parent 38dfa1a)
File: crates/fo3_physics/src/b020_havok_class.rs (+ tests in b020_havok_tests.rs)
1. init_bit_offset: duplicate lookup removed (now exactly 1 call); function now returns (offset, stored descriptor) so the canon descriptor-store side effect is represented. Doc comment corrected.
2. variant_set_data: duplicate type lookup removed (1 call); copy now overwrites in place (resize-with-zero only if shorter), preserving trailing bytes like the canon fixed 0x40 buffer.
3. write_class_to_stream: added archive init seam — ClassArchive::init(&mut self, swap: bool) with a default no-op impl; called first as init(false) (canon FUN_00d60830(stream, SmallFlag(false))). Duplicate subtype-width lookup removed (1 call). flags XOR now computed in u32 and truncated to u16, matching canon int arithmetic.
4. compute_class_signature: duplicate parent_of removed (1 call per step); duplicate crc_finish removed (1 call, its value returned). Doc comment corrected. SIGNATURE_LOCAL=1 proven (see comparison).
5. get_member_value: duplicate resolve / class-descriptor / enum-descriptor / read-signed calls all removed (1 each). Added data_token input and out_data output; the 0x14 path now assigns in canon order type → data → descriptor. Doc comment corrected.
Tests: existing bit_offset test updated for the new return shape and now pins lookup call count = 1; write_class test's RecordingArchive records init and asserts "init:false" is the first log entry; NEW tests pin ComputeSignature parent/finish call counts (local and recursive) and get_member_value single-call counts + 0x14/0x18 output values/order.

## Test record (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/vv-45/target, deleted after)
- `cargo test -p fo3_physics --lib b020`: 10 passed / 0 failed.
- `cargo test -p fo3_physics --lib` (full crate): 50 passed / 0 failed.
- Warnings: 11 pre-existing in untouched files (e.g. stdcall_noops fn_addr_eq lint); none introduced in touched files.

## Final per-row dispositions
- G111:6  InitBitOffset — (b) mismatch FIXED (double call removed; descriptor store restored). Awaiting re-audit.
- G111:22 get member value — (b) mismatch FIXED (all double calls removed; missing output->data assignment added in canon order). Awaiting re-audit.
- G111:23 WriteToStream — (b) mismatch FIXED IN PART (init seam added; double width-lookup removed; flags math corrected) + (c) HOLD on one element: the parent-class recursion. Canon recursively executes the full WriteToStream body on the member's class and then on each ancestor reached through that class's parent getter; the draft instead iterates a precomputed parent_chain token list through an unimplemented write_parent_class seam, so the recursive output sequence is not trace-proven inside this function. Exact reason: recursion modelled as precomputed token list (B020's own named seam); equivalence requires the seam to reproduce the full recursive serialization in canon order (member's class first, then ancestors), which no current code implements or tests.
- G111:24 ComputeSignature — (b) mismatch FIXED (double parent fetch and double finish fetch removed). SIGNATURE_LOCAL = 1 proven from canon staging enum text, not a hold. Awaiting re-audit.
- G111:25 hkVariant SetData — (b) mismatch FIXED (double lookup removed; in-place copy preserving trailing bytes). Awaiting re-audit.

## Note for coordinator
- Systematic pattern worth sweeping other B020 files for: the drafter converted the ledger trace's ASN+CALL / CALL+RET double-listing of one call into two real calls. Every B020 module whose doc comments say "2 度呼ぶ原典の順序" is suspect; the canon bodies decide (in this file, all were single calls). The wv-res draft of G111:6 independently used a single call.
- Duplicate draft of G111:6 also exists in step2-scratch-wv-res (physics_agents10 BitOffsetField::init, single lookup, offset+descriptor model) — consistent with the fixed B020 version.

## Element-by-element comparison (canon = f3_decomp hkclass.cpp; draft = clone crates/fo3_physics/src/b020_havok_class.rs)

KEY FINDING (systematic): the B020 drafter read the ledger trace's ASN+CALL (or CALL+RET) double-listing of a single call as TWO calls, and doubled every seam call. The canon bodies show ONE call in each case. The independent wv-res draft of G111:6 (physics_agents10.rs BitOffsetField::init) also calls its lookup ONCE, corroborating the single-call reading. Extra calls are trace mismatches (call count/order is part of the trace per RULES).

### G111:6 InitBitOffset (canon lines 216-222)
- m_offset = 0 → draft offset=0 ✓
- ONE lookup call, result stored in m_kMemberDescriptor → draft calls lookup TWICE ✗; draft also drops the descriptor store (returns only the offset) ✗
- if descriptor: m_offset = baseOffset + descriptor->m_bitOffset ✓ (draft same condition/order)
→ (b) MISMATCH, fix: single call; return the stored descriptor alongside the offset.

### G111:22 get member value (canon lines 930-968)
- resolve (FUN_00d47130) ONE call → draft TWICE ✗
- result.value != 0 → early return of result ✓
- type 0x14: descriptor getter ONE call → draft TWICE ✗; canon assigns output->type=0x14, output->data=data, output->descriptor=d in that order → draft sets type+descriptor but has NO output->data assignment ✗ (missing element)
- type 0x18: enum-descriptor getter ONE call → draft TWICE ✗; signed-read ONE call → draft TWICE ✗; assignment order enumValue→descriptor→type ✓
- fallback: output SetData(data, v{type}) result returned ✓ (seam-equivalent)
→ (b) MISMATCH, fix: single calls; add data-token input + out_data assigned in the 0x14 path in canon order (type, data, descriptor).

### G111:23 WriteToStream (canon lines 467-525)
- Archive init call FUN_00d60830(stream, SmallFlag(false)) → draft has NO init element ✗ fix: add init seam call (swap=false) first.
- WriteInt(numInterfaces); per-enum write in index order; WriteInt(numEnums) ✓
- member copy info=member ✓
- type 0x18/0x1f: type-width lookup ONE call → draft TWICE ✗ fix. flags ^= typeWidth*8: canon computes in int and truncates to u16 on assignment; draft u16 multiply wraps (and would panic in debug) for width ≥ 0x2000 ✗ fix with u32 math. subtype=0 ✓
- altType block (0x400 xor off; subtype≠0 → altType=subtype; subtype=type; type=0x13) ✓ exact
- parent walk: condition (info class present && member's ORIGINAL type≠0x14 && member's ORIGINAL subtype≠0x14) ✓ draft matches. BODY: canon recursively runs the FULL WriteToStream on the member's class, then follows that class's parent getter, repeating — draft instead iterates a precomputed parent_chain token list through a write_parent_class seam. Not trace-equivalent inside this function; the seam is unimplemented and the list's provenance/order is unverified. → (c) HOLD element (B020 itself flagged this as a named seam/partial).
- class-enum write (checks the copy's pointer, calls through the original member) ✓ seam-equivalent
- name write (bytes + length), then type, subtype, altType if ≠0, arraySize, flags — order ✓
- WriteInt(numMembers); finish ✓
→ (b) fixes for init/double-call/flags-math; (c) hold on the parent-recursion element only.

### G111:24 ComputeSignature (canon lines 537-552)
- crc constructed with 0 ✓ (seam model starts at 0)
- recurse = !(flags & SIGNATURE_LOCAL); SIGNATURE_LOCAL = 1 PROVEN from canon staging enum text (f3_decomp/src/f3staging/f3blk_00920000_od.cpp:3197 and 3 sibling blocks) → draft & 1 ✓ not a hold
- loop: write class; if !recurse break; parent getter ONE call per step → draft calls parent_of TWICE ✗
- return value: finish getter ONE call → draft calls crc_finish TWICE and returns the second ✗
→ (b) MISMATCH, fix both.

### G111:25 hkVariant SetData (canon lines 576-587)
- type-info lookup ONE call → draft TWICE ✗
- (unsigned short)elementCount <= 0x40 gate ✓ (draft u16)
- m_type = type assigned BEFORE the copy ✓ draft same order
- copy: canon memcpy into the fixed 0x40-byte m_data buffer (bytes past count keep prior contents) → draft replaces the whole Vec with exactly count bytes ✗ fix: overwrite in place, preserving trailing bytes.
- else return 1 with no side effects ✓
→ (b) MISMATCH, fix both.
