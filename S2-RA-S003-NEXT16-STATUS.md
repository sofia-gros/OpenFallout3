# S2-RA-S003-NEXT16 re-audit status — COMPLETE

- VM-only re-audit, no ledger flips, no PC builds/tests.
- Commit verified on PC: 269506fed69ffda5a35becb29af75c5953ef3dd3 on port/s2-w01 (parent 05dd338).
- Code obtained via single PC git archive tar; SHA-256 1e6e6a9303ff41927ec554f462a17451c11326526b5beaa0129a51098748c0b6 matched PC-computed hash; extracted crates/fo3_esm/src/component_forms.rs (1038 lines) + lib.rs registration (`pub mod component_forms;` line 14).
- Every row independently disassembled from VM copy of Fallout3.exe with objdump.

## Per-row verdicts (all element-level, binary-arbitrated)
- 0044e5c0 PASS — ptrs +4/+8, each non-null -> writer with tag 0x4d414e59 then 0x4d414e5a and dword at item+0x0c; port exact.
- 0044e600 PASS — cast 0xf4627c; non-null -> copy dwords +4 then +8.
- 0044e640 PASS — null cast -> true; either dword differs -> true; both equal -> false.
- 0044e800 PASS — vtable 0xdbb8fc not carried; dwords +4/+8 = 0.
- 0044e830 PASS — object at +4 non-null -> writer tag 0x4c504552, dword at object+0x0c.
- 0044e850 PASS — id at +4, zero -> return; owner non-null -> source call with -1, owner null -> source 0; in-place fixup; lookup+cast (0xf49948); result stored at +4 even on failure. Format strings read byte-exact from exe at 0xdbb9b8/0xdbb968/0xdbb920, match port verbatim incl. arg order (id first; then name via vtable+0x130, or owner dword +0x0c, or no 2nd arg for unknown owner). Report uses the fixed-up id, as in binary.
- 0044e920 PASS — cast 0xf49d4c; copy dword +4 only.
- 0044e950 PASS — same cast; null -> differs true; dword +4 compare.
- 0044e990 PASS — vtable 0xdbba08 not carried; dword +4 = 0.
- 0044e9b0 PASS — owner ptr at +4 null -> false; chain head embedded at owner+0x18, item at node+0, next at node+4, head node checked first; port token walk equivalent.
- 0044e9e0 PASS — form/container null -> false; identity -> true (before kind); kind byte at container+4: 0x18 -> sub-object +0x15c, 0x28 -> +0xbc, other -> false.
- 0044ea30 PASS — dword +4 = 0, WORD +8 = 0xff (66 c7 41 08 ff 00); port u16 0xff exact.
- 0044ea40 PASS — cast 0xf49d84; copy dword +4, WORD +8.
- 0044ea80 PASS — null cast -> true; dword +4 then WORD +8 compare.
- 0044ec00 PASS — vtable 0xdbbb6c not carried; dword +4 = 0, WORD +8 = 0xff.
- 0044ec20 PASS — 38 entries (cmp 0x26), non-null -> vtable slot +0x00.
- 0044ec40 PASS — same loop, slot +0x04.
- 0044ec70 PASS — source null -> nothing; both non-null -> slot +0x08 with source entry arg.
- 0044ecb0 PASS — other null -> true; this non-null -> slot +0x0c call with other entry (called even when other entry is 0); this null -> other non-null -> true; all pass -> false.
- 0044ed00 PASS — memset(this,0,0x98); port [0;38] exact.
- 0044ed20 PASS — see special attention.
- 0044f0c0 PASS — bswap u32 +0x00, word swaps +0x04..+0x0e step 2, bswap u32 +0x10, word swaps +0x14/+0x16; order exact.
- 0044f130 PASS — bswap dword at +0 in place.
- 0044f250 PASS — unsigned index > 15 (cmp 0xf/ja) -> true; else 16-bit shl dx,cl (dx=1) test vs WORD at +0x1a; port 1u16<<index exact.
- 0044f290 PASS — WORD arg stored at +0x1a (66 89 41 1a); port u16 store exact.
- 0044f470 PASS — dword +0x28 |= value.
- 0044f480 PASS — dword +0x28 &= ~value (not+and in binary).

## Special attention: 0044ed20
Independently re-derived: memset 0x98; form at +0; 37 cast stores in order +0x04,+0x0c,+0x10,+0x14,+0x18,+0x1c,+0x20,+0x24,+0x28,+0x2c,+0x30,+0x34,+0x38,+0x3c,+0x40,+0x44,+0x48,+0x4c,+0x50,+0x54,+0x58,+0x5c,+0x60,+0x08,+0x64,+0x68,+0x6c,+0x70,+0x74,+0x78,+0x7c,+0x80,+0x84,+0x88,+0x8c,+0x90,+0x94. The +0x08 store IS the 24th cast store. Port CAST_STORE_SLOTS [1,3,4,...,24,2,25,...,37] matches slot-for-slot. Fixed test assertions all canon-derived and correct: slots[1]=100 (cast 1), slots[3]=101 (cast 2), slots[24]=122 (cast 23), slots[2]=123 (cast 24), slots[25]=124 (cast 25), slots[37]=136 (cast 37); closing multiset check now sorts BOTH sides (expected.sort_unstable() present) — the f268e7f failure was the unsorted-expectation harness bug, not the implementation.

## Seam judgements (record §Seams 1-7)
1. Casts as Option — NON-BLOCKING: null-cast branches (no-copy / differs-true) preserved in every cast row.
2. e5c0/e830 form modelled as Option<u32> ID at +0x0c — NON-BLOCKING: null check + written value are the binary's exact observable elements.
3. e850 RepairListResolveHost — NON-BLOCKING: call order, -1 selector, in-place fixup, store-on-failure, three report variants all verified; owner_has_name models the binary name-pointer null test.
4. e9b0/e9e0 chain as token Vec + kind dispatch — NON-BLOCKING: head/next/item offsets and +0x15c/+0xbc verified; walk semantics identical.
5. ec20-ecb0 virtuals as closures — NON-BLOCKING: slots +0x00/+0x04/+0x08/+0x0c and ecb0 call-on-empty-other verified.
6. ed20 cast values array + store table — NON-BLOCKING: store order independently re-derived.
7. ea30/ec00 sharing SentinelWordComponent — NON-BLOCKING: identical canon field state; vtables not carried per e800/e990 precedent.

## Naming grep
Zero matches for decompiler identifiers / canon addresses (FUN_|Stub|DAT_|param_|unk|0044e|0044f) in component_forms.rs.

## Counts
PASS 27 / NOT-PASS 0. Flip-ready: all 27 rows.
