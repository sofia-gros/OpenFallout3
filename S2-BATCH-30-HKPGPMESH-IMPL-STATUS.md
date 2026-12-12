# S2-BATCH-30-HKPGPMESH-IMPL — PC build/test batch + scoped flip

- Lane: S2-BATCH-30-HKPGPMESH-IMPL (PC batch lane, windowless via ssh-pc.sh)
- Date: 2026-12-05 (JST)
- Worktree (PC): A:\Project\openfo3-s2-w24
- Branch: port/s2-w24
- Commit: 3fd33d5c99dac3281238f2c56f48033001aaaab8
- Crate: fo3_physics (changed file: crates/fo3_physics/src/geometry_mesh.rs)
- CARGO_TARGET_DIR=A:\tmp\s2t-w24, CARGO_BUILD_JOBS=5, cargo = C:\Users\metal\.cargo\bin\cargo.exe
- Scope: exactly 32 rows (the PASS rows of S2-RA-HKPGPMESH-IMPL); row 00e13660 NOT flipped (MISMATCH)

## HEAD gate

- PC `git rev-parse HEAD` = `3fd33d5c99dac3281238f2c56f48033001aaaab8` — matches the briefed commit exactly.
- `git branch --show-current` = `port/s2-w24`
- `git status --porcelain` = empty — clean tree.

## Verification records on file (read before the batch)

- S2-RA-HKPGPMESH-IMPL-STATUS.md — independent element re-audit at this HEAD: **PASS 32 / MISMATCH 1 / UNPROVEN 0**. The one MISMATCH is 00e13660 (output vector copies the result's point; canon copies offset-0 = m_dir — one-field fix pending, NOT flipped here). All constants carry decomp-internal literal proof; the record documents that the binary cannot arbitrate this ledger's twin/FNV address space (function VAs fall in .rdata of this exe), which is the record's stated evidence basis. All named seams explicitly judged NON-BLOCKING.
- S2-CK-HKPGPMESH-IMPL-STATUS.md — VM cargo check at this HEAD: **CHECK-PASS** (exit 0, 0 errors, 0 warnings).

## Telemetry (floors: A: ≥30 GB, C: ≥30 GB)

- Before build: memory used 29.4%, commit 13,707,042,816 bytes, GPU temp 37.73 C / util 0% / 1061 MiB (nvidia-smi), disk A: 101.98 GB free / C: 32.41 GB free.
- Mid-batch (during cargo check): memory used 28.5%, commit 13,384,962,048 bytes, GPU temp 37.45 C / util 1% / 1061 MiB, disk A: 101.97 GB / C: 32.41 GB.
- **No ANOMALY** (no WHEA, no driver reset, temps/load within line, no job died oddly).

## Commands and results

Note on the first attempt: the initial backgrounded check invocation failed immediately with `error: could not parse '5 '` — the cmd `set CARGO_BUILD_JOBS=5 &&` form had absorbed a trailing space into the value. Re-run with quoted `set "CARGO_BUILD_JOBS=5"` form; no code or tree state was affected.

1. `cargo check -p fo3_physics` — **exit 0**. Log tail: `Checking fo3_physics v0.1.0 … Finished dev profile`. No errors; no warnings shown in the check output.
2. `cargo test -p fo3_physics` — **exit 0** (exit code confirmed on a warm foreground re-run, TEST_EXIT=0; check likewise CHECK_EXIT=0).
   - lib unittests: **3 passed / 0 failed / 0 ignored**
   - tests/cell_unload_test.rs: **1 passed / 0 failed / 0 ignored**
   - doc-tests: 0 passed / 0 failed / 0 ignored
   - Total: **4 passed / 0 failed / 0 ignored**.

Full PASS (check exit 0 + test all pass). PC logs: A:\tmp\s2t-w24-check30.log, A:\tmp\s2t-w24-test30.log.

## UNPROVEN-MARKER GATE

Extended-list grep over S2-RA-HKPGPMESH-IMPL-STATUS.md for:
`unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named`
→ **one hit only**: line 13, the headline summary `32 PASS / 1 MISMATCH / 0 UNPROVEN` — a zero-count summary, not a marker attaching an unproven element to any row.

Judged per the brief:
- All seams named in the record are explicitly judged **NON-BLOCKING** with reasons (cross-file Havok/tree/matrix callees or virtual dispatch; canon call position, argument order and result consumption preserved) — they do not block.
- The constants section documents that the binary cannot arbitrate this ledger's address space and that decomp-internal proof was verified for every constant used — that is the record's stated evidence basis, not an unproven marker on any PASS row.
- The 00e13660 flag-word layout note is proven from two independent decomp structs (NON-BLOCKING in the record); the row itself is MISMATCH for the output-vector field and is not flipped.

**GATE PASSED** — no marker attaches an unproven element to any of the 32 rows.

## Flip

Flipped exactly the 32 scoped rows to verified-PASS (all hkgpmesh.cpp, crates/fo3_physics/src/geometry_mesh.rs):

00e13210, 00e144d0, 00e120e0, 00e121c0, 00e12260, 00e23df0, 00e24650, 00e248b0, 00e24aa0, 00e21dd0, 00e21e60, 00e21fc0, 00e224d0, 00e22480, 00e22270, 00e22580, 00e22640, 00e22c80, 00e22f20, 00e11a90, 00e11e10, 00e12360, 00e124d0, 00e136c0, 00e13870, 00e14fa0, 00e14fe0, 00e15220, 00e153f0, 00e15830, 00e239c0, 00e25570.

Row **00e13660 was NOT flipped** (MISMATCH — output vector must receive the result's direction m_dir, not its point; one-field fix pending).

STEP2-STATUS.md updates:
- Live totals line read at flip time: **970 rows standing**, remaining 28,937.
- After flip: **1,002 rows standing**, remaining **28,905** (+32 clause citing this batch, S2-RA-HKPGPMESH-IMPL-STATUS.md, S2-CK-HKPGPMESH-IMPL-STATUS.md, and this batch's build/test result added to the totals line).
- Per-file entry for the HKPGPMESH-IMPL flip added at the top of Per-file state.

No other rows flipped. No pushes, no GitHub writes (local records only). PC slot released.
