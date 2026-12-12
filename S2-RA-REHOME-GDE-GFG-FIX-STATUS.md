# S2-RA-REHOME-GDE-GFG-FIX — STATUS (scoped independent re-audit of line-277 fix only) — COMPLETE

Lane: S2-RA-REHOME-GDE-GFG-FIX (VM-side, READ-ONLY; no code changes, no ledger edits, no flips)
Completed: 2026-12-05 JST
Target: FIX commit 688c04f73d14220b6f27aba6d811a23cc3114a2d on port/s2-w35 (stacked on 57c1c11), file crates/fo3_gamebryo_core/src/extra_data.rs (+20/−10). Scope: ledger-S001 line 277 (type 104, ExtraTimedValue) ONLY + the payload_dword_at no-arm claim.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-gde-gfg-fix/ (fix.diff, extra_data_688c04f.rs, disasm_fix.py, added.txt)

## VERDICT: PASS — line 277 may re-point to 688c04f

## Re-point sentence for the batch lane (verbatim)
Line 277 (G-D, type 104, ExtraTimedValue) re-points to 688c04f73d14220b6f27aba6d811a23cc3114a2d on port/s2-w35 — the payload_dword_mut arm now returns &mut timed.words[0] = entry+0xC = TimedValue.value, element-equal to canon body 0x40aa10 per scoped RA S2-RA-REHOME-GDE-GFG-FIX.

## Stages
- [x] Stage 0: early status written; prior RA + FIX status read in full
- [x] Stage 1: commit/diff identity (PC, read-only via ssh-pc.sh)
- [x] Stage 2: OWN binary re-derivation of TimedValue layout (0x40aa10 / 0x40aa30 / 0x41e8a0)
- [x] Stage 3: fixed arm + doc comment + corrected test audit
- [x] Stage 4: payload_dword_at no-arm claim + trace judgement
- [x] Stage 5: naming grep on diff; verdict

## Identity / diff confinement (proven, not inherited)
- PC w35 (A:\Project\openfo3-s2-w35): HEAD = 688c04f, parent 57c1c11, tree clean (empty `git status --porcelain`). `git diff --stat 57c1c11..688c04f` = exactly 1 file, +20/−10 — as claimed.
- Committed blob of extra_data.rs at 688c04f = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 (diff header fc9b731..3bfde4f); the copy pulled to scratch recomputes to the same git blob hash — all code audit below is on that byte-identical copy.
- Full diff read line by line: exactly 6 hunks, all inside the claimed scope — (1) TimedValueData struct doc rewrite, (2) the payload_dword_mut ExtraTimedValue arm words[3]→words[0], (3) planted_entry doc correction, (4) test plant [d1,d1,d1,d0]→[d0,d1,d1,d1], (5) test readback field_at_0c()→words[0] + comment, (6) neighbour asserts words[0..2]→words[1..3]. NOTHING else: no other arm, no other test, no other file. ✓ Audit item 5.
- Exe: VM copy Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — canon binary, verified (same as prior RA).

## Audit 1 — the fixed arm vs canon (OWN binary derivation, capstone, this lane)
- Row body 0x40aa10 (disassembled by this lane): `push 0x68; call 0x40a4c0; test eax,eax; je null; add eax,0xC; ret` — the getter returns a POINTER to entry+0xC for type 104 (0x68).
- Apply 0x40aa30 (disassembled in full by this lane): found path `lea ecx,[eax+0xC]; call 0x41e8a0` — the TimedValue copy's `this` is entry+0xC. Create path: alloc 0x1C bytes (= 0xC header + 0x10 payload), vtable @+0, type byte 0x68 @+4, next=0 @+8, then payload words zero-stored at entry+0xC, +0x10, +0x14, +0x18 in that order; then `lea ecx,[esi+0xC]; call 0x41e8a0` again. ⇒ TimedValue payload is inline at entry+0xC..0x1C: payload word k sits at entry+0xC+4k. words[0]=entry+0xC, words[3]=entry+0x18.
- Copy 0x41e8a0 (disassembled by this lane): straight-order, no scrambling — [this+0]←float[src+0], [this+4]←[src+4], [this+8]←float[src+8], [this+0xC]←[src+0xC]. Payload word 0 is TimedValue's first field (value).
- Port chain for the row (committed file, read by this lane): FIELD_REF_TABLE (277, 104, field_ref_for_type_104_at_dword_0) → field_ref_or_none(104, 0xC) → get_by_type_mut → payload_dword_mut(0xC) → fixed arm `ExtraData::ExtraTimedValue(v) if byte_offset == 0xC => Some(&mut v.timed.words[0])`.
- Element verdict: lookup → first-match → &mut to entry+0xC ≡ canon lookup → entry+0xC pointer. **The fixed arm is element-equal to the row's canon trace.** ✓

## Audit 2 — the corrected test tests canon, not the implementation
Test `every_field_ref_points_at_payload_dword_zero`, type-104 leg (committed source read in full):
- Plant: `words: [d0, d1, d1, d1]` with d0=0x1111_2222, d1=0x3333_4444 — d0 now sits at words[0] = the canon word (entry+0xC).
- First assert: `*slot == 0x1111_2222` where slot comes from the row accessor. By construction under the OLD words[3] arm, *slot would read words[3]=d1=0x3333_4444 ≠ d0 → the first assert FAILS. The test therefore discriminates the canon word from the old wrong word. ✓
- Write/readback: *slot := 0x5A5A_5A5A, readback is a direct `v.timed.words[0]` (NOT field_at_0c, NOT payload_dword_at) → asserts the canon slot itself; neighbour asserts words[1], words[2], words[3] all still d1 → the write touched exactly words[0]. Plant, readback and neighbours are all entry-relative now; no shared payload-relative convention remains in this leg. ✓ Audit item 2.

## Audit 3 — doc comment accuracy
TimedValueData doc (new text): payload "inline after the entry's 0x0C header, so the list getter's entry-relative offset 0x0C is this payload's first word (words[0])"; "the payload word at offset 0x0C (words[3], see field_at_0c) sits at entry offset 0x18". Both statements match the binary layout derived in Audit 1 exactly (words[0]=entry+0xC; words[3]=entry+0xC+0xC=entry+0x18). field_at_0c itself is untouched and its own doc ("word at offset 0x0C of the payload" = words[3]) stays consistent. The planted_entry doc carries the same corrected basis. ✓ Audit item 3.

## Audit 4 — payload_dword_at no-arm claim: TRUE, and not a trace issue for line 277
- Claim verified: the full payload_dword_at match in the committed file (read in full, ~70 arms) contains NO ExtraTimedValue arm; type 104 falls to `_ => None` for every offset. The FIX lane's claim is accurate — there was no read-back words[3] arm to fix.
- Judgement (explicit reasoning): line 277's canon row is the MUT getter body 0x40aa10, whose entire trace is lookup → return entry+0xC as a mutable pointer. Its port surface is exactly the field_ref wrapper + payload_dword_mut chain audited above; payload_dword_at is never invoked on that path (the covering test's type-104 leg likewise reads words[0] directly, bypassing it). payload_dword_at is the READ-side value projection serving other rows' traces (the branched/value getters and the field_dword_or_zero helper) — whether type 104 needs a read arm is a question for those rows' audits, not for this row. Canon has no body in line 277's row that loads the dword by value, so the projection's absence changes no element of this row's trace. **Not a trace issue for line 277; does not block the re-point.** (Flagged for completeness only: if a future row's canon body loads [entry+0xC] by value for type 104, that row's audit must reckon with this None.)

## Audit 5 — naming grep
Added lines of the diff (20): 0 hits for FUN_/DAT_/Cls_/GlobalObjectO2, canon addresses (40aa10/41e8a0/40a4c0/0x40/0x41 patterns). The two `words[3]` mentions on added lines are legitimate content (the doc's payload-relative explanation; the neighbour assert), not naming violations. Clean. ✓

## Notes
- This RA is read-only and did not re-run cargo; the FIX lane's PC verify (cargo check clean; cargo test -p fo3_gamebryo_core 82 passed / 0 failed incl. every_field_ref_points_at_payload_dword_zero) is consistent with the source audited here, and the by-construction argument in Audit 2 shows the green test now discriminates the canon word.
- Scope respected: no other row re-audited; the other 31 rows' re-point to 49fef2a stands on the prior RA and is untouched by this verdict.
