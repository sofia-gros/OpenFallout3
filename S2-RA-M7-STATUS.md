# S2-RA-M7 — independent re-audit of 5 M7 runtime destructors @ 31e065d
VM-only, read-only. COMPLETE 2026-12-06.

## Grounding
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (p12-3-scratch/Fallout3.exe).
- Port files fetched from PC worktree A:\Project\openfo3-s2-w90 @ HEAD 31e065d (clean status);
  after LF-normalisation git hash-object matches PC blobs exactly:
  ni_runtime_dtors.rs 2d22bc1b06072242c1e7d496bd326fce591ace23,
  bhk_runtime_dtors.rs 9ee1132814f3d280175b33a8fa828505f58f10cb.
  Commit stat +998 / +469 matches brief.
- Own objdump disassembly of all 5 bodies + 0x8f7ef0 + bases 0x825830/0xac4950/0x90c430/0x910d50
  in step2-scratch-ra-m7/disasm/. Own RTTI walk (vtable->COL->TD):
  0xe8d0e4=.?AVBSStripPSysData@@, 0xe22014=.?AVNiTimeController@@, 0xdff91c=.?AVNiSkinInstance@@,
  0xe7ba74=.?AVbhkConvexListShape@@, 0xe7b11c=.?AVbhkMoppBvTreeShape@@, 0xdb7764=.?AVNiRefObject@@.

## Verdicts — all PASS
- G072 ledger-G072.tsv 00ac54f0 BSStripPSysData: PASS. Canon: movzx WORD [edi+8] BEFORE
  store 0xe8d0e4; jbe gate; loop reloads [edi+0x7c] per iteration (and again for the zero
  store), entry [eax+esi] esi+=0x20, NiFree 0x89e890 UNGATED, zero store after each free;
  final NiFree([edi+0x7c]) unconditional; NO zero store to +0x7c; jmp 0xac4950. Port matches
  element-for-element; strip_count_0x08 is u16 (no widened load); stride 0x20.
- G345 ledger-G345.tsv 00837e80 NiTimeController: PASS. Canon: reset 0xe22014 first, then
  checked decref of +0x30 (null gate, InterlockedDecrement via [0xd9b064] on ptr+4, zero ->
  vtable[+0x04] call), no zero store, jmp 0x825830. NO barrier instruction in the body —
  the ledger _ReadWriteBarrier is a no-code intrinsic; port models no barrier step and
  documents that. Port matches.
- G059 ledger-G059.tsv 0084c290 NiSkinInstance: PASS. Canon: [esi+0x14] loaded BEFORE reset
  0xdff91c; NiFree unconditional; purge via global [0x108f048] vtable+0x104 AFTER the free,
  BEFORE decrefs; checked decref +0x0c THEN +0x08; +0x10 untouched; no zero stores;
  jmp 0x825830. Port matches; absent-renderer (None purge) skips only the purge.
- G349 ledger-G349.tsv 00952240 bhkConvexListShape: PASS (port follows the BINARY, not the
  known-wrong ledger f6). Canon: reset 0xe7ba74; call 0x8f7ef0 DIRECTLY (no unk08 wrapper);
  plain sub [0x1169268],1 (NOT DAT_01268f74); call base 0x90c430. Port: destroy_havok_shape
  with 0xe7ba74, shared teardown, plain wrapping decrement, base hook = existing
  destroy_bhk_convex_shape (canon base resets 0xdcdfec — matches port base table word).
- G027 ledger-G027.tsv 0094d410 bhkMoppBvTreeShape: PASS. Canon: reset 0xe7b11c; call
  0x8f7ef0; plain sub [0x1169204],1; call base 0x910d50. Port matches; base hook = existing
  destroy_bhk_bv_tree_shape (canon base resets 0xde6ebc — matches).
- Shared teardown 0x8f7ef0 contract verified in canon and port: gated vtable+0x8c call
  arg 0 iff [+0x08]!=0, then unconditional vtable+0xa4 call arg 1.
- NO zero stores in any Ni body — verified in canon disassembly and in port code/tests.
- Naming: grep finds no FUN_/DAT_/Cls_/??1 identifiers in either file.

## Tests
- New tests enumerated: core +15 (strip 5, time 4, skin 6), nif +6 = 21, as claimed.
  Crate totals 501/172 NOT re-run in this read-only VM audit.
- Pinned observably: per-entry ungated NiFree incl. null slot; zero-after-free interleave;
  count==0 -> array-free only; null array still freed; decref to-zero vs non-zero for
  G345 and both G059 slots; null-slot decref skip; purge position and absent-renderer
  skip-only-purge; +0x10 untouched; bhk counter wrap at zero (both rows, -> u32::MAX);
  bhk [+0x08]==0 gate off (empty-state tests) and on (live tests); extent pins
  0x90/0x34/0x34/0x14/0x14; bhk composition tests wire the REAL base destroys and pin the
  nested trace (base table words dcdfec/de6ebc, base teardown, base counter 7->6, base's
  own base last) — genuine composition pins, bases called not modified.

## Test-pin caveats (not impl divergences)
1. G072 mutating-free pin (count -> 99): proves the walk runs a SNAPSHOT copy (a live
   re-read would run 99) and that the reset precedes the first free (recorded
   table=e8d0e4). It does NOT by itself distinguish load-before-reset from
   load-after-reset: the reset writes only the vtable word, so a post-reset load would
   snapshot the same 3. That ordering is in principle unpinnable by any hook test —
   canon has no observable effect between the load (ac54f4) and the reset store (ac54fd).
   The impl source itself does load before reset (let strip_count = ...; then
   state.vtable = ...), so the element is satisfied by code inspection; only the test
   comment's claim ("proving ... before the table word was restored") overstates the pin.
   Same shape for G059's skin_mutating_ni_free pin: proves load-before-free/snapshot and
   reset-before-free, not load-vs-reset order in isolation; impl source loads first.
2. bhk counter ADDRESSES (0x1169268/0x1169204) are carried as code comments; the counter
   is a caller-supplied &mut u32 in the port's abstraction (landed R4 pattern), so the
   address identity is not unit-test-pinnable inside the module. The decrement's form
   (plain, unconditional, wrapping) IS pinned. Not listed as "unpinnable" in the code —
   recorded here per the test-pin gate.
