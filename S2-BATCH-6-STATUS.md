# S2-BATCH-6 STATUS — PC build/test-only batch (slot: PARTICLE)

Lane: S2-BATCH-6 (PC build/test only; NO code fixes, no commits, no
pushes). CARGO_BUILD_JOBS=5, cargo =
C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR=
A:\tmp\s2t-w27. Script staged ASCII-only at
A:\Project\openfo3-re\staging\s2-batch6-run.ps1 (SHA-256
8d8b02a5c0434d0bd67e83aba2e11e0bfbac5ab9e5b31c1b00b4725ef1aa6d88,
verified identical on PC); main log
A:\Project\openfo3-re\staging\s2-batch6-log.txt; per-crate logs
s2-batch6-{check,test}-w27-<crate>.log in the same staging folder.

## Telemetry (overnight safety mode)

- BEFORE first build: memory used 28.0%, commit charge
  12,953,698,304 / 35,352,170,496 bytes, GPU temp 39.29 C / power
  [N/A] / util 0% / 1061 MiB, disk A: 104.89 GB / C: 32.63 GB
  (floor 30 GB each — OK).
- MID-batch (after fo3_nif test, before fo3_render check): memory
  used 28.3%, commit 12,996,001,792 bytes, GPU temp 39.35 C / util
  0% / 1061 MiB, disk A: 104.78 GB / C: 32.63 GB.
- END: memory used 34.2%, commit 14,443,487,232 bytes, GPU temp
  40.60 C / util 0% / 1061 MiB, disk A: 103.11 GB / C: 32.63 GB.
- No ANOMALY (no WHEA / driver reset / odd job death observed).

## Item — PARTICLE (w27 @ b25527e, crates fo3_nif + fo3_render)

- HEAD verified: b25527ec35ccb468bfe198ce70d5f1e1b0a00b35, tree
  clean (git status --porcelain = 0 entries).
- Records: independent re-audit PASS S2-RA-PARTICLE (9 divergent +
  spot-checked missing, 4 mismatches) + S2-RA-PARTICLE-R (the 4
  fixed elements element-exact at b25527e); VM cargo-check PASS
  S2-CK-PARTICLE.
- `cargo check -p fo3_nif` exit 0.
- `cargo test -p fo3_nif` exit 0 — 3 passed / 0 failed / 0 ignored
  (+ 0 doc-tests).
- `cargo check -p fo3_render` exit 0.
- `cargo test -p fo3_render` exit 0 — 42 passed / 0 failed /
  1 ignored (41 lib/integration + 1; doc-tests 0 passed / 1 ignored).
- **Full build/test PASS.**

## Flip scope (per the cited records + BATCH PROTOCOL CLARIFICATION)

Flipped ONLY the rows the re-audit records scope as element-proven
with no unproven/modelled element in the row: **20 rows**.

- Divergent (11): 00aaa050, 00abb070, 00abb5b0, 00abcc20, 00abd380,
  00abd600, 00abd700, 00abe480, 00abe5d0, 00abf100, 00abf500
  (niparticlesystem / nipsysemitterctlr / nipsysmeshemitter).
- Missing (9): 00abb3d0, 00abb8e0, 00abb930, 00abb9a0, 00abcba0,
  00abcf00, 00abdaf0, 00abdcb0, 00abe110.

NOT flipped — stay pending, with the reason recorded in
S2-RA-PARTICLE-STATUS.md:
- Rows containing unproven values: 00abc080 (per-interval cap value
  placeholder), 00abc2f0 (manager time 0.0 assumed + scaled-time
  helper reconstructed from call-site semantics), 00abb890
  (controller-ID string values), 00abbb40 + 00abbe90 (phase-random
  range 2PI assumed).
- Rows proven only as modelled: 00abbc20 (registration modelled as
  counters), 00abce40 (partition construction via builder callback),
  00abf2a0 + 00abf990 (stream-flags modelling).
- The remaining 62 missing rows of the 3 canon files were not
  individually spot-checked in the re-audit records, so they stay
  pending a per-item re-audit (no flip on build/test alone).
- The 2 modernization rows of nipsysemitterctlr.cpp are out of
  scope and untouched.

## Totals

- Batch flips: 20 PASS rows.
- Step-2 PASS flips: 403 -> **423**. PC slot released.
