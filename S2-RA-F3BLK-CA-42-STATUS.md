# S2-RA-F3BLK-CA-42 status — independent element re-audit of CA-42 (ledger-S026 lines 1028–1052)

- Lane: 2026-12-05 13:25–13:3x JST. READ-ONLY audit. No ledger edits, no code edits, no flips.
- Target: commit 6e81fb85f3b425a94ac1d37b54fb1d32077b854a on PC A:\Project\openfo3-s2-w05 (branch port/s2-w05) — PC HEAD verified == 6e81fb8, parent 97c173c (CA-41), tree clean (via ssh-pc.sh, 1 attempt, no failures).
- Evidence basis: VM exe copy ~/workspace/openfallout3/playercam-work/Fallout3.exe — MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane.
- PC committed files SHA-256 verified on the PC: setting_collection.rs 5cc75fc502716875b3cca04ff75786c90a1ed550bf3b65296bd2f3b8fa70bad8, lib.rs 9d68d9443681fd067e5192a483d704a171fe5b48bf5ade965d382a9ada35eba0 — both equal the implementation lane's recorded hashes AND equal the VM tree_new copies used for the aggregate checks below.
- Stages: [x] exe per-row re-audit [x] shared seams + 0x53-gate re-verify [x] aggregate prefix/counts [x] commit diff + naming grep [x] verdict.

## VERDICT: PASS — 25/25 rows

## Exe per-row re-audit (independent script audit_ra42.py; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; ledger VA == true entry on all 25, offset 0, chain VA = entry+0x20; all objects vtable 0x00db3a94; all 25 initializers share ONE identical 28-instruction normalized signature)

1. fCrimeGoldSteal 0x3f000000 (0.5) · 2. iCrimeGoldPickpocket 0x00000019 (25) · 3. iCrimeGoldTresspass 0x00000005 (5) · 4. iCrimeGoldStealHorse 0x00000019 (25) · 5. iCrimeGoldMinValue 0x0000000a (10) · 6. fCrimeDispAttack 0xc1200000 (−10.0) · 7. fCrimeDispMurder 0xc2480000 (−50.0) · 8. fCrimeDispSteal 0xbf000000 (−0.5) · 9. fCrimeDispPickpocket 0xc1c80000 (−25.0) · 10. fCrimeDispTresspass 0xc1a00000 (−20.0) · 11. fCrimeDispPersonal 0x40000000 (2.0) · 12. iCrimeDaysInPrisonMod 0x00000064 (100) · 13. fMaximumWind 0x43800000 (256.0) · 14. fStatsHealthStartMult 0x3f000000 (0.5) · 15. fStatsHealthLevelMult 0x3dcccccd · 16. fPCBaseMagickaMult 0x3f000000 (0.5) · 17. fNPCBaseMagickaMult 0x3e4ccccd · 18. fPCBaseHealthMult 0x40000000 (2.0) · 19. iTrainingSkills 0x00000005 (5) · 20. fTorchLightLevelMorning 0x3f19999a · 21. fTorchLightLevelNight 0x3f99999a · 22. fTorchLightLevelInterior 0x42200000 (40.0) · 23. fTrainingCostMult 0x3f800000 (1.0) · 24. fPersAdmireAggr 0xc0a00000 (−5.0) · 25. fPersAdmireConf 0x3f800000 (1.0).
- Objects 0x00f61478–0x00f61598 (stride 0xc), thunks 0x00d8eb70–0x00d8ecf0 (stride 0x10), entries 0x00cb8290–0x00cb8b90 (stride 0x60) — identity pinned per-row by VA reads from both push and thunk, never by stride.
- Misspellings byte-exact from exe .rdata (raw bytes checked): "Tresspass" (547265737370617373 = "Tresspass") in rows 3 and 10; the correct spelling "Trespass" appears NOWHERE in the exe name set or the committed added lines.

## DISCREPANCY (non-blocking, prose only): type split is 19 f32 / 6 i32 / 0 string-pointer — NOT 18/7
- The brief and the implementation status both state "18 f32 / 7 i32". My independent exe read counts name prefixes: 19 names start 'f' (0x66), 6 start 'i' (0x69), 0 start 's'. The i32 rows are exactly lines 1029, 1030, 1031, 1032, 1039, 1046 — six, not seven.
- Impact: NONE on the code. The port stores the raw 32-bit value slot (GameSetting::new(bits, name)); every committed entry's (name, bits) matches the exe exactly (see aggregate check), and the committed tail's prefix split is likewise 19/6. The 18/7 figure is a miscount in the implementation lane's prose (and inherited by the brief); no row is mistyped or misvalued. Recommend the parent correct the count in the chain record.

## Shared seams re-verified (equivalence-judged NON-BLOCKING per chain precedent)
- Buckets dword @0x00f4d614 = 401 re-read. Collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] → +4 = Register 0x00402ef0. ✓
- 0x53-gate RE-VERIFIED for this slice: destructor 0x00403170 at 0x004031ce is `cmp byte ptr [esi], 0x53` — gate branch taken only for names starting 0x53 ('S'). All 25 names here start 0x66 ('f') or 0x69 ('i') — branch binary-proven never taken for this slice's name set. ✓ (Destructor vtable shell = S001 現代化層 per precedent; TLS heap-context / atexit→LIFO / alloc-failure seams unchanged, covered by the single shared 28-instruction signature.)

## Aggregate / commit checks
- Counts 1,025 → 1,050: declared `[fn(); 1050]`, parsed 1,050 initializer entries, 1,050 resolved, 1,050 distinct, 0 unresolved; header updated to 1,050 件 / 42 ブロック; registered_count assert 1050.
- Prefix: CA-42 initializer-fn list's first 1,025 entries are EXACTLY the CA-41 list, and the resolved (name, bits) sequences agree on all 1,025 pairs. Full-file diff CA-41→CA-42: only 4 deleted lines in setting_collection.rs (2 header count lines, `[fn(); 1025]`, registered_count 1025) and 1 in lib.rs (FORTY_SECOND_BLOCK_SETTINGS appended to the export list) — no existing entry line touched, so the first 1,025 entries are an exact prefix in the strongest sense. Totals: 300 insertions / 5 deletions across 2 files, matching the commit record.
- New 25 entries (resolved init-fn → static → (name, bits)) match exe (name+bits) in exe VA order; FORTY_SECOND_BLOCK_SETTINGS order == tail order.
- Naming grep over all 300 added lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2/f3m_; zero numeric canon addresses (only the word アドレス順 in comments); zero stray hex literals outside GameSetting value bits / test expected (name, bits) pairs.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca42/ (audit_ra42.py, audit_out.txt, exe_rows.json, aggregate_ra42.py, added_lines.txt).
