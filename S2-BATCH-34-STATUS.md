# S2-BATCH-34-S003-NEXT7 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-34-S003-NEXT7 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01
- HEAD verified before build: 4f47a335ff37a1fbff547408d3e5487535e8773d
  (git rev-parse HEAD matches required commit; branch = port/s2-w01;
  git status --porcelain empty — STATUS_LINES=0, clean tree). No abort.
- Crate: fo3_esm. CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
  Script staged at A:\Project\openfo3-re\staging\batch34.ps1 (ASCII-only;
  scp options inline and quoted).
- No pushes, no GitHub writes. No flagged-output incident occurred.

## Telemetry (no ANOMALY)

- Before build: memory used 27.4%, GPU temp 37.37 C / util 0% / 1061 MiB /
  power N/A (nvidia-smi), disk A: 101.87 GB free / C: 32.41 GB free
  (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 27.5%,
  GPU temp 37.40 C / util 0% / 1061 MiB, disk A: 101.87 GB / C: 32.41 GB.
  No WHEA / driver reset / anomaly.
- End: memory used 27.6%, GPU temp 37.01 C / util 0% / 1061 MiB,
  disk A: 101.86 GB / C: 32.41 GB. No anomaly.

## Commands and results

- `cargo check -p fo3_esm` — **exit 0** (CHECK_EXIT=0; pre-existing
  warnings only: 2 lib warnings in untouched files
  records/image_space.rs / records/dial.rs + 1 manifest warning for
  unused dependency thiserror; Finished dev profile).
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
  (Per-suite counts confirmed from the PC run output / log
  A:\tmp\s2t-w01-test34.log; VM copy of full run log in
  step2-scratch-batch34/batch34-run.log.)

## UNPROVEN-MARKER GATE — PASSED

Grep (unproven / modelled / modeled / disclosed / not element-proven /
spot-check only / recorded-not-claimed / residual risk /
could not be isolated / not isolated / risk named) over
S2-W3-S003-NEXT7-STATUS.md and S2-RA-S003-NEXT7-STATUS.md: 12 hits.

W3 record hits, with disposition:
- Line 16: collaborators "are modelled as host traits / supplied
  values following the NEXT..NEXT6 conventions" — scope description;
  the RA record judges every resulting seam NON-BLOCKING. Does not block.
- Lines 64 / 68: construction rows 00456740 / 004568f0 — vtable pointer
  "not modelled"; RA seam 7 judges this NON-BLOCKING (installed vtable
  values and stored-field initialisations binary-verified; the port
  carries the stored fields, which are all any row observes). Does not block.
- Line 77: "Seams / modelled points" heading — heading only. Does not block.
- Line 79: string set (004019c0) "modelled by its observable result",
  capacity-growth internals "not modelled beyond..." — RA seam 1
  explicitly NON-BLOCKING (no row observes the capacity word except
  the free row, which zeroes it; characters and length word carried
  exactly). Does not block.
- Line 80: cast families "modelled by optional views" — RA seam 2
  explicitly NON-BLOCKING (each option carries exactly the cast result
  the binary branches on; each row's own RTTI pair binary-verified).
  Does not block.

RA record hits, with disposition:
- Lines 39 / 43: rows 00456740 / 004568f0 PASS with vtable "not
  modelled" — same seam 7, NON-BLOCKING. Does not block.
- Line 52: "23 PASS / 0 MISMATCH / 0 UNPROVEN" summary. No unproven
  element. Does not block.
- Line 56: seam 1 string set "modelled" — explicitly NON-BLOCKING. Does not block.
- Line 57: seam 2 cast families "modelled" — explicitly NON-BLOCKING. Does not block.
- Line 64: seam 9 "unproven canon names" (modifier +0x0C dword, stat
  source +0x24 float, leveled-list +0x30 field) — explicitly
  NON-BLOCKING; offsets and widths are binary-proven. Does not block.

No hits for disclosed / not element-proven / spot-check only /
recorded-not-claimed / residual risk / could not be isolated /
not isolated / risk named / modeled (US spelling) in either file.
No marker attaches an unproven element to any of the 23 in-scope rows.
All nine lane-named seams plus the one auditor-added note
(00456920's out-of-range `as i32` vs x87 `fistpl` conversion,
RA seam 10) are judged NON-BLOCKING in the RA record.

## Verification records relied on

- S2-RA-S003-NEXT7-STATUS.md: 23 PASS / 0 MISMATCH / 0 UNPROVEN at
  w01 @ 4f47a33 (all seams NON-BLOCKING with reasons, incl. the
  auditor-added 00456920 conversion note; excluded rows confirmed
  genuinely absent; flipped-row safety confirmed — additions-only diff).
- S2-CK-S003-NEXT7-STATUS.md: CHECK-PASS at the same commit
  (cargo check exit 0, 0 errors, 2 pre-existing warnings in unrelated
  files, 0 warnings in the changed files).

## Flip

- Exactly 23 rows flipped to 合格 in audit/chunks/ledger-S003.tsv
  (verdict column; each row's prior verdict was verified
  関数がない未実装 before the flip):
  00455e90, 00455fc0, 00456390, 00456400, 00456530, 00456560,
  00456600, 00456640, 00456650, 00456680, 00456720, 00456740,
  00456790, 00456880, 004568b0, 004568f0, 00456900, 00456910,
  00456920, 00456970, 00456980, 00456990, 004569a0.
- Totals: live totals line read at flip time = 1,074 standing (it had
  moved +26 from the 1,048 snapshot by other lanes, incl. BATCH-35,
  before flip time);
  BATCH-34 S003-NEXT7 +23 → **1,097** standing; remaining =
  29,907 − 1,097 = **28,810**.
- STEP2-STATUS.md updated: totals line only (+23 clause with the
  "BATCH-34 S003-NEXT7 +23 → 1,097" chain entry, standing count and
  remaining count). No other totals text touched.
- PC slot released.
