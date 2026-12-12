# S2-CLASSID-ACC — STATUS

Scope: READ-ONLY class-identification pass for single-load/const accessor family.
Universe: 270 rows (272 prep universe minus ACC-1's 2 implemented).
Priority: (1) 48 ACC-1 exclusions, (2) 106-row f3blk_00720000 block (ledger-S018), (3) rest.
Methods: M1 RTTI/vtable, M2 call-site ecx tracing, M3 ctor/dtor adjacency, M4 decomp corroboration.
Deliverables: step2-scratch-classid-acc/CLASSID-REPORT.md + classid.tsv
Exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓

## Stages
- [x] Stage 0: status file created, exe MD5 verified (2026-12-05)
- [x] Stage 1: read prep report + ACC-1 exclusion table, build row universe (270 = 272 − S001:165 ENIT − S001:204 SPIT)
- [x] Stage 2: binary tooling setup — capstone 5.0.7 in scratch venv; MSVC RTTI confirmed present (.?AVTESForm@@ etc.); units.json has 63,681 functions with real mangled symbols for named units
- [x] Stage 3: M1 RTTI/vtable pass — 2,572 TDs / 3,376 COLs / 2,914 vtables recovered; 214/270 VAs in ≥1 named vtable, 201 unique defining class, 0 unrelated-class contamination among resolved (initial 400-entry vtable cap truncated the 535-entry HighProcess vtable; fixed and re-run)
- [x] Stage 4: M2 call-site pass — 525 E8/E9 sites over 60 targets analysed (caller identity + ecx provenance)
- [x] Stage 5: M3/M4 corroboration done; S016:320 SETTLED (see report §5: SaveGameManager singleton method, decomp caller context right on ownership)
- [x] Stage 6: DONE — IDENTIFIED 204 / PROBABLE 29 / UNIDENTIFIED 37. Deliverables: step2-scratch-classid-acc/CLASSID-REPORT.md + classid.tsv (270 rows)
