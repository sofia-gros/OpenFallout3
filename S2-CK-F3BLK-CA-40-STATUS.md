# S2-CK-F3BLK-CA-40 STATUS
Lane: S2-CK-F3BLK-CA-40 (VM cargo-check, read-only)
Slice: F3BLK-CA slice 40
Commit: 0ad48697fbaa0012b08f67a3f2fd5630918fd8d1
PC worktree: A:\Project\openfo3-s2-w05 (branch port/s2-w05)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca40/
Started: 2026-12-05 13:10 JST
Finished: 2026-12-05 ~13:13 JST
Status: DONE — cargo check PASS

## Commit confirmation
PC `git rev-parse HEAD` = 0ad48697fbaa0012b08f67a3f2fd5630918fd8d1, branch port/s2-w05, log subject "port fo3_ui Setting initializers slice 40 (F3BLK-CA-40): 25 rows, counts 975 to 1000". Archive taken from the NAMED commit, not HEAD (they coincide).

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-ca40.tar 0ad48697fbaa0012b08f67a3f2fd5630918fd8d1`
- PC SHA-256: 97895EF54C65F23A28CB1AB462ECB9D481E8B2E660894042EBE5459B243EB08A
- VM SHA-256: 97895ef54c65f23a28cb1ab462ecb9d481e8b2e660894042ebe5459b243eb08a (MATCH)
- Size both sides: 10,639,360 bytes. Single tar via scp (options inline+quoted), waited for full completion (SCP_EXIT=0) before extracting.

## Extraction
Python tarfile next()+extractfile(), per-member length checks: 440 members, 0 length mismatches.

## Target file confirmation
crates/fo3_ui/src/setting_collection.rs (11,943 lines):
- 1,000-entry aggregate: `let initializers: [fn(); 1000]` (line 10850); test asserts registered_count() == 1000.
- Block-40 table present: `pub static FORTIETH_BLOCK_SETTINGS: [&'static GameSetting; 25]` at line 2707.
- Initializers array tail ends with block-40 initializers, last entry `initialize_setting_barter_haggle_max`, matching FORTIETH_BLOCK_SETTINGS tail (&BARTER_HAGGLE_MAX).

## Cargo check
Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_ui (cargo/rustc 1.99.1)
- Exit code: 0
- Errors: 0
- Warnings: 2, both pre-existing in fo3_esm (unused import `Read` in image_space.rs:32; unused mut in dial.rs:471). fo3_ui itself: no warnings.
- Duration: 18 s wall (cargo reported 18.21 s)
- Full log: step2-scratch-ck-ca40/cargo-check.log

No ledger edits, no code edits.
