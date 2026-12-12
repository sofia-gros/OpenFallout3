# S2-BATCH-36-HKPGPMESH-IMPL3 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-36-HKPGPMESH-IMPL3 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w24, branch port/s2-w24
- HEAD verified before build: a37a7b1333e2148b93132b2c7bd1e93ebea52e07
  (git rev-parse HEAD matches required commit; branch = port/s2-w24;
  git status --porcelain empty — STATUS_LINES=0, clean tree). No abort.
- Crate: fo3_physics. CARGO_TARGET_DIR=A:\tmp\s2t-w24, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
  Script staged at A:\Project\openfo3-re\staging\batch36.ps1 (ASCII-only;
  scp options inline and quoted). Local copy + raw output:
  step2-scratch-batch36/batch36.ps1, step2-scratch-batch36/batch36-output.txt.
- No pushes, no GitHub writes. No flagged-output incident occurred
  (the PowerShell NativeCommandError stderr-redirection noise in the
  output is the known harness quirk; cargo exit codes are authoritative).

## Telemetry (no ANOMALY)

- Before build: memory used 28.8%, commit 13,584,601,088 bytes,
  GPU temp 36.65 C / util 6% / 1061 MiB / power [N/A] (nvidia-smi),
  disk A: 101.82 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 29.7%,
  commit 14,131,847,168 bytes, GPU temp 36.62 C / util 0%,
  disk A: 101.81 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.
- End: memory used 30.0%, commit 13,636,476,928 bytes,
  GPU temp 36.59 C / util 2%, disk A: 101.81 / C: 32.41 GB.

## Commands and results

- `cargo check -p fo3_physics` — **exit 0** (CHECK_EXIT=0; Finished dev profile in 1.11s).
- `cargo test -p fo3_physics` — **exit 0** (TEST_EXIT=0):
  - lib unittests: 3 passed
  - cell_unload_test: 1 passed
  - doc-tests: 0 passed
  - **Total: 4 passed / 0 failed / 0 ignored — full PASS.**
  (Logs on PC: A:\tmp\s2t-w24-check36.log, A:\tmp\s2t-w24-test36.log.)

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-W3-HKPGPMESH-IMPL3-STATUS.md and S2-RA-HKPGPMESH-IMPL3-STATUS.md.

RA record hits: **NONE** (zero hits). The RA record gives 5/5 PASS and
judges every seam NON-BLOCKING with reasons. Does not block.

W3 record hits (4 lines), with disposition:
- Line 16: slice 1+2 state summary — "27 slice-2 rows implemented
  (26 PASS + 00e24850 UNPROVEN on re-audit)". Attaches ONLY to
  00e24850, an excluded row NOT in the flip list. Does not block.
- Line 35: excluded rows carried forward — 00e24850 (declared-only),
  00e15020 "LocalVec::set unproven", 00e1d900/00e22de0
  "0x01268370-family globals unproven", and the other named
  exclusions. All attach ONLY to excluded rows, none in the flip
  list. Does not block.
- Line 44: 00e1f360 — "same unproven family as the named 00e22de0
  exclusion". Excluded row only, not flipped. Does not block.
- Line 45: 00e27c90 — "same unproven family" (0x01268370 global).
  Excluded row only, not flipped. Does not block.

No marker attaches an unproven element to any of the 5 in-scope PASS
rows (00e25ba0, 00e25cd0, 00e27400, 00e17010, 00e26010).

## Verification records relied on

- S2-RA-HKPGPMESH-IMPL3-STATUS.md: 5/5 PASS at w24 @ a37a7b1;
  all seams NON-BLOCKING with reasons; prior-flip safety confirmed
  (pure append +956/-0, no existing item modified).
- S2-CK-HKPGPMESH-IMPL3-STATUS.md: CHECK-PASS at the same commit
  (cargo check exit 0, 0 errors, 0 warnings).

## Flip

- Exactly 5 rows flipped to 合格 in audit/chunks/ledger-G145.tsv
  (verdict column; each row's prior verdict was verified
  関数がない未実装 before the flip):
  00e25ba0, 00e25cd0, 00e27400, 00e17010, 00e26010.
- Post-flip verification (Improvement #9): ledger-G145.tsv 合格
  count 88 → 93, increased by exactly 5; all 5 rows re-read as 合格.
- Totals: live totals line read at flip time = 1,084 standing
  (reconciled unique total in STEP2-STATUS.md, after BATCH-34's
  clause and the -13 double-flip correction);
  BATCH-36 HKPGPMESH-IMPL3 +5 → **1,089**; remaining =
  29,907 - 1,089 = **28,818**.
- STEP2-STATUS.md updated: totals line only (+5 clause inserted in
  the totals chain after the BATCH-34 clause; no other totals text
  touched).
- PC slot released.
