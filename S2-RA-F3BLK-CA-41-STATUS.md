# S2-RA-F3BLK-CA-41 status — independent element re-audit of CA-41 (ledger-S026 lines 1003–1027)

- Lane: 2026-12-05 13:19–13:2x JST. READ-ONLY audit. No ledger edits, no code edits, no flips.
- Target: commit 97c173c4d773ae4e981c7f51c877674dd7969272 on PC A:\Project\openfo3-s2-w05 (branch port/s2-w05), stacked on CA-40 0ad4869 — PC HEAD verified == 97c173c, parent 0ad4869, tree clean.
- Evidence basis: VM exe copy ~/workspace/openfallout3/playercam-work/Fallout3.exe — MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane.
- PC committed files fetched and SHA-256 verified: setting_collection.rs 72f6bd148a2e64970103ec09a7686e19cf778f8ee8d84347f59a026c694054ea, lib.rs 0a4ac633e7440a35e9681899efbc73839c1683b2293fb384019c62950005eeb7 — both equal the implementation lane's recorded committed hashes.
- Stages: [x] exe per-row re-audit [x] shared seams + 0x53-gate re-verify [x] aggregate prefix/counts [x] PC commit diff + naming grep [x] verdict.

## VERDICT: PASS — 25/25 rows

## Exe per-row re-audit (independent; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; ledger VA == true entry, offset 0 on all 25, chain VA = entry+0x20)

All 25 rows match the implementation table EXACTLY (name byte-exact from exe .rdata, value bits, object VA, thunk VA):
1. fBarterHaggleCurve 0x3f800000 · 2. fBarterDispositionMod 0x3c23d70a · 3. iBarterDispositionPenalty 0xffffffff (i32 −1) · 4. iPerkExtraBarterGoldMaster 0x000000c8 (200) · 5. fPerkAthleticsNoviceFatigueMult 0x3f800000 · 6. fPerkAthleticsApprenticeFatigueMult 0x3f400000 · 7. fPerkAthleticsJourneymanFatigueMult 0x3f000000 · 8. fPerkAthleticsExpertFatigueMult 0x3e800000 · 9. fPerkAthleticsMasterFatigueMult 0x00000000 · 10. iLevelUpSkillCount 0x0000000a · 11–14. iLevelUp01–04Mult 0x00000002 · 15–17. iLevelUp05–07Mult 0x00000003 · 18–19. iLevelUp08–09Mult 0x00000004 · 20. iLevelUp10Mult 0x00000005 · 21. fSkillUseSpecMult 0x3f400000 · 22. fSkillUseMajorMult 0x3f400000 · 23. fSkillUseMinorMult 0x3fa00000 · 24. iCrimeGoldAttack 0x00000028 (40) · 25. iCrimeGoldMurder 0x000003e8 (1000).
- Type split confirmed: 10 f32 (all f-prefixed) / 15 i32 (all i-prefixed) / 0 string-pointer — matches brief and implementation record.
- All 25 initializers share ONE identical 28-instruction normalized signature (distinct sigs = 1). Objects 0x00f6134c–0x00f6146c stride 0xc, thunks 0x00d8e9e0–0x00d8eb60 stride 0x10, initializer stride 0x60 — identity pinned per-row by VA reads, not stride.
- Frontier row 1028 independently re-verified: fCrimeGoldSteal, obj 0x00f61478, bits 0x3f000000, thunk 0x00d8eb70, ledger VA 0x00cb8290 == exe entry — matches the implementation lane's next-frontier note, NOT implemented.

## Shared seams re-verified (equivalence-judged NON-BLOCKING per chain precedent)
- Object vtable 0x00db3a94 on all 25 objects. Buckets dword @0x00f4d614 = 401 re-read. Collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] → +4 = Register 0x00402ef0. ✓
- 0x53-gate RE-VERIFIED in destructor 0x00403170: at 0x004031ce `cmp byte ptr [esi], 0x53; jne 0x4031de` — the 0x86ba60 cleanup call is taken only when the name's first byte == 0x53 ('S'). All 25 names in this slice start 0x66 ('f') or 0x69 ('i') — gate branch binary-proven never taken for this slice's name set. ✓ (Destructor vtable shell remains S001 現代化層 per precedent.)

## Aggregate / commit checks
- Counts 1,000 → 1,025: declared `[fn(); 1025]`, parsed 1,025 initializer entries, 1,025 distinct; header updated to 1,025 件 / 41 ブロック; registered_count assert 1025.
- Prefix: initializer-fn sequence of CA-41[:1000] == CA-40 exactly; full-file diff CA-40→CA-41 has only 4 deleted lines in setting_collection.rs (the two header count lines, `[fn(); 1000]`, `registered_count(), 1000`) and 1 in lib.rs (export list, FORTY_FIRST_BLOCK_SETTINGS appended) — no existing entry line touched, so the first 1,000 entries are an exact prefix in the strongest sense.
- New 25 entries (resolved via init-fn → static → (name, bits)) match exe (name+bits) in exe VA order; FORTY_FIRST_BLOCK_SETTINGS order == tail order.
- Naming grep over all 300 added lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2, zero canon VA literals, zero stray hex literals outside GameSetting value bits.
- PC git diff stat reconfirmed by file-level diff: 300 insertions / 5 deletions across the 2 files, matching the commit record.
- Note: 48 aggregate entries (pre-CA-41 string/other-form settings) resolve through a different static declaration form and were compared by init-fn identity + untouched-line diff, not by the (name,bits) static parse — they are byte-untouched by this commit, so this does not affect the slice verdict.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca41/ (audit_ra41.py, audit_out.txt, exe_rows.json, sc_head.rs, lib_head.rs).
