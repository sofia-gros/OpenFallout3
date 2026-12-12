# S2-BATCH-20-MOPP-FIX3 status — PC build/test + scoped flip, MOPP FIX3 w26 @ a9b97f5

Lane: S2-BATCH-20-MOPP-FIX3 (PC batch lane; build/test + scoped flip only).
Scope: crate fo3_physics, worktree A:\Project\openfo3-s2-w26 @ a9b97f5.
Flip scope (EXACTLY the 6 PASS rows of S2-RA-MOPP-FIX3-STATUS.md):
- G308: 00a86b20, 00e084f0, 00e09450
- G312: 00a89550, 00a8a2c0, 00a89b30
NOT in scope (MISMATCH, stay pending): 00a86c10, 00a88610, 00e08a60, 00a89840.
Chain on record: S2-RA-MOPP-FIX3 PASS 6 / MISMATCH 4 / UNPROVEN 0;
S2-CK-MOPP-FIX3 CHECK-PASS at the same HEAD.

OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this
project's own worktrees via the PC SSH helper, and reading this project's own
git/build/test output (standing instruction 2026-11-26; direct order
2026-12-04 23:33). Local commits only — NO pushes, no GitHub writes.
No tool result flagged so far.

## Verdict: DONE — fo3_physics full PASS, 6 rows flipped to verified-PASS; slot released.

## Milestones

- START 2026-12-05 ~02:02 JST: records read (STEP2-STATUS.md charter +
  batch protocol + UNPROVEN-MARKER GATE extended list; S2-RA-MOPP-FIX3;
  S2-CK-MOPP-FIX3).
- Gate grep passed; PC HEAD gate passed; telemetry clean before.
- Batch run (check + test) full PASS; logs verified on PC.
- Flip applied to STEP2-STATUS.md and verified in the live file.

## UNPROVEN-MARKER GATE

Grep of S2-RA-MOPP-FIX3-STATUS.md for the extended list (`unproven` /
`modelled` / `modeled` / `disclosed` / `not element-proven` /
`spot-check only` / `recorded, not claimed` / `residual risk` /
`could not be isolated` / `not isolated` / `risk named`): hits ONLY in
(1) the "PASS 6 / MISMATCH 4 / UNPROVEN 0" summary line, (2) the seam
judgements for the EXCLUDED MISMATCH rows 00e08a60 (elements (3)/(4),
incl. a reference to the unrelated still-UNPROVEN row 00e08470) and
00a89840 (element (2) "modelled element unchanged"). NONE of the 6 PASS
rows (00a86b20, 00e084f0, 00e09450, 00a89550, 00a8a2c0, 00a89b30)
carries an unproven marker. GATE PASSED.

## HEAD gate

- PC worktree: A:\Project\openfo3-s2-w26
- git rev-parse HEAD = a9b97f5c88f30e2a27dbb004a9837853dc078007 (matches target)
- Branch: port/s2-w26; git status --porcelain: 0 lines — tree CLEAN.

## Telemetry

Before first build:
- Memory used: 27.0%
- CPU load: 4%
- GPU (nvidia-smi): temp 39.35 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.23 GB free / C: 32.63 GB free (floor 30 GB each — OK)

Mid-batch / end (batch completed within seconds on the warm target dir;
the mid reading is the post-run reading):
- Memory used: 27.0%
- CPU load: 2%
- GPU (nvidia-smi): temp 39.29 C / util 0% / power [N/A] / 1061 MiB
- Disk: A: 102.23 GB free / C: 32.62 GB free (floor OK)

No ANOMALY (no WHEA / driver reset / temp or load excursion / odd job
death) at any reading.

## Build / test

Script: A:\Project\openfo3-re\staging\batch20.ps1 (ASCII-only, staged via
scp with inline quoted options; SHA-256
66c57be52dbbf0e1ed66c60a4fb2ecf00e401f9a1a5d56f8c4a451e2fe81d0e2
verified identical on VM and PC). CARGO_TARGET_DIR=A:\tmp\s2t-w26,
CARGO_BUILD_JOBS=5. ONE batch run:
- `cargo check -p fo3_physics` — exit 0 (5 warnings, all unused_mut —
  same set as the VM check; log A:\tmp\s2t-w26-check20.log)
- `cargo test -p fo3_physics` — exit 0 — **4 passed / 0 failed /
  0 ignored** (3 lib unittests + 1 cell_unload integration test;
  doc-tests 0; log A:\tmp\s2t-w26-test20.log, recompiled fo3_physics
  at this HEAD, timestamps 2026-12-05 02:03 JST verified)

## Flip

FLIPPED — exactly the 6 certified rows:
- G308 hkpmoppdefaultassembler: 00a86b20, 00e084f0, 00e09450
- G312 hkpmoppdefaultsplitter: 00a89550, 00a8a2c0, 00a89b30

NOT flipped (stay pending MISMATCH, per S2-RA-MOPP-FIX3):
00a86c10, 00a88610, 00e08a60, 00a89840.

## Totals bookkeeping

- Live totals line in STEP2-STATUS.md read at flip time (before):
  **855 standing, remaining 29,052** — unchanged since brief time.
- After: 855 + 6 = **861 standing**; remaining = 29,907 − 861 =
  **29,046**.
- STEP2-STATUS.md updated: totals line (861 + S2-BATCH-20 clause +
  remaining 29,046) and an S2-BATCH-20 per-file entry at the top of
  Per-file state; both verified present in the live file after editing
  (a concurrent NISTREAM entry had landed at the top of Per-file state
  during this run; the BATCH-20 entry was inserted above it).
