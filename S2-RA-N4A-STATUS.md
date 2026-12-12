# S2-RA-N4A — independent re-audit STATUS
Target commit 2a90c7c branch port/s2-w99 parent b16892b. COMPLETE.

## Verdicts
- A-1 G345:38 0082a780 NiTStringTemplateMap<u16>: PASS
- A-2 G345:351 00402420 NiTMap<Setting>: PASS (F-N4-1 confirmed: 0x6bd950 TWICE)
- A-3 G348:190 00447be0 NiTMap<TESFile>: PASS (F-N4-1 confirmed)
- A-4 S024:240 00beb5a0 NiTStringTemplateMap<i32>: PASS
- A-5 S024:415 00bfcd20 XML storage: PASS
- A-6 S024:416 00bfce40 tile-build storage: PASS
- Seam extension (§0, NiSequence): PASS (production body unchanged in substance)
- Ledgers: all 6 rows still field5 == 関数がない未実装 (verified anchored VA+line).
- Blobs verified: ni_map_dtors_full.rs == blob a2d8a2f3, lib_new == 1076165f, ni_runtime_new == cb6ce5ab (git ls-tree 2a90c7c). Parent runtime w93src == a10e8dc8 (b16892b).
- Identifier scan: no FUN_/DAT_/param_/Cls_ in added code.
- Binary: own objdump, MD5 cca1519163124089e768cfe336c416a5 verified. Dumps in step2-scratch-ra-n4a/dis_*.txt.

## Notes / discrepancies in impl record (non-blocking, not code divergences)
1. Impl status claims "8 pre-existing NiSequence tests / filtered sequence_ = 9 passed". Tree count: 6 pre-existing sequence_ tests (77 #[test] in file -> 78, +1 new seam test = 7 sequence_ tests total; 7 destroy_ni_sequence call sites). All 6 pre-existing tests' assertions unchanged in substance (only :idx=N suffix on map_step expectations in 3 of them, per git diff). The 555->580 total (+25 = 24 map + 1 seam) is consistent.
2. Walk load order: binary loads key [node+4] before next [node+0] (e.g. 82a7a4 before 82a7a7); port saves next first then reads key. Two independent loads, no side effect between them; freed-key order (the observable trace) identical. Not a divergence.
