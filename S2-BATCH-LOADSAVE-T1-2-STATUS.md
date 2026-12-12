# S2-BATCH-LOADSAVE-T1-2 — status (COMPLETE)

Lane: PC batch build/test + ledger flips, Load/SaveBinary Tier-1 slice 2
(10 flip-ready rows, 4 ledgers). Implementation 884e1d7 on port/s2-w13.

## PC run (2026-12-05 ~08:38–08:43 JST, windowless via ssh-pc.sh)
- HEAD built: 884e1d70f2087bd207ba9d1ae8cd2e1edc448705 on
  A:\Project\openfo3-s2-w13, tree CLEAN at build time (git status
  --porcelain empty). No fold-forward needed; T1-3 had not landed.
- Other PC activity: one cargo.exe (PID 22012) running
  `cargo test -p fo3_esm` (different lane/crate) — not building w13's
  fo3_nif, tree untouched. This lane used private target dir
  A:\tmp\s2t-w13, CARGO_BUILD_JOBS=3.
- Telemetry pre-run: RAM used 27.6%, GPU 37 C, A: free 112.1 GB,
  C: free 32.4 GB. Mid-run: RAM 27.2%, A: 112.1 GB, C: 32.4 GB.
  No anomaly.
- cargo check -p fo3_nif: PASS (Finished dev profile; one pre-existing
  unused-dependency warning for fo3_gamebryo_core in fo3_nif's manifest).
- cargo test -p fo3_nif: **25 passed / 0 failed** (CARGO_EXIT=0),
  exactly the expected count at 884e1d7.

## UNPROVEN-MARKER GATE
- Grep of S2-RA-LOADSAVE-T1-2-STATUS.md and (for 008cf0d0)
  S2-RA-LOADSAVE-T1-1-STATUS.md for: unproven / modelled / modeled /
  disclosed / not element-proven / spot-check only /
  recorded-not-claimed / residual risk / could not be isolated /
  not isolated / risk named → **0 hits**. Gate PASS; all 10 rows
  flippable. (RA seam judgements are explicitly NON-BLOCKING with
  reasons; the NiQuatTransform caveat in T1-1 attaches to row 008afe80,
  not to any flip-listed row.)

## Ledger flips (exactly 10 rows, verdict field → 合格, 8 fields preserved)
Pre-flip baselines re-read on VM before editing and matched the
coordinator's numbers exactly; post-flip counts verified after editing.

| Ledger | VA flipped | 合格 pre → post |
|--------|-----------|------------------|
| ledger-G001.tsv | 00ac00d0 | 0 → 1 |
| ledger-G060.tsv | 008baab0, 008ccb60, 008d0500, 008cf0d0 | 10 → 14 |
| ledger-G067.tsv | 00849ce0 | 138 → 139 |
| ledger-G068.tsv | 00863fa0, 0083c460, 0083fa20, 00833ab0 | 47 → 51 |

- 008cf0d0 flipped on RA-T1-1's slice-1 proof per the ARB attribution
  annotation already in the ledger row (credit: slice 1's
  load_blend_quaternion_interpolator).
- NOT flipped (VA mismaps, verified untouched after the run):
  0061aa60 (G061) and 00945080 (G067) — both still 関数がない未実装.
- Line counts unchanged (G001 55, G060 423, G067 456, G068 468);
  every flipped row re-checked NF=8 with verdict 合格.
