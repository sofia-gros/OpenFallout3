# S2-BATCH-33-S003-NEXT6 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-33-S003-NEXT6 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01
- HEAD verified before build: 2a8a3b1b77ab33d4ca4752a504b68ec4d952bf42
  (git rev-parse HEAD matches required commit; branch = port/s2-w01;
  git status --porcelain empty — STATUS_LINES=0, clean tree). No abort.
- Crate: fo3_esm. CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
  Script staged at A:\Project\openfo3-re\staging\batch33.ps1 (ASCII-only;
  scp options inline and quoted).
- No pushes, no GitHub writes. No flagged-output incident occurred.

## Telemetry (no ANOMALY)

- Before build: memory used 27.6%, commit 12,968,853,504 bytes,
  GPU temp 38.90 C / util 0% / 1061 MiB (nvidia-smi),
  disk A: 101.93 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 27.6%,
  commit 12,974,436,352 bytes, GPU temp 38.93 C / util 0%,
  disk A: 101.93 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.
- End: memory used 27.6%, commit 13,006,237,696 bytes,
  GPU temp 38.68 C / util 0%, disk A: 101.92 / C: 32.41 GB.

## Commands and results

- `cargo check -p fo3_esm` — **exit 0** (CHECK_EXIT=0; pre-existing
  warnings only, incl. 1 manifest warning for unused dependency
  thiserror; Finished dev profile).
- `cargo test -p fo3_esm` — **exit 0** (TEST_EXIT=0):
  - lib unittests: 73 passed
  - environment_fixtures_test: 9 passed
  - navm_walk_test: 1 passed
  - real_character_test: 6 passed
  - real_effects_test: 8 passed
  - real_environment_test: 5 passed
  - real_esm_test: 6 passed
  - real_navm_test: 2 passed
  - doc-tests: 0 passed
  - **Total: 110 passed / 0 failed / 0 ignored — full PASS.**
  (Per-suite counts confirmed from the PC log A:\tmp\s2t-w01-test33.log.)

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-W3-S003-NEXT6-STATUS.md and S2-RA-S003-NEXT6-STATUS.md.

W3 record hits, with disposition:
- Line 15: collaborators "are modelled as host traits / supplied
  values in w01 following the NEXT..NEXT5 conventions" — scope
  description; the RA record judges every resulting seam
  NON-BLOCKING (see below). Does not block.
- Line 16: excluded rows named for "unproven class identity / global
  state" and "collaborator state semantics unproven" — attaches ONLY
  to the EXCLUDED rows (00453570–004539d0 group, 00453bb0 / 00453dd0 /
  00453e00 / 00453fa0, 00454480, 00454550, 00455920, 00455a70,
  00455b50), none of which is in the 21-row flip list. Does not block.
- Lines 69–77 (seams list): seams 1, 2, 4, 5, 7 use "modelled" /
  "not modelled" for the component casts, the shared small-chunk
  body, the registries, mark_altered's append, and the linked lists.
  These are exactly the seams the RA record judges NON-BLOCKING with
  reasons (RA seams 1, 2, 4, 5, 7). Does not block.

RA record hits, with disposition:
- Line 23: "the crash path the lane disclosed is real" (00455800) —
  the canon null-dereference path; covered by seam 6, judged
  NON-BLOCKING. Does not block.
- Line 51: the "21 PASS / 0 MISMATCH / 0 UNPROVEN" summary. No
  unproven element. Does not block.
- Lines 55–62: seams 1, 2, 4, 5, 7, 8 use "modelled" / "not
  modelled" / "unproven" (seam 8: canon names unproven for the
  positional flag fields) — every one is explicitly judged
  NON-BLOCKING in the record with reasons stated; offsets, widths
  and bits are binary-proven. Does not block.
- Line 67: "the earlier unproven-class rows named in the record" —
  the EXCLUDED rows only, confirmed genuinely absent from the diff;
  not flipped. Does not block.

No marker attaches an unproven element to any of the 21 in-scope
rows. All eight lane-named seams (plus one auditor-added note) are
judged NON-BLOCKING in the RA record.

## Verification records relied on

- S2-RA-S003-NEXT6-STATUS.md: 21 PASS / 0 MISMATCH / 0 UNPROVEN at
  w01 @ 2a8a3b1 (all 21 rows binary-arbitrated; excluded rows
  confirmed genuinely absent; flipped-row safety confirmed).
- S2-CK-S003-NEXT6-STATUS.md: CHECK-PASS at the same commit
  (cargo check exit 0, 0 errors, 0 warnings in the changed files).

## Flip

- Exactly 21 rows flipped to 合格 in
  audit/chunks/ledger-S003.tsv (verdict column; each row's prior
  verdict was verified 関数がない未実装 before the flip):
  00454ab0, 00454fe0, 00455860, 004554f0, 00455570, 00455610,
  004556a0, 00455710, 00455780, 004553f0, 00455410, 00455100,
  00455150, 00455190, 004551c0, 00455200, 004552a0, 00455c50,
  00455470, 004554b0, 00455800.
- Totals: live totals line read at flip time = 1,027 standing (the
  1,026 snapshot in this lane's initial read had moved +1 by another
  lane before flip time);
  BATCH-33 S003-NEXT6 +21 → **1,048** standing; remaining =
  29,907 − 1,048 = **28,859**.
- STEP2-STATUS.md updated: totals line (+21 clause) + per-file entry.
- PC slot released.
