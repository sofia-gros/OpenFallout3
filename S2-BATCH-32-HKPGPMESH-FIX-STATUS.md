# S2-BATCH-32-HKPGPMESH-FIX — PC build/test batch + scoped flip

- Lane: S2-BATCH-32-HKPGPMESH-FIX (PC batch lane, windowless via ssh-pc.sh)
- Date: 2026-12-05 (JST)
- Worktree (PC): A:\Project\openfo3-s2-w24
- Branch: port/s2-w24
- Commit: b0fef439ee2a6f14a45b01c7e382c06c369f53b8
- Crate: fo3_physics (changed file in scope: crates/fo3_physics/src/geometry_mesh.rs)
- CARGO_TARGET_DIR=A:\tmp\s2t-w24, CARGO_BUILD_JOBS=5, cargo = C:\Users\metal\.cargo\bin\cargo.exe
- Scope: exactly 1 row — 00e13660 (the HKPGPMESH-IMPL MISMATCH row held back by S2-BATCH-30)

## HEAD gate

- PC `git rev-parse HEAD` = `b0fef439ee2a6f14a45b01c7e382c06c369f53b8` — matches the briefed commit exactly.
- `git branch --show-current` = `port/s2-w24`
- `git status --porcelain` = empty — clean tree.
- Re-verified after the build: HEAD still b0fef43, tree still clean.

## Verification records on file (read before the batch)

- S2-RA-HKPGPMESH-FIX-STATUS.md — independent element re-audit at this HEAD: **00e13660 PASS** (the one-line fix `*out = local.direction;` is canon-exact — canon `*out = *(__m128*)&local` copies offset-0 m_dir, the normalized direction, not m_kPoint at 0x30; fraction 0x40, flag 0x44, call and return elements already correct and byte-identical to the audited parent) + **byte-untouched confirmation for the other 32 rows** flipped at the parent commit 3fd33d5 (the b0fef43 diff is 1 file, 2 lines — 1913 doc comment and 1928 code — both inside `query_closest_result`; hash-verified full-file extractions differ nowhere else).
- S2-CK-HKPGPMESH-FIX-STATUS.md — VM cargo check at this HEAD: **CHECK-PASS** (exit 0, 0 errors, 0 warnings).

## Telemetry (floors: A: ≥30 GB, C: ≥30 GB)

- Before build: memory used 27.4%, commit 12,991,553,536 bytes, GPU temp 38.15 C / util 0% / 1061 MiB (nvidia-smi), disk A: 101.94 GB free / C: 32.41 GB free.
- Mid-batch: memory used 27.6%, commit 12,972,408,832 bytes, GPU temp 38.40 C / util 0% / 1061 MiB, disk A: 101.93 GB / C: 32.41 GB.
- End: memory used 28.7%, commit 13,469,880,320 bytes, GPU temp 39.23 C / util 0% / 1061 MiB, disk A: 101.92 GB / C: 32.41 GB. (The end commit-bytes rise coincides with another lane's concurrent fo3_esm build on the PC — batch33.ps1 / `cargo test -p fo3_esm`, not this batch's processes.)
- **No ANOMALY** (no WHEA, no driver reset, temps/load within line, no job died oddly).

## Commands and results

Runner: ASCII PowerShell script staged outside the project dirs
(~/workspace/openfallout3/step2-scratch-batch32/run-batch32.ps1 → A:\tmp\run-batch32.ps1,
scp options inline and quoted), setting CARGO_TARGET_DIR=A:\tmp\s2t-w24 and
CARGO_BUILD_JOBS=5, run windowless via ssh-pc.sh.

Note on the launch path: an initial detached launch via `Start-Process -WindowStyle Hidden`
did not survive the SSH session (no process, no logs — verified by process/log inspection);
the batch was then run in the foreground over ssh-pc.sh and completed normally. No code or
tree state was affected. The cargo process briefly spotted mid-batch (pid 5992) belonged to
another lane's batch33 fo3_esm build, not this batch.

1. `cargo check -p fo3_physics` — **exit 0** (CHECK_EXIT=0 recorded by the runner). Log: `Checking fo3_physics v0.1.0 (A:\Project\openfo3-s2-w24\crates\fo3_physics)` → `Finished dev profile in 0.59s` (warm target dir; only the changed crate re-checked). PC log: A:\tmp\s2t-w24-check32.log.
2. `cargo test -p fo3_physics` — **exit 0** (TEST_EXIT=0 recorded by the runner). PC log: A:\tmp\s2t-w24-test32.log.
   - lib unittests: **3 passed / 0 failed / 0 ignored**
   - tests/cell_unload_test.rs: **1 passed / 0 failed / 0 ignored**
   - doc-tests: 0 passed / 0 failed / 0 ignored
   - Total: **4 passed / 0 failed / 0 ignored**.

Full PASS (check exit 0 + test all pass).

## UNPROVEN-MARKER GATE

Extended-list grep over S2-RA-HKPGPMESH-FIX-STATUS.md for:
`unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named`
→ **zero hits** (grep exit 1, no matches).

**GATE PASSED** — no marker attaches an unproven element to 00e13660. The row's one seam
(the 00e13210 producer callback) was judged NON-BLOCKING in the prior HKPGPMESH-IMPL audit
and is unchanged by the fix, as the RA record states.

## Flip

Flipped exactly the 1 scoped row to verified-PASS:

**00e13660** (hkgpmesh.cpp, crates/fo3_physics/src/geometry_mesh.rs — `query_closest_result`).

This completes the 33-row hkgpmesh geometry_mesh set: the 32 rows flipped by
S2-BATCH-30 at the parent commit 3fd33d5 (byte-untouched by b0fef43, confirmed in the
RA record) plus this row.

STEP2-STATUS.md updates:
- Live totals line read at flip time: **1,026 rows standing**, remaining 28,881.
- After flip: **1,027 rows standing**, remaining **28,880** (+1 clause citing this batch, S2-RA-HKPGPMESH-FIX-STATUS.md, S2-CK-HKPGPMESH-FIX-STATUS.md, and this batch's build/test result added to the totals line).
- Per-file entry for the HKPGPMESH-FIX flip added at the top of Per-file state.

No other rows flipped. No pushes, no GitHub writes (local records only). PC slot released.
