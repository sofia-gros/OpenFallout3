# S2-BATCH-F3BLK-CA-46 status — PC batch verification + ledger flip

- Lane: S2-BATCH-F3BLK-CA-46, PC batch lane for OpenFallout3 STEP 2.
- Scope: 25 Setting-initializer rows, ledger-S026 lines 1128-1152.
- Baseline commit: 70a71c5bb0f4ec9c18923c735abe979388a857cc on PC worktree A:\Project\openfo3-s2-w05.
- Evidence: Implementation S2-F3BLK-CA-46 @ that commit; RA S2-RA-F3BLK-CA-46 PASS 25/25; CK PASS (VM cargo check exit 0 at exactly this commit); impl PC test record fo3_ui 133 passed / 0 failed.
- Stage: STARTED 2026-12-05 — status written, unproven-marker gate + baseline count done, snapshot build pending.

## Unproven-marker gate
- Grep of RA record for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- Result: NO_MARKERS_FOUND. Gate PASS.
- Note: RA record states shared seams are "equivalence-judged NON-BLOCKING per chain precedent" with reasons (buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots) — explicitly judged non-blocking, does not block per standing rule.

## Baseline count
- Pre-edit ledger-S026 合格 count (own measurement, before edit): 1,125 — matches coordinator baseline 1,125. Serialization gate PASS so far.

## Telemetry
- Recorded before build (windowless, via ssh-pc): RAM 49.7% used; GPU temp 44 C (nvidia-smi query, returned "44.16" raw); A: free 108.69 GB; C: free 31.13 GB. Both disks >=30 GB floor — PASS.

## Snapshot build
- Lock written: A:\tmp\s2snap-w05.batch-ca46.lock (no other lane lock present at check).
- Snapshot: git archive of 70a71c5bb0f4ec9c18923c735abe979388a857cc extracted to A:\tmp\s2snap-w05 (zip 6.48 MB); ALL extracted files' mtimes reset to now after extraction. Target dir A:\tmp\s2t-snap-w05.
- Running: cargo check -p fo3_ui then cargo test -p fo3_ui in snapshot via A:\tmp\batch-ca46-run.cmd, WMI detached, logs A:\tmp\batch-ca46-check.log / batch-ca46-test.log — launched 2026-12-05 ~13:52 JST.

## Tripwire
- Expected: fo3_ui 133 passed / 0 failed EXACTLY.
- Result: PASS EXACTLY — cargo check -p fo3_ui exit 0 (CHECK_EXIT=0); cargo test -p fo3_ui TEST_EXIT=0, totals 133 passed / 0 failed (unit 130 + golden_formulas 1 + golden_real_data 2 + doc 0). Logs: A:\tmp\batch-ca46-check.log, A:\tmp\batch-ca46-test.log on PC. Snapshot binary compiled from A:\tmp\s2snap-w05 (Compiling fo3_ui from snapshot path in log), not stale.
- Lock removed: A:\tmp\s2snap-w05.batch-ca46.lock removed, verified lock_exists=False.

## Flip
- DONE on exact tripwire PASS: edited ONLY field 5 of ledger-S026 lines 1128-1152 to 合格, preserving all 8 fields and all other rows.
- Pre-edit count: 1,125. Post-edit count: 1,150 (+25) — verified by python byte-level count and awk, both 1,150.
- Flip list (ledger line — object VA from RA record):
  - 1128 — 0x00cba810
  - 1129 — 0x00cba870
  - 1130 — 0x00cba8d0
  - 1131 — 0x00cba930
  - 1132 — 0x00cba990
  - 1133 — 0x00cba9f0
  - 1134 — 0x00cbaa50
  - 1135 — 0x00cbaab0
  - 1136 — 0x00cbab10
  - 1137 — 0x00cbab70
  - 1138 — 0x00cbabd0
  - 1139 — 0x00cbac30
  - 1140 — 0x00cbac90
  - 1141 — 0x00cbacf0
  - 1142 — 0x00cbad50
  - 1143 — 0x00cbadb0
  - 1144 — 0x00cbae10
  - 1145 — 0x00cbae70
  - 1146 — 0x00cbaed0
  - 1147 — 0x00cbaf30
  - 1148 — 0x00cbaf90
  - 1149 — 0x00cbaff0
  - 1150 — 0x00cbb050
  - 1151 — 0x00cbb0b0
  - 1152 — 0x00cbb110
