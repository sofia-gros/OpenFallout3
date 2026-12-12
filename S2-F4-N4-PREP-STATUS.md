# S2-F4-N4-PREP — STATUS
Lane: design pass (prep) over F4 remainder smaller groups (42 rows). READ-ONLY, VM-only. COMPLETE.
Exe MD5 verified: cca1519163124089e768cfe336c416a5.
## Checklist
- [x] Census: 42/42 rows re-verified anchored grep — all still 関数がない未実装, 0 line drift, 0 state changes
- [x] Disassembly dumps for all 29 code rows (scratch/disasm/, 29 files)
- [x] Element designs + per-body shared-helper checks (checked decref +0x04/+0x04, scalar-delete +0x00/arg1, SettingT 'S'-gate NOT fixed-string, Scrap/D-SEH no decref)
- [x] NiSequence hook seam note (§0 of SPEC: extend seam to pass loop index to 0x8c16c0 when NiTMap lands)
- [x] Slice plan: 28 READY in 6 slices (~+119 tests), 14 HELD
- [x] SPEC.md written: ~/workspace/openfallout3/step2-scratch-f4-n4-prep/SPEC.md
## Results
- READY 28: N4-A NiTMap 6, N4-B SettingT 3 + BST queues 3, N4-C BSScrapArray 3 + D-SEH 2, N4-D BSTempEffect 3, N4-E LockFree 3, N4-F Tile 5. All chain on w93 b16892b.
- HELD 14: 13 KEYING-DEFECT (ledger VA is a .rdata @fnv marker — byte-probed all 13, 0 .text xrefs except string refs on 00e466e0; true body VA not determinable) + LockFreeStringMapIterator 004307f0 (LockFreeStringMap iteration subsystem unmodelled).
- Trace defects: F-N4-1..F-N4-7 + F-N4-K1..K13 (see SPEC §10/§8a).
