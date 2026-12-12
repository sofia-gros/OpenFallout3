# S2-PREP-F3BLK-00400000 — Status

Lane: S2-PREP-F3BLK-00400000 (VM-side READ-ONLY prep, GEN-THUNK-PREP pattern)
Started: 2026-12-05 14:40 JST
Model: step2-scratch-gen-thunk-prep/PREP-REPORT.md (f3blk_00c80000, S025)

## Early findings (verified this lane)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — matches required value.
- Ledger: audit/chunks/ledger-S001.tsv is the ONLY ledger where canon_file == src/f3staging/f3blk_00400000_o2.cpp exactly.
  - Ledger total: 843 rows, all 843 are scope rows for this file.
  - Verdicts: 関数がない未実装 760, 関数あるが中身が違う 4, 現代化層 79, 合格 0, データ差異 0.
  - Unflipped subject = 760+4 = 764 rows — exactly the task's "764 ledger rows" (843 total minus 79 modernisation-layer).
  - VA span: 0x00401000–0x0041ffa0.
- Scratch: step2-scratch-prep-f3blk-00400000/ ; Report: step2-scratch-prep-f3blk-00400000/PREP-REPORT.md
- Status: COMPLETE — full report at step2-scratch-prep-f3blk-00400000/PREP-REPORT.md. No code, ledger, or verdict changes (read-only).

## Results (verified this lane)
- Binary sweep: all 764 unflipped rows disassembled (capstone, next-VA boundaries). 468 distinct binary skeletons.
- Generatable: 368/764 (48.2%) = 308 strict (42 clusters ≥3) + 60 pair-templated (30 clusters ×2). Bespoke residue: 396 singleton rows, listed per row in step2-scratch-prep-f3blk-00400000/bespoke-list.md.
- Key contrast with model file: this file is NOT a thunk file — SIG is non-uniform, 643 distinct class labels, trace templates fragment to 499. ~50% generatable ceiling is robust across two normalisations (mnemonic-only loosening gives only 383).
- Sample verification: 45/45 clean (one per ≥3 cluster + pair + 2 singletons; type/vtable/callee parameters all present in bodies).
- Defects D1–D8: D1 phantom base-ctor initialisers (23 rows, high), D2 escape-layered string (0x00402ef0), D3 TLS globals rendered as absolute DAT_ (0x0040a110, 0x0040ecb0), D4 callee naming inconsistency (FUN_0040a4c0 vs GetByType), D5 folded-offset rendering (0x00401db0), D6 alignment-padding sweep note (0x00405570), D7 key hygiene clean (2 mangled symbols embed no VA), D8 linear-disasm desync in 21 large rows (jump tables).
- Recommended first slice: G-A GetByType→field cluster, 54 rows (single callee 0x0040a4c0, params = type imm + field disp), into a new fo3_gamebryo_core/src/extra_data.rs module.
