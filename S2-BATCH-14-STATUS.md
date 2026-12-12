# S2-BATCH-14 STATUS — PC build/test-only batch (slot: S003-NEXT TESActorBaseData)

Lane: S2-BATCH-14-S003 (PC build/test only; NO code changes,
no re-audit, no commits, no pushes). CARGO_BUILD_JOBS=5, cargo =
C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR=
A:\tmp\s2t-w01. Logs on PC: A:\Project\openfo3-re\staging\
s2-batch14-check.log / s2-batch14-test.log.

## Telemetry (overnight safety mode)

- BEFORE first build: memory used 27.1%, CPU load 4%, GPU temp
  36.56 C / util 0% / power [N/A] / 1061 MiB (nvidia-smi), disk
  A: 102.54 GB / C: 32.63 GB (floor 30 GB each — OK).
- END: memory used 27.2%, CPU load 0%, GPU temp 36.39 C / util 2% /
  1061 MiB, disk A: 102.32 GB / C: 32.63 GB.
- No ANOMALY (no WHEA / driver reset / odd job death observed).

## Item — S003-NEXT TESActorBaseData (w01 @ 1aa1871, crate fo3_esm)

- HEAD verified: 1aa18719002781cf75c9e8eb3e410f4792241660, branch
  port/s2-w01, tree clean (git status --porcelain = 0 entries);
  git log -1 = "1aa1871 S003 TESActorBaseData family: 19 rows
  (ledger-S003, f3blk_00440000_o2.cpp)".
- Records on file before this run: independent element re-audit
  S2-RA-S003-NEXT — **PASS 16 / MISMATCH 0 / UNPROVEN 3**, flip
  scope = exactly the 16 rows listed below; VM cargo-check PASS
  S2-CK-S003-NEXT at this same HEAD.
- `cargo check -p fo3_esm` exit **0** (2 pre-existing fo3_esm lib
  warnings — unused import in records/image_space.rs, unused mut in
  records/dial.rs — plus 1 manifest warning for unused dependency
  thiserror; none in actor_base_data.rs).
- `cargo test -p fo3_esm` exit **0** — **110 passed / 0 failed /
  0 ignored** across all suites (73 lib + 9 + 1 + 6 + 8 + 5
  environment + 6 real_esm + 2 real_navm; doc-tests 0).
- **Result: full PASS.**

## Flips (both flip conditions on record for every row below)

**FLIPPED 16 rows to verified-PASS** — exactly the certified flip
scope of S2-RA-S003-NEXT-STATUS.md:

0044f750, 0044f7f0, 0044f810, 0044f830, 0044f850, 0044f870,
0044f890, 0044f8e0, 0044f900, 0044f920, 0044f9c0, 0044fb30,
0044fc30, 0044fc90, 004501a0, 00450640.

**NOT flipped (stay pending, UNPROVEN):**
- 0044ff00 (copy_from) and 00450030 (differs_from) — seam 2:
  virtual level/karma/voice getters (slots 0x60/0x64/0x68) modelled
  as stored-field reads; base getter bodies + derived-class
  override census not proven.
- 00450210 (resolve) — seam 6: post-lookup type casts modelled by
  token return; diagnostics suppressed when owner absent where
  canon dereferences unconditionally.

## Totals

- Batch flips: **16 PASS rows**.
- Step-2 PASS flips: the live totals line in STEP2-STATUS.md was
  read at flip time (Improvement #3): **657 standing** at flip
  time. 657 + 16 = **673**. Remaining = 29,907 − 673 = **29,234**.
- STEP2-STATUS.md totals line + S003-NEXT per-file entry updated.
  PC slot released.
