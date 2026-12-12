# S2-BATCH-35-HKPGPMESH-IMPL2 — PC build/test batch record

- Date: 2026-12-05 (JST)
- Lane: S2-BATCH-35-HKPGPMESH-IMPL2 (PC batch, OpenFallout3 STEP 2)
- Worktree: A:\Project\openfo3-s2-w24, branch port/s2-w24
- HEAD verified before build: 5252ae3387f2f5e1a844363767f648b5e609260f
  (git rev-parse HEAD matches required commit; branch = port/s2-w24;
  git status --porcelain empty — STATUS_LINES=0, clean tree). No abort.
- Crate: fo3_physics. CARGO_TARGET_DIR=A:\tmp\s2t-w24, CARGO_BUILD_JOBS=5,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.
  Script staged at A:\Project\openfo3-re\staging\batch35.ps1 (ASCII-only;
  scp options inline and quoted).
- No pushes, no GitHub writes. No flagged-output incident occurred.

## Telemetry (no ANOMALY)

- Before build: memory used 28.6%, commit 13,458,788,352 bytes,
  GPU temp 37.26 C / util 0% / 1061 MiB / power [N/A] (nvidia-smi),
  disk A: 101.87 GB free / C: 32.41 GB free (floors A: >=30, C: >=30 OK).
- Mid-batch (after check, before test): memory used 28.7%,
  commit 13,421,637,632 bytes, GPU temp 37.26 C / util 0%,
  disk A: 101.87 GB / C: 32.41 GB. No WHEA / driver reset / anomaly.
- End: memory used 28.8%, commit 13,417,877,504 bytes,
  GPU temp 37.29 C / util 7%, disk A: 101.86 / C: 32.41 GB.

## Commands and results

- `cargo check -p fo3_physics` — **exit 0** (CHECK_EXIT=0; Finished dev profile).
- `cargo test -p fo3_physics` — **exit 0** (TEST_EXIT=0):
  - lib unittests: 3 passed
  - cell_unload_test: 1 passed
  - doc-tests: 0 passed
  - **Total: 4 passed / 0 failed / 0 ignored — full PASS.**
  (Logs on PC: A:\tmp\s2t-w24-check35.log, A:\tmp\s2t-w24-test35.log.)

## UNPROVEN-MARKER GATE — PASSED

Extended-list grep (unproven / modelled / modeled / disclosed /
not element-proven / spot-check only / recorded-not-claimed /
residual risk / could not be isolated / not isolated / risk named)
over S2-W3-HKPGPMESH-IMPL2-STATUS.md and S2-RA-HKPGPMESH-IMPL2-STATUS.md.

RA record hits, with disposition:
- Line 20: "26 PASS / 0 MISMATCH / 1 UNPROVEN" summary — the 1 UNPROVEN
  is 00e24850 only. Does not block the 26 PASS rows.
- Line 32: 00e24850 append_triangle UNPROVEN (one element) — the
  E24850Node(void* data) constructor is declared-only in f3_decomp, so
  the payload-copy field set cannot be proven. Attaches ONLY to
  00e24850, which is NOT in the flip list and stays pending. Does not block.
- Line 48: closing summary repeating "1 UNPROVEN (00e24850 — payload-copy
  element only ...)" and stating all named seams judged NON-BLOCKING.
  Does not block.

W3 record hits, with disposition:
- Line 37: excluded rows carried forward — 00e15020 "LocalVec::set
  semantics unproven" and the other named exclusions (00e14160/00e142d0,
  00e150e0, 00e22050, 00e21e00/00e22d80/00e24de0, 00e247a0,
  00e23a10/00e23d70). Attaches ONLY to excluded rows, none in the flip
  list. Does not block.
- Line 41: 00e175b0 — "their semantics are unproven" (isMaster/isBound
  definitions not in extracts). Excluded row only, not flipped. Does not block.
- Line 42: 00e1d900 — "same unproven family as 00e22de0's frame
  constants". Excluded rows only (00e1d900 / 00e22de0), not flipped.
  Does not block.
- Line 48 (seams list): 00e22ca0 — "the one-time global pair is modelled
  as an explicit globals record". This is a seam of a PASS row; the RA
  record judges the 00e22ca0 seam NON-BLOCKING in full (zero vector BSS-proven,
  hit fraction literal in body, fourth vector not set by canon, port's
  documented default-zero stand-in). Does not block.

No marker attaches an unproven element to any of the 26 in-scope PASS
rows. All seams are explicitly judged NON-BLOCKING in the RA record.

## Verification records relied on

- S2-RA-HKPGPMESH-IMPL2-STATUS.md: 26 PASS / 0 MISMATCH / 1 UNPROVEN
  (00e24850) at w24 @ 5252ae3; excluded rows confirmed absent;
  flipped-row safety confirmed (pure append, 1648 insertions / 0 deletions).
- S2-CK-HKPGPMESH-IMPL2-STATUS.md: CHECK-PASS at the same commit
  (cargo check exit 0, 0 errors, 0 warnings).

## Flip

- Exactly 26 rows flipped to 合格 in
  audit/chunks/ledger-G145.tsv (verdict column; each row's prior
  verdict was verified 関数がない未実装 before the flip):
  00e22a50, 00e12890, 00e13b00, 00e23670, 00e23710, 00e23530,
  00e235d0, 00e247c0, 00e22f90, 00e23900, 00e27ae0, 00e27450,
  00e14a90, 00e14bd0, 00e14d10, 00e23bb0, 00e237b0, 00e22ca0,
  00e226b0, 00e227f0, 00e24200, 00e25fb0, 00e16e50, 00e17b00,
  00e24fa0, 00e15e50.
- 00e24850 was NOT flipped — verified still 関数がない未実装 (pending UNPROVEN).
- Totals: live totals line read at flip time = 1,048 standing;
  BATCH-35 HKPGPMESH-IMPL2 +26 → **1,074** standing; remaining =
  29,907 − 1,074 = **28,833**.
- STEP2-STATUS.md updated: totals line only (+26 clause, headline
  1,048 → 1,074, remaining updated in that same line).
- PC slot released.
