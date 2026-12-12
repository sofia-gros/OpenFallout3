# S2-REPAIR-ROUND6 — STATUS: COMPLETE (23 rows edited, 2 items verified already-correct/no-action, 1 status-only)

Lane: S2-REPAIR-ROUND6 (VM, LEDGER TEXT ONLY — no verdict/field-5 changes, no port code).
Date: 2026-12-06. No execution-risk flags encountered.
Scratch: step2-scratch-repair-round6/ (census.py, apply.py, disasm.sh, disasm/*.txt, pre/post-census.json).
Backups: audit/chunks/ledger-*.tsv.bak-repair-round6 ×16 files, made BEFORE editing.

## Method
- Binary: p12-3-scratch/Fallout3.exe MD5 = cca1519163124089e768cfe336c416a5 — VERIFIED before use.
- Every queued item: evidence source read first, then the row-VA body re-disassembled by THIS lane
  with objdump (Intel syntax; body sizes from f3_decomp build/units.json, all matched the prep SPECs).
  All proposed repairs were SUPPORTED by the binary — no queue-vs-binary disagreements found.
- Rows located by anchored grep '^<VA>\t' (ROW-REFERENCE GATE); each VA occurs exactly once per ledger.
- Edits touch field 6 (trace) only, except one field-8 annotation (S024 Tile::Extra). Field 5 and all
  other fields asserted byte-identical in apply.py; every edited row keeps exactly 8 fields.

## Census proof (own recount from raw records, all 435 ledger-*.tsv)
- Pre:  81,862 rows — 現代化層 51,107 / 関数がない未実装 22,946 / 合格 5,936 / 関数あるが中身が違う 654 /
  データ差異 286 / 移植側にのみ存在 238 / SPLIT-FOLDED 226 / PASS 19 / NOT-YET-READ 4 / (no f5) 11 / header 435.
- Post: IDENTICAL in every class and in total (81,862). Per-file f5 counts: zero diffs in all 435 files.
- Line counts: unchanged in all 16 edited files (wc -l vs .bak-repair-round6).
- Diff audit vs backups: changed lines == exactly the 23 target rows (G345 ×3, S021 ×5, G348 ×2,
  G349 ×2, 11 files ×1); fields 1–5 and 7 byte-identical everywhere; field 8 differs only in
  ledger-S024 (the designed Tile::Extra annotation). No other ledger file was touched.

## Per-item log (evidence → binary re-verification → edit)

1. **F-N3-1** (G344:352, 008b7e30 NiPathInterpolator) — N3-PREP SPEC §9 read. Own disasm (157 B):
   vtable 0xe2dc84; checked decrefs [+0x18]/[+0x1c] with zero stores inside the non-null branches;
   NiFree([+0x20]); two dead re-decrefs; TAIL JMP 0x8b6c10; NO 0xaa10f0 anywhere. → f6 REPLACED.
2. **F-N3-2** (G345:91, 008c3cb0 NiPathController) — same shape at +0x40/+0x44/+0x48, vtable
   0xe2f3a4, TAIL JMP 0x837e80; none of the trace's Clear/Release/FUN_00a6d290 calls exist. → f6 REPLACED.
3. **F-N3-3** (G258:16, 009878e0 hkpSimpleConstraintContactMgr) — own disasm (82 B): vtable 0xe7d804;
   gated CALL 0x9264b0([+0x0c], this+0x44, 1); zeros +0x58/+0x5c/+0x50; CALL 0x97a090(this+0x44);
   CALL 0x987c10(this+0x14); final store 0xdcc494. Ledger trace narrated the sibling (DAT_010cc984 etc.). → f6 REPLACED.
4. **F-N3-4** (G345:312, 0085d030 NiScreenGeometryData) — own disasm (185 B) incl. loop detail:
   bounds step (i>=count → word[+0x6a]=i+1; else entry!=0 → word[+0x6c]-=1), slot zeroed, three
   mem-frees of entry +0x08/+0x0c/+0x10, ONE call 0x8ac980 (mgr [0x1090848]); then 0x555790(this+0x60,0),
   store 0xe2537c, NiFree([+0x64]), JMP 0x845fe0. No FUN_00aa4060, no FindOrAdd. → f6 REPLACED.
5. **F-N3-5 / F-1** (S021:284, 00aade20 BSPortal) — own disasm (138 B): CALL 0xa9dcf0 FIRST; store
   0xdbee5c; zero [+0x104]; dead checked decref [+0x104]; no base call. → f6 REPLACED (was RefPtr helper text).
6. **F-N3-9** (S021:372, 00ab4500 BSPortalGraph) — own disasm (438 B) matches N3-PREP §7 F-3 element
   list (list teardowns, two checked decrefs + dead re-runs, @+0x68 array teardown, @+0x3c string-array
   teardown via 0xc00799/0x424aa0, inlined NiRefObject base store 0xdb7764 + InterlockedDecrement
   [0x108ed80]). → f6 REPLACED (was one line "ShutdownTask(this)").
7. **F-N3-7** (G237:2, 009d6380 hkpStorageMeshShape) — own disasm (132 B): tables 0xe7fd70/+0x10
   0xe7fd4c; per-element hk word-ref release (gate +0x04, dec +0x06, call vtable[+0x00] arg 1, no null
   gate); hkArray free via 0x8f6d90 tag 0x17; JMP 0x9d6c00. → f6 REPLACED (was per-element Release()).
8. **F-N3-8** (S021:134, 00aa6c20 BSNodeReferences) — own disasm (142 B): per-slot zero loop,
   word stores +0x12/+0x14, [+0x08]=0xdffc4c, NiFree([+0x0c]), tail CALL 0x825830. → f6 REPLACED/expanded.
9. **S021:29 trace omissions** (00aa2220 BSMultiBoundRoom; from STEP2 record of N3 RA flags) — own
   disasm (274 B): trio → hkArray teardown @+0xdc #1 → owned +0xcc (0xaa8280 + mem-free + zero) →
   teardown #2 (store 0xe894a0) → reversed trio → CALL 0xaaa120. → f6 APPENDED with teardown #2,
   the reversed trio and the base call, plus a note expanding the "lights.Clear()" element as teardown #1.
10. **F-2** (G349:349, 009dd850 bhkGenericConstraint) — NEXT-PREP SPEC §2/§5 read. Own disasm (98 B):
    vtable 0xe7ad2c; CALL 0x8f7ef0 direct; `sub dword [0x11697b4],1` at 0x9dd88b; CALL 0x8fbad0.
    → f6 REPLACED (counter DAT_01268f80 → 0x11697b4; phantom FUN_00c876a0 removed).
11. **F-3** (G266:5, 0095a640 hkpRagdollConstraintData) — NEXT-PREP §3 read. Own disasm (75 B):
    vtable 0xe7c094; 4-slot loop at +0xe0+4i with hk word-ref release; final store 0xdcc494.
    → f6 REPLACED (was a RemoveReference() helper narrative).
12. **E-M7-1** (G349:318, 00952240 bhkConvexListShape) — M7-PREP SPEC §1/§3 read. Own disasm (98 B):
    vtable 0xe7ba74; CALL 0x8f7ef0 direct (no unk08 wrapper); sub [0x1169268]; CALL 0x90c430. → f6 REPLACED.
13. **E-M7-2** (G027:189, 0094d410 bhkMoppBvTreeShape) — own disasm (98 B): vtable 0xe7b11c;
    CALL 0x8f7ef0; sub [0x1169204] (trace's DAT_01169204 was already the true VA); CALL 0x910d50.
    → f6 REPLACED (reset + base call added).
14. **F-N4-1** (G345:351 00402420 + G348:190 00447be0, NiTMap) — N4-PREP §2 A-2/A-3 read. Own disasm
    (109 B each): own table store → CALL 0x6bd950 → base table store → CALL 0x6bd950 again →
    NiFree([+0x08]). → both f6 REPLACED (was a single "CALL RemoveAll()").
15. **F-N4-2** (S010:339, 00575420 SettingT<BlendSettingCollection>) — N4-PREP §3 B-2 read. Own
    disasm (184 B): vtable 0xde7728; lazy manager creation (alloc 0x114 via 0x86b930, field/table
    init, manager vtable 0xde76f4, global 0x1072b18); CALL mgr->vtable[+0x08]; store base 0xdb389c;
    'S' gate (cmp byte [s],0x53) → mem-free. → f6 REPLACED.
16. **F-N4-3** (S021:77, 00aa4800 BSTaskManager<long long>) — own disasm (151 B): vtable 0xe8968c;
    loop count [+0x28], items [+0x2c], scalar-delete vtable[+0x00] arg 1; mem-free [+0x2c] and [+0x30];
    tail CALL 0xaa4780. → f6 REPLACED (names m_uCount4c/m_ppItems50/m_p54 corrected to offsets; base call added).
17. **F-N4-4** (G014:234, 005f38c0 BSScrapArray<CrossedTriangle>, D-SEH) — own disasm (133 B):
    call through slot [0xe0215c] (own table 0xe02154 +0x08 — a slot address, not a function);
    zero stores +0x04,+0x0c,+0x08; base store 0xe02100; second (dead) teardown via [0xe02108].
    → f6 REPLACED (slot-as-function and zero-store order corrected; second teardown added).
18. **F-N4-5** (S024:236, 00beb270 Tile::Extra) — N4-PREP §7 F-5 read. Own disasm (164 B): vtable
    0xea9614; owner [+0x0c] branch (CALL 0xbea8d0 arg [[+0x10]+0x18] → [owner+0x28]; checked decref
    [owner+0x2c] + zero); zero [+0x0c]; tail CALL 0x845a20. → f6 REPLACED (was RefPtr operator= text)
    + field-8 annotation appended noting the correction (f2 left unchanged per the standing
    round-2 convention; the correction is carried in f6/f8).
19. **F-N4-6** (S002:362, 004307f0 LockFreeStringMapIterator) — N4-PREP §8b read. Own disasm (745 B)
    spot-verified: CALL 0x42fe30 first; iterator steps 0x6080e0; model teardown 0x425030; predicate
    0x54b840 in map #2's filtered pass; log calls 0x887da0 ×2. NOTE: the live trace already narrates
    both maps' passes and lists the 11 deletes in the binary's member order — the flag's "first-map
    only" wording is stronger than the live text; the real defects are the ungated/plain-delete
    wording and the omitted prologue/count-query. → f6 APPENDED with a bracketed correction segment
    (gated scalar-deletes vtable[+0x00] arg 1 in member order +0x00/+0x04/+0x1c/+0x18/+0x14/+0x10/
    +0x08/+0x0c/+0x28/+0x20/+0x24; 0x42fe30 prologue; vtable[+0x40] count query; 0x425030 teardown).
    Row remains HELD for its model pass, as before.
20. **F-N4-7** (S013:181, 00608ff0 LockFreeMap) — N4-PREP §6 E-1 + RA-N4E arbitration read. Own
    disasm (122 B): vtable 0xe0282c; CALL 0x4312c0(this,1); mem-free [+0x0c]; mem-free [+0x04];
    base store 0xdb7758. Binary order = impl's favour, as arbitrated. → f6 REPLACED (was "buckets first").
21. **F-N5-1** (G348:6, 004c0950 LoadedReferenceMap) — N5-PREP SPEC flag read. Own disasm (91 B):
    vtable store 0xdcb994; CALL 0x6bd950 FIRST (0x4c0986); CALL 0x4c08a0 SECOND (0x4c0995). (N5-PREP
    SPEC §3's summary line listed the reverse order; the binary and RA-N5C agree on 6bd950 → 4c08a0.)
    → f6 REPLACED (was "SIG FUN_00c88930 … CALL Release()"). f2's sibling symbol left per convention.
22. **F-N5-2** — census annotation only, as briefed: the misc/ungrouped group count is **38, not 37**
    (N5-PREP SPEC flag F-N5-2; NEXT-PREP §1 accounting error). No ledger text states the wrong
    count, so NO ledger edit; recorded here as the queue requires.
23. **F-N6-1** (G015:20, 006421e0 HackingMenu) — N6-PREP SPEC §164 flag read. Own disasm spot-check
    (602 B): body carries HackingMenu's member/list hooks and CALL 0xbfd0f0; RTTI owner
    .?AVHackingMenu@@ per N6-PREP. → f6 header segment "SIG Menu::~Menu()" → "SIG HackingMenu::~HackingMenu()"
    + appended correction note. Trace elements otherwise unchanged (N6-PREP found no other defect).
24. **G019 DetectList name↔offset table** (G019:23, 00743580 HighProcess) — the round-5 gap. Own
    disasm: the four head drains occur in the order [+0x254] → [+0x260] → [+0x264] → [+0x258]
    (loads at 0x743675 / 0x7436bf / 0x74370f / 0x74375f). The trace's drain order (detected,
    threadDetect, tempDetect, detecting) matches the binary order, so the positional mapping is
    detected=+0x254, threadDetect=+0x260, tempDetect=+0x264, detecting=+0x258. → the four drain
    blocks in f6 annotated with their offsets + a name↔offset table note appended to f6.
    (Mapping is positional, trace-order = binary-order; flagged here for coordinator awareness.)
25. **G060 items — NO EDIT (already repaired in round 1)** — REPAIR-PREP A13/A14 prescribed exactly
    these edits and S2-REPAIR-APPLY-STATUS records them applied. Verified in the live rows:
    G060:97 (008b19a0) f6 now places the item loop inside the !(flags&1) block for the ≥0x0a010070
    regime and carries the item-internal priority version-gate note; G060:98 (008b1ee0) f6 now reads
    "WriteBytes array-size byte at +0xd (m_ucArraySize)" with the following fields at +0x0e…. Own
    disasm of 008b1ee0 (447 B) is consistent with the RA-T3-2 verified description (+0xd array-size
    byte, threshold, flags&1 early return, +0xe/+0xf/+0x10/+0x11 bytes). Re-applying would duplicate
    the round-1 repair.
26. **00abbc00 follow-through — NO EDIT (annotation verified complete/accurate)** — own disasm of
    00abbc00 (22 B): push stream; CALL 0x8d0e00 (NiPSysModifierCtlr::LoadBinary); CALL 0x82b560
    (ResetStreamState); ret 4 — exactly what G072:66's field-6 trace and field-8 [REPAIR ROUND-2]
    annotation state (incl. vtable 0x00e8c224 slot +0x4c as the only exe reference, per the round-2
    gate). G349:174 carries the matching cross-reference annotation. Nothing to complete.

## Out of scope — confirmed untouched
- The 4 Load/SaveBinary Tier-2 marker rows (00eb5410 / 00c2cf90 / 00c430d0 / 008f7ea0): not edited.
- The uncovered BSMultiBoundNode::LoadBinary body at 00aaa050 needing a NEW audit row: not created
  (G072:548 already carries a BSMultiBoundNode::LoadBinary row keyed 0x00aaa050 from round 1 group D;
  whether further coverage is needed is a coordinator decision, not this lane's).
- STEP2-STATUS.md: not edited.

## Summary
23 rows edited across 16 ledgers (20 full f6 replacements — one of them, S024 Tile::Extra, also
carries a field-8 annotation — plus 2 f6 appends, 1 f6 header correction and 1 f6 offset-annotation
set, the latter two with appended notes); 2 queue items verified
already-correct (G060 pair, 00abbc00); 1 item status-only (F-N5-2). Zero verdict changes —
before/after field-5 census identical (81,862 rows).
