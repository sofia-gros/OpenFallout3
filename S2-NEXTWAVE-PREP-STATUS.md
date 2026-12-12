# S2-NEXTWAVE-PREP STATUS — COMPLETE 2026-12-06
VM-only analysis. No implementation, no ledger edits. Deliverables in
~/workspace/openfallout3/step2-scratch-nextwave-prep/: SPEC.md, queue.tsv,
bundles.json, sets_summary.json, resolved_sets.json, census.json, census.py, build_queue.py.

## Headline results
- Ledger recount (435 ledger-*.tsv, row identity = ledger:line): 合格 6,725 /
  未実装 22,227 / 中身が違う 584 / データ差異 286 → remaining 23,097 ✓ exact.
- QUEUE = 21,885 rows / 1,215 files / 142 bundles; EXCLUDED = 1,212 (disjoint, overlaps 0);
  21,885 + 1,212 = 23,097 EXACT.
- Exclusions: DATALAYOUT 286 (all data rows), READY-BUFFER non-data families 755,
  SMALLWAVES parked 111, APPEND 60.
- Residues (stated in SPEC §2/§3): baseline 85 rows reclassified out of work verdicts;
  RB claimed 830 = harvested 755 + DL flip-eligible 81 − 7 (coordinator base undercount,
  ID7-sized) + 1 (CREATEWRAP claimed 59, only 58 locatable); APPEND claimed 61, harvested 60
  (2nd substrate ctor VA unnamed in lane records).
- SHORT-1's 242 drafted rows and SHORT-3's 22 drafted rows are ALL already 合格 (flipped) —
  no exclusion needed. Named holds = 352 rows (SHORT-1 rej 8, SHORT-2 slice 99, SHORT-3 rej 205,
  SHORT4 6, DELDTOR 34); 272 sit inside queue files, 80 inside excluded sets.
- Identity grounding: 13,019/21,885 queue rows (59.5%) carry a named owner; 2,119 rows (9.7%)
  have sweep body errors; 1,213/1,215 files have an f3_decomp unit.
- Blocked list (SPEC §7): (ghidra-only) 5 rows no canon file; bsmultiboundnode.cpp no decomp unit;
  DATALAYOUT-S6c 12 rows stopped on execution-risk flag in its own lane; SMALLWAVES 111 parked
  (unmodelled callee seam); 9 fully-held files; 309 identification-gated files (739 rows);
  161 body-sweep-poor files (1,332 rows); 51 oversize staging blocks (81–609 rows) needing a
  coordinator slicing decision.
- First 10 bundles fully specified in SPEC §6 + Appendix (796 rows, 476 files, whole-file only).
