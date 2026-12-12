# S2-BATCH-37-S003-NEXT8 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-37-S003-NEXT8 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01
- HEAD verified before build: 7a179ab2d8476606ef88fd22608b7f2a52a0a1f3
  (git rev-parse HEAD matches required commit; branch = port/s2-w01;
  git status --porcelain empty — STATUS_LINES=0, clean tree).
- Crate: fo3_esm. CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
  Script staged at A:\Project\openfo3-re\staging\batch37.ps1 (ASCII-only;
  scp options inline and quoted). Local copies:
  step2-scratch-batch37/batch37.ps1, step2-scratch-batch37/batch37-run.log,
  step2-scratch-batch37/test-summary.txt.
- No pushes, no GitHub writes. No flagged-output incident occurred
  (the PowerShell NativeCommandError stderr-redirection noise in the
  check log is the known harness quirk; cargo exit codes are authoritative).

## Telemetry (no ANOMALY)

- Before build: memory used 27.5%, commit 12,962,004,992 bytes,
  GPU temp 36.62 C / util 0% / 1061 MiB / power [N/A] (nvidia-smi),
  disk A: 101.82 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 27.7%,
  commit 12,987,813,888 bytes, GPU temp 36.68 C / util 7%,
  disk A: 101.82 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.
- End: memory used 27.6%, commit 13,001,003,008 bytes,
  GPU temp 36.34 C / util 0%, disk A: 101.81 / C: 32.41 GB.

## Commands and results

- `cargo check -p fo3_esm` — **exit 0** (CHECK_EXIT=0; Finished dev profile;
  2 pre-existing lib warnings + 1 manifest warning for unused dependency
  `thiserror`, all unrelated to the NEXT8 changed files, same as CK record).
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
  (Logs on PC: A:\tmp\s2t-w01-check37.log, A:\tmp\s2t-w01-test37.log.)

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-W3-S003-NEXT8-STATUS.md and S2-RA-S003-NEXT8-STATUS.md.
Disposition of every hit class:

- RA "22 PASS / 2 MISMATCH / 0 UNPROVEN" summary lines: no unproven
  element attaches to any row. Does not block.
- RA seams 1–8, each explicitly judged **NON-BLOCKING** in the RA record
  (leveled getters as supplied values; selection container host trait;
  00457a00's called-not-implemented 004573b0 seam; model resolver host
  trait; held-pointer releases modelled by drop; far-model bounded
  copies modelled by stored result, with the 0x104+ CRT edge note;
  form identity by form ID; positional descriptions for unproven canon
  names, all offsets binary-verified). Does not block.
- RA auditor-added notes (a)–(c), all explicitly NON-BLOCKING
  (f32 vs double in 00456e80 in-range; 00457020 emptiness model;
  00457d90 path getter). Does not block.
- RA "not modelled" hits: vtable pointers in 00457250 / 004580f0 —
  both rows are EXCLUDED from this flip (see below). Does not block.
- W3 hits: the slice grounds line ("modelled as host traits / supplied
  values following the NEXT..NEXT7 conventions") = RA seams 1–8 above;
  "not modelled" vtable notes for 00457250 / 004580f0 = excluded rows;
  W3 seams list items 1–8 = the same seams the RA judged NON-BLOCKING;
  W3 exclusion list hits ("unprovable" / "not proven to element level")
  attach ONLY to excluded rows (00454480, 00454550, 00455a70, 00455d10,
  004571a0, 00457270 group, etc.), none in the flip list. Does not block.
- No hits for: disclosed / not element-proven / spot-check only /
  recorded-not-claimed / residual risk / could not be isolated /
  not isolated / risk named in either record.

## Flip

- Exactly 19 rows flipped to 合格 in audit/chunks/ledger-S003.tsv
  (verdict column only; each row's prior verdict was verified
  関数がない未実装 before the flip):
  00456a00, 00456ba0, 00456e80, 00457020, 00457a00, 00457aa0, 00457af0,
  00457b20, 00457b40, 00457c30, 00457c90, 00457cc0, 00457d30, 00457d60,
  00457d90, 00457e10, 00458090, 004583e0, 00458460.
- Post-flip verification (Improvement #9): ledger-S003.tsv 合格
  count 198 → 217, increased by exactly 19.
- EXCLUDED, verified untouched after the flip:
  00456f20 (still 関数がない未実装 — MISMATCH, record level/count words
  swapped; fix lane follows), 004580f0 (still 現代化層 — MISMATCH +
  ledger-classified modernization layer), 00457250 (still 現代化層 —
  elements PASS but ledger-classified modernization layer),
  00457b70 / 00457bb0 (still 合格 — already flipped by the TESCOMP
  batch; NOT re-flipped).
- Totals: latest chain entry in the live totals line at flip time was
  BATCH-36 +5 → 1,089 (the headline 1,084 is the reconciled base the
  BATCH-36 lane also used; following that precedent the chain entry
  governs); BATCH-37 S003-NEXT8 +19 → **1,108**; remaining =
  29,907 − 1,108 = **28,799** (chain arithmetic; the totals line's own
  "Remaining" text was not touched, per brief).
- STEP2-STATUS.md updated: totals line only (one +19 clause inserted
  in the totals chain after the BATCH-36 clause, recording
  "BATCH-37 S003-NEXT8 +19 → 1,108"; no other totals text touched).
- PC slot released.
