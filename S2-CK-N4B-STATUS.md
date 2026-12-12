# S2-CK-N4B — compile check slice N4-B commit a34a1f5

Started: 2026-12-06 05:53 JST
Target: commit a34a1f56623141fde2f81eced3c6cfffa02535fc on branch port/s2-w100 (PC worktree A:\Project\openfo3-s2-w100, parent b16892b11a7a82663e398776e1f408f6e8d2e88e — MATCH)
Changed files:
- crates/fo3_gamebryo_core/src/setting_dtors.rs (new, 475 lines)
- crates/fo3_gamebryo_core/src/bst_queue_dtors.rs (new, 730 lines)
- crates/fo3_gamebryo_core/src/lib.rs (+2)

PC state: HEAD == a34a1f5, tracked tree clean (only untracked ?? target-w100/ present, not part of commit)

Archive SHA-256:
- PC: b61e7c5a6a3b860787db4e909194ba78e7b0d2f08438bccb9a5010c8012c40cf (size 16547840)
- VM: b61e7c5a6a3b860787db4e909194ba78e7b0d2f08438bccb9a5010c8012c40cf (size 16547840)
- MATCH

Blob hashes (PC git object == VM snapshot LF-normalized git hash-object; archive files are CRLF, raw hash differs only by line endings):
- setting_dtors.rs: 2eb06a05e090dfe47d3641d3f21cb44cf9b34a9c MATCH
- bst_queue_dtors.rs: 0136d470539cb86883fe8d6a729e5aec3148cde8 MATCH
- lib.rs: c8d6ff15243cf31cd5f267d6a7b450d548abf1fa MATCH

Extracted, all mtimes reset to NOW before building (stale-binary trap avoided).

## VERDICT: PASS
- cargo 1.99.1 / rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch (step2-scratch-ck-n4b/target)
- cargo check -p fo3_gamebryo_core: EXIT 0, 0 errors, 3 warnings — all known pre-existing:
  - fo3_esm image_space.rs:32 unused import `Read`
  - fo3_esm dial.rs:471 unused mut
  - fo3_gamebryo_core geometry.rs:1072 value assigned to `world` never read
- cargo check -p fo3_gamebryo_core --tests: EXIT 0, 0 errors, 6 warnings — above 3 plus known pre-existing (--tests only):
  - bs_simple_array_dtors.rs:1154 unused variable `header`
  - bs_simple_array_dtors.rs:1158 unused variable `header`
  - reserved_noops.rs:41 function pointer comparisons
- Warnings attributable to setting_dtors.rs, bst_queue_dtors.rs, or lib.rs change: 0 in both forms (none of the three files is mentioned in either log)
- No other warnings.

Logs: step2-scratch-ck-n4b/check1.log, step2-scratch-ck-n4b/check2.log
Scratch: ~/workspace/openfallout3/step2-scratch-ck-n4b/
Ledgers / STEP2-STATUS.md: NOT modified (per task instruction)
