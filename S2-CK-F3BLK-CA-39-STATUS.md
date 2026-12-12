# S2-CK-F3BLK-CA-39 STATUS
Lane: S2-CK-F3BLK-CA-39 (VM cargo-check, read-only)
Slice: F3BLK-CA slice 39
Commit: 39b7d08ca72ac147ed16dec88ed8ca2f1a7ff71e
PC worktree: A:\Project\openfo3-s2-w05 (branch port/s2-w05)
Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca39/
Started: 2026-12-05 13:07 JST
Finished: 2026-12-05 ~13:11 JST
Status: DONE — cargo check PASS

## Commit confirmation
PC `git rev-parse HEAD` = 39b7d08ca72ac147ed16dec88ed8ca2f1a7ff71e, branch port/s2-w05, log subject "port fo3_ui setting initializers block 39 (F3BLK-CA-39, ledger S026 lines 953-977)". Archive taken from the NAMED commit, not HEAD.

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-ca39.tar 39b7d08ca72ac147ed16dec88ed8ca2f1a7ff71e`
- PC SHA-256: 0EB893C42C13625334DAD252A262CF2B1232529ADB0AEBF65CE2324B761F0182
- VM SHA-256: 0eb893c42c13625334dad252a262cf2b1232529adb0aebf65ce2324b761f0182 (MATCH)
- Size both sides: 10,629,120 bytes. Single tar via scp (options inline+quoted), waited for full completion before extracting.

## Extraction
Python tarfile next()+extractfile(), per-member length checks: 440 members, 0 length mismatches.

## Target file confirmation
crates/fo3_ui/src/setting_collection.rs (11,648 lines):
- 975-entry aggregate: `let initializers: [fn(); 975]` (line 10582); test asserts registered_count() == 975.
- Block-39 table present: `pub static THIRTY_NINTH_BLOCK_SETTINGS: [&'static GameSetting; 25]` at line 2647.
- Initializers array tail ends with block-39 initializers, last entry `initialize_setting_perk_heavy_armor_novice_damage_mult`, matching THIRTY_NINTH_BLOCK_SETTINGS tail (&PERK_HEAVY_ARMOR_NOVICE_DAMAGE_MULT).

## Cargo check
Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_ui (cargo/rustc 1.99.1)
- Exit code: 0
- Errors: 0
- Warnings: 2, both pre-existing in fo3_esm (unused import `Read` in image_space.rs:32; unused mut in dial.rs:471). fo3_ui itself: no warnings.
- Duration: 19 s wall (cargo reported 18.41 s)
- Full log: step2-scratch-ck-ca39/cargo-check.log

No ledger edits, no code edits.
