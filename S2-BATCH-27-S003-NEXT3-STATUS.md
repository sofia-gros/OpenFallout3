# S2-BATCH-27-S003-NEXT3 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-27-S003-NEXT3 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01
- HEAD verified before build: 58cfad4a47fe875af696cff8c466b6337e6fa9ce
  (git rev-parse HEAD matches required commit; git branch --show-current
  = port/s2-w01; git status --porcelain empty — clean tree). No abort.
- Crate: fo3_esm. CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
- No pushes, no GitHub writes.

## Telemetry (no ANOMALY)

- Before build: memory used 27.6%, commit 35,352,170,496 bytes,
  GPU temp 36.59 C / util 0% / 1065 MiB (nvidia-smi),
  disk A: 102.04 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 27.6%,
  commit 35,352,170,496 bytes, GPU temp 36.59 C / util 0% / 1065 MiB,
  disk A: 102.04 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.

## Commands and results

- `cargo check -p fo3_esm` — **exit 0** (2 pre-existing warnings in
  untouched files records/image_space.rs / records/dial.rs + 1 manifest
  warning for unused dependency thiserror; Finished dev profile).
- `cargo test -p fo3_esm` — **exit 0**:
  - lib unittests: 73 passed / 0 failed / 0 ignored
  - environment_fixtures_test: 9 passed
  - navm_walk_test: 1 passed
  - real_character_test: 6 passed
  - real_effects_test: 8 passed
  - real_environment_test: 5 passed
  - real_esm_test: 6 passed
  - real_navm_test: 2 passed
  - doc-tests: 0 passed / 0 failed / 0 ignored
  - **Total: 110 passed / 0 failed / 0 ignored — full PASS.**

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-RA-S003-NEXT3-STATUS.md. Hits:
- Lines 6 and 70: the "PASS 18 / MISMATCH 0 / UNPROVEN 0" summaries.
- Line 54: seam S3 ("unmodelled" null items / sentinel tail nodes) —
  explicitly judged NON-BLOCKING in the record, with reasons stated.
- Line 60: seam S9 title ("unproven canon field names kept positional") —
  explicitly judged NON-BLOCKING; the record states every offset is
  binary-proven.
No marker attaches an unproven element to any of the 18 in-scope rows.
All nine seams S1–S9 are judged NON-BLOCKING in the record.

## Verification records relied on

- S2-RA-S003-NEXT3-STATUS.md: PASS 18 / MISMATCH 0 / UNPROVEN 0 at
  w01 @ 58cfad4 (plus unindexed collaborator 00452510 audited as
  supporting evidence — flips nothing; excluded row 00452710 confirmed
  genuinely absent from the committed diff).
- S2-CK-S003-NEXT3-STATUS.md: CHECK-PASS at the same commit
  (cargo check exit 0, 0 errors, 2 pre-existing warnings outside the
  changed files).

## Flip

- Exactly 18 rows flipped to verified-PASS in STEP2-STATUS.md:
  004524a0, 00452670, 004526e0, 00452730, 00452760, 00452860,
  004528c0, 004528f0, 00452920, 004529e0, 00452b20, 00452ba0,
  00452c40, 00452d10, 00452d70, 00452ed0, 00453050, 00453090.
- NOT flipped: 00452510 (unindexed, no ledger row), 00452710 (excluded).
- Totals: live totals line read at flip time = 927 standing (the 924
  snapshot in this lane's initial read had moved +3 by
  S2-BATCH-26-NISTREAM-IMPL before the flip); 927 + 18 = **945**
  standing; remaining = 29,907 − 945 = **28,962**.
- STEP2-STATUS.md updated: totals line (+18 clause citing this batch,
  the RA record, the CK record, and this batch's build/test result)
  + per-file entry for the S003-NEXT3 flip.
- PC slot released.
