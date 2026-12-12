# S2-BATCH-31-S003-NEXT5 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-31-S003-NEXT5 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01
- HEAD verified before build: ab3aa82927a9fa409b947495d1132767d0383a26
  (git rev-parse HEAD matches required commit; branch = port/s2-w01;
  git status --porcelain empty — STATUS_LINES=0, clean tree). No abort.
- Crate: fo3_esm. CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
  Script staged outside project dirs at A:\tmp\batch31.ps1 (ASCII-only;
  scp options inline and quoted).
- No pushes, no GitHub writes. No flagged-output incident occurred.

## Telemetry (no ANOMALY)

- Before build: memory used 27.4%, commit 12,913,930,240 bytes,
  GPU temp 37.93 C / util 0% / 1061 MiB (nvidia-smi),
  disk A: 101.97 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 27.5%,
  commit 12,935,077,888 bytes, GPU temp 37.93 C / util 0% / 1061 MiB,
  disk A: 101.97 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.
- End: memory used 27.6%, commit 12,986,945,536 bytes,
  GPU temp 37.12 C / util 0% / 1061 MiB, disk A: 101.96 / C: 32.41 GB.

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
  (Per-suite counts confirmed from the PC log A:\tmp\s2t-w01-test31.log.)

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-RA-S003-NEXT5-STATUS.md. Hits:
- Line 50: the "24 PASS / 0 MISMATCH / 0 UNPROVEN" summary.
- Line 56: seam 3 — "Write-after-release is unmodelled, as the lane
  disclosed" — seam 3 is explicitly judged NON-BLOCKING in the record;
  the note concerns a canon null-dereference (UB) path, never a begun
  record, so no canon-reachable behaviour differs.
- Line 63: the excluded rows 00454480 / 00454550 depend on "unproven
  collaborator rows" — this attaches to the EXCLUDED rows only, which
  are not flipped.
No marker attaches an unproven element to any of the 24 in-scope rows.
All six named seams are judged NON-BLOCKING in the record, and the
runtime-tag host-supplied modelling (seam 2) was explicitly upheld by
the RA lane as the only faithful modelling (both tag values are zero
in the binary file and filled at engine init).

## Verification records relied on

- S2-RA-S003-NEXT5-STATUS.md: PASS 24 / MISMATCH 0 / UNPROVEN 0 at
  w01 @ ab3aa82 (excluded rows 00454480 / 00454550 confirmed genuinely
  absent from the diff; flipped-row safety confirmed).
- S2-CK-S003-NEXT5-STATUS.md: CHECK-PASS at the same commit
  (cargo check exit 0, 0 errors, 2 pre-existing warnings outside the
  changed files).

## Flip

- Exactly 24 rows flipped to verified-PASS in STEP2-STATUS.md:
  00454240, 00454260, 00454290, 004542b0, 004542d0, 004542f0,
  00454310, 00454370, 00454390, 004543f0, 00454420, 00454450,
  00454630, 004546a0, 00454750, 00454790, 004547d0, 00454860,
  00454890, 004548c0, 00454970, 00454a00, 00454a20, 00454a40.
- NOT flipped (excluded): 00454480, 00454550.
- Totals: live totals line read at flip time = 1,002 standing;
  1,002 + 24 = **1,026** standing; remaining = 29,907 − 1,026 = **28,881**.
- STEP2-STATUS.md updated: totals line (+24 clause citing this batch,
  the RA record, the CK record, and this batch's build/test result)
  + per-file entry for the S003-NEXT5 flip.
- PC slot released.
