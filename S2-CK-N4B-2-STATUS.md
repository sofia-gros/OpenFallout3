# S2-CK-N4B-2 — Compile check of N4-B FIX tip 60f0300

- Target: commit 60f0300d5647676198456b0327665a0f9ed75737 on branch port/s2-w100 (PC worktree A:\Project\openfo3-s2-w100, parent a34a1f5)
- Change scope verified on PC: `git diff --stat a34a1f5 60f0300` = only crates/fo3_gamebryo_core/src/bst_queue_dtors.rs, 1 file, +9/−23 — MATCHES claim
- PC HEAD == 60f0300d5647676198456b0327665a0f9ed75737, branch port/s2-w100, tracked tree clean (only untracked ?? target-w100/, not part of commit)

## Archive / transfer
- Archive form: tar (uncompressed, `git archive --format=tar` on PC, A:\tmp\s2-ck-n4b-2.tar)
- Archive SHA-256 (PC): 1898762e3d92e670e12315a2a257b2be31141eb0e1dd4c3f00210b46a4cf66ed (size 16547840)
- Archive SHA-256 (VM): 1898762e3d92e670e12315a2a257b2be31141eb0e1dd4c3f00210b46a4cf66ed (size 16547840)
- MATCH PC==VM; scp with inline quoted options only; transfer completed before extraction; tar extracted cleanly, no EOF errors

## Blob checks (LF-normalized `git hash-object` of VM extracted files vs PC `git ls-tree`)
- bst_queue_dtors.rs: 67c45b5ba809783a93aa29c2d293a2caaa5323d1 == blob at 60f0300 MATCH (a34a1f5 value was 0136d470539cb86883fe8d6a729e5aec3148cde8)
- setting_dtors.rs: 2eb06a05e090dfe47d3641d3f21cb44cf9b34a9c == a34a1f5 value MATCH
- lib.rs: c8d6ff15243cf31cd5f267d6a7b450d548abf1fa == a34a1f5 value MATCH

## Stale-binary guard
- All extracted files' mtimes reset to NOW (`find src -exec touch {} +`) before building.

## Cargo checks (VM)
- cargo 1.99.1 / rustc 1.99.1, `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-n4b-2/target
- `cargo check -p fo3_gamebryo_core`: EXIT 0, 0 errors, 3 warnings — all known pre-existing:
  - fo3_esm image_space.rs:32 unused import `Read`
  - fo3_esm dial.rs:471 unused mut
  - fo3_gamebryo_core geometry.rs:1072 value assigned to `world` never read
- `cargo check -p fo3_gamebryo_core --tests`: EXIT 0, 0 errors, 6 warnings — above 3 plus known pre-existing (--tests only):
  - bs_simple_array_dtors.rs:1154 unused variable `header`
  - bs_simple_array_dtors.rs:1158 unused variable `header`
  - reserved_noops.rs:41 function pointer comparisons
- Warnings attributable to bst_queue_dtors.rs / setting_dtors.rs / lib.rs: ZERO in both runs (none of the three files appears in either log)
- No other warnings.

## VERDICT: PASS

Logs: step2-scratch-ck-n4b-2/check1.log, step2-scratch-ck-n4b-2/check2.log
Scratch: ~/workspace/openfallout3/step2-scratch-ck-n4b-2/
Ledgers / STEP2-STATUS.md / code: NOT modified (per task instruction)
