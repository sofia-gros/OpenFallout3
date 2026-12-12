# S2-BATCH-10 status — PC build/test-only batch: NICONTROLSEQ (w19)

Lane: S2-BATCH-10 (PC build/test only, one PC slot, NO code fixes).
Item: NICONTROLSEQ — worktree A:\Project\openfo3-s2-w19 @ 5b66890, crate fo3_render.
Verdict: **PASS — 16 scoped rows flipped to verified-PASS in STEP2-STATUS.md.**

## Telemetry (overnight safety mode)

- Before first build: memory used 27.1%, commit 12,827,013,120 / 35,352,170,496 bytes,
  GPU temp 37.04 C / util 0% / power [N/A] / 1061 MiB (nvidia-smi),
  disk A: 102.9 GB free / C: 32.63 GB free (both ≥ 30 GB floor).
- Mid/end batch: memory used 27.7%, commit 12,842,143,744 bytes,
  GPU temp 37.37 C / util 0%, disk A: 102.58 GB / C: 32.63 GB.
- No ANOMALY (no WHEA/driver reset/temp/load excursion; no job died oddly).

## HEAD / tree gate

- PC `git rev-parse HEAD` = 5b668906231f5ad0835dc2675cc758d5c20e4b11 (exactly the dispatched HEAD).
- `git status --porcelain` empty (clean tree), confirmed both in the pre-check and in the batch log.

## Commands (staged ASCII script A:\Project\openfo3-re\staging\run-batch10.ps1; log A:\Project\openfo3-re\staging\batch10-log.txt)

Env: CARGO_TARGET_DIR=A:\tmp\s2t-w19, CARGO_BUILD_JOBS=5, cargo = C:\Users\metal\.cargo\bin\cargo.exe.

- `cargo check -p fo3_render` — **exit 0** (only pre-existing warnings).
- `cargo test -p fo3_render` — **exit 0**: 48 lib passed / 0 failed / 0 ignored
  (incl. all controller_sequence::tests) + 1 integration passed (shadow_stability)
  + doc-tests 0 passed / 1 ignored. Total **49 passed / 0 failed / 1 ignored**.

## Carried caveat outcome

The FIX2 ctor-default caveat (in-file unit tests never run against the FIX2 ctor
defaults) did NOT trigger: every controller_sequence test passed at this HEAD.
No test-data question arises from this batch.

## Flips (16 rows, ledger-G061 nicontrollersequence.cpp; STEP2-STATUS.md totals 790 → 806)

Both flip records exist at this exact HEAD 5b66890: the per-item independent
re-audit chain PASS (S2-V-NICONTROLSEQ; S2-RA-NICONTROLSEQ-R; S2-RA-NICONTROLSEQ-R2;
S2-RA-NICONTROLSEQ-R3) + VM cargo-check PASS S2-CK-NICONTROLSEQ-R2, plus this
batch's PC build/test PASS.

- 5 divergent: 008aa930, 008abf70, 008ad910, 008ada10, 008ae930 (S2-V element-exact PASS).
- 11 missing: 008aa5f0, 008aa770, 008aecd0, 008aede0, 008ae390, 008ad110, 008ac980
  (S2-V spot-check PASS); 008aef80 (S2-RA-NICONTROLSEQ-R PASS);
  008ac9e0, 008aee80 (S2-RA-NICONTROLSEQ-R2 PASS; 008aee80 default-duration
  element resolved by S2-RA-NICONTROLSEQ-R3 PASS).

## NOT flipped

- The remaining 35 missing rows of nicontrollersequence.cpp: no per-item
  re-audit record (spot-check scope covered only the 11 above) — stay pending.
- Disclosed unproven/modelled items stay pending as recorded in
  S2-V-NICONTROLSEQ-STATUS.md: viewer-string format literals, attach RTTI /
  collaborator node/controller types, cross-file hook bodies
  (FUN_00a33570 / FUN_00a32290 / AddFromOld), invalid-index constant.

No code was changed in this lane. PC slot released.
S2-BATCH-10 done.
