# PHASE 12 SCOPING — status (analysis only, no implementation)

Lane: Phase 12 scoping (deliverable: PHASE12-PLAN.md with per-item
evidence, size, dependencies, verification, lane split, machine split).

## Log
- 12:18 JST start. PLAN.md + COMPARISON.md read. Phase 12 definition in
  PLAN.md §2/Phase 12 confirmed: uncategorized sweep (20,466 fns /
  41.5%), NIF/KF tail, FaceGen depth, Bink (R4 — SUPERSEDED by Phase 11b
  evidence: ffmpeg route verified 35/35, no native decoder needed),
  threading, docs hygiene (S, was to be pulled early — check if done),
  full main-quest playthrough = final gate.
- Next: read named-seams sections of PHASE6/9/10A/10B/10C/11A/11B/11C,
  CRASHFIX, ZFIGHT, SAVE-VERIFY status files; check integration-5
  inputs (11a/11b/11c + crashfix + zfight branches pending merge).
- 12:2x JST — all seam sources read. Sweep sized from exports/:
  uncategorized 20,466 = 320 thunks + 3,953 ≤16B trivial + 14,456 small
  (17–200B) + 2,057 large (>200B); only 4,226 are called directly from
  categorized code; 16,240 form islands never called by categorized fns
  (ESM/BSA layer, threading, CRT hide there — partA-ghidra.md §method).
  Total uncategorized body = 2.26 MB.
- Animation tail sized from phase0 census + 10c seams (counts in plan).
- Decal projection: NOT done by Phase 7 (grep: no hits) — still open.
- Docs hygiene: no lane ever ran it (grep of P1/P2/INT statuses = 0
  hits) — still open at baseline scope, needs re-measurement.
- NEW owner instruction landed mid-lane (MEMORY.md, 2026-12-04):
  camera/controls must match the original 100% (drag-look is NOT
  acceptable; original camera behaviour + default key bindings are in
  scope; debug keys F1/F2/F3/F4/F7/F12 may remain as additions).
  Added as plan item 12-K — the final gate depends on it.
- Writing PHASE12-PLAN.md now.
- 12:3x JST — PHASE12-PLAN.md WRITTEN. 11 work items (12-A sweep,
  12-B animation tail, 12-C FaceGen+lip-morph, 12-D save tail,
  12-E renderer arbitration incl. DX12 bind-group fix, 12-F seam
  closing bundle, 12-G AV/TPLT residual, 12-H threading, 12-I docs
  hygiene, 12-J residual data drops, 12-K camera/input parity) +
  12-GATE definition + closed-items list (Bink, zfight depth,
  save header/QUST grammar) + V4(b) listed as owner-gated, NOT a
  lane task. Lane split: 13 lanes + gate, with parallel/serial
  constraints and PC/VM assignment per standing rules.
- Scoping lane COMPLETE. No code changed, no git writes, no builds;
  PC access was one read-only git branch listing + local export
  analysis on the VM.
