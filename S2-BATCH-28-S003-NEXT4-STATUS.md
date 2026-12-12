# S2-BATCH-28-S003-NEXT4 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-28-S003-NEXT4 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01
- HEAD verified before build: 5c59cb8d0782c1d6626ce1966068d5752b81eab4
  (git rev-parse HEAD matches required commit; git branch --show-current
  = port/s2-w01; git status --porcelain empty — STATUS_LINES=0, clean tree). No abort.
- Crate: fo3_esm. CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
  Script staged outside project dirs at A:\tmp\batch28.ps1 (ASCII-only;
  scp options inline and quoted).
- No pushes, no GitHub writes. No flagged-output incident occurred.

## Telemetry (no ANOMALY)

- Before build: memory used 28%, commit 13,005,897,728 bytes,
  GPU temp 38.07 C / util 0% / 1061 MiB (nvidia-smi),
  disk A: 102.01 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 28.1%,
  commit 13,013,688,320 bytes, GPU temp 38.07 C / util 0% / 1061 MiB,
  disk A: 102.01 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.
- End: memory used 28%, commit 12,968,005,632 bytes,
  GPU temp 37.48 C / util 0% / 1061 MiB, disk A: 102.01 / C: 32.41 GB.

## Commands and results

- `cargo check -p fo3_esm` — **exit 0** (CHECK_EXIT=0; 2 pre-existing
  warnings in untouched files records/image_space.rs / records/dial.rs
  + 1 manifest warning for unused dependency thiserror; Finished dev profile).
- `cargo test -p fo3_esm` — **exit 0** (TEST_EXIT=0):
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
  (Per-suite counts confirmed from the PC log A:\tmp\s2t-w01-test28.log.)

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-RA-S003-NEXT4-STATUS.md. Hits:
- Lines 6 and 76: the "PASS 23 / MISMATCH 0 / UNPROVEN 0" summaries.
- Line 66: seam S6 title ("unproven canon field names kept positional") —
  explicitly judged NON-BLOCKING in the record; every mask and offset is
  stated binary-proven by the audit lane's own disassembly.
No marker attaches an unproven element to any of the 23 in-scope rows.
All six seams S1–S6 are judged NON-BLOCKING in the record.

## Verification records relied on

- S2-RA-S003-NEXT4-STATUS.md: PASS 23 / MISMATCH 0 / UNPROVEN 0 at
  w01 @ 5c59cb8 (excluded rows confirmed genuinely absent from the diff).
- S2-CK-S003-NEXT4-STATUS.md: CHECK-PASS at the same commit
  (cargo check exit 0, 0 errors, 2 pre-existing warnings outside the
  changed files).

## Flip

- Exactly 23 rows flipped to verified-PASS in STEP2-STATUS.md:
  004525d0, 00452c70, 00452f80, 00453150, 00453a10, 00453a50,
  00453a90, 00453fe0, 00453ff0, 00454010, 00454030, 00454050,
  004540a0, 004540c0, 004540f0, 00454110, 00454140, 00454170,
  004541a0, 004541c0, 004541e0, 00454200, 00454220.
- NOT flipped (excluded): 00453510, the 00453570–004539d0 group,
  00453bb0, 00454240, 00454260, 00454290.
- Totals: live totals line read at flip time = 947 standing (the 945
  snapshot in this lane's initial read had moved +2 by
  S2-BATCH-29-PARTICLE-BLEND before the flip); 947 + 23 = **970**
  standing; remaining = 29,907 − 970 = **28,937**.
- STEP2-STATUS.md updated: totals line (+23 clause citing this batch,
  the RA record, the CK record, and this batch's build/test result)
  + per-file entry for the S003-NEXT4 flip.
- PC slot released.
