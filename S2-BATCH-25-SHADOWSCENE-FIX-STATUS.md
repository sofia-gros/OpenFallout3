# S2-BATCH-25-SHADOWSCENE-FIX — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-25-SHADOWSCENE-FIX (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w25, branch port/s2-w25
- HEAD verified before build: 51dd050cfc1da50dfbfec704657913e098949a75
  (git rev-parse HEAD matches required commit; git status --porcelain
  empty — clean tree). No abort condition.
- Crate: fo3_render. CARGO_TARGET_DIR=A:\tmp\s2t-w25,
  CARGO_BUILD_JOBS=5, cargo = C:\Users\metal\.cargo\bin\cargo.exe,
  windowless via ssh-pc.sh.

## Telemetry (no ANOMALY)

- Before build: memory used 27.6%, commit value returned by CIM
  TotalVirtualMemorySize = 34,523,604 (KB units as returned),
  GPU temp 36.62 C / util 0% / 1065 MiB (nvidia-smi),
  disk A: 102.07 GB free / C: 32.42 GB free (floors A: ≥30, C: ≥30 OK).
- Mid-batch (after check, before test): memory used 27.6%,
  GPU temp 36.59 C / util 0% / 1065 MiB,
  disk A: 102.07 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.

## Commands and results

- `cargo check -p fo3_render` — **exit 0** (warnings only, incl. the
  pre-existing fo3_render lib/manifest warnings; Finished dev profile).
- `cargo test -p fo3_render` — **exit 0**:
  - lib unittests: 41 passed / 0 failed / 0 ignored
  - tests/shadow_stability.rs: 1 passed / 0 failed / 0 ignored
  - doc-tests: 0 passed / 0 failed / 1 ignored
  - **Total: 42 passed / 0 failed / 1 ignored — full PASS.**

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-RA-SHADOWSCENE-FIX-STATUS.md and
S2-RA-SHADOWSCENE-FIX2-STATUS.md. Hits:
- FIX: "UNPROVEN: 0 of the 8" summary; the "UNPROVEN rows untouched"
  section and flipped-row-safety note, both concerning only the
  out-of-scope rows 00ae50f0 / 00ae1460.
- FIX2: "MISMATCH: 0. UNPROVEN: 0." summary only.
No marker attaches an unproven element to any of the 8 in-scope rows.
Rows 00ae50f0 / 00ae1460 were NOT flipped and stay pending.

## Verification records relied on

- S2-RA-SHADOWSCENE-FIX-STATUS.md: PASS 7 (005e4fb0, 00ae1d60,
  00ae3600, 00ae2ff0, 00ae4330, 00b1fe60, 00b20120); 00ae1eb0 was the
  sole MISMATCH (last_attenuation write-back element).
- S2-RA-SHADOWSCENE-FIX2-STATUS.md: 00ae1eb0 PASS at 51dd050 +
  byte-untouched confirmation for the other 7 rows at this HEAD.
- S2-CK-SHADOWSCENE-FIX-STATUS.md: CHECK-PASS.
- S2-CK-SHADOWSCENE-FIX2-STATUS.md: CHECK-PASS (at 51dd050).

## Flip

- Exactly 8 rows flipped to verified-PASS in STEP2-STATUS.md:
  005e4fb0, 00ae1d60, 00ae1eb0, 00ae3600, 00ae2ff0, 00ae4330,
  00b1fe60, 00b20120.
- Totals: live totals line read at flip time = 916 standing;
  916 + 8 = **924** standing; remaining = 29,907 − 924 = **28,983**.
- STEP2-STATUS.md updated: totals line (+8 clause citing this batch,
  both RA records, both CK records, and this batch's build/test
  result) + per-file entry for the SHADOWSCENE-FIX flip.
- No pushes, no GitHub writes. PC slot released.
